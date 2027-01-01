#![windows_subsystem = "windows"]

//! Simulation window opened by Discord Quest Completer for each game.
//!
//! This program does nothing but stay open. Discord recognises the name of its
//! file and considers that the game is running. The window shows the artwork of
//! the game and the elapsed time.
//!
//! Options: `--title <name>`, `--lang <en|fr>`, `--image <file>`, `--icon <file>`,
//! `--stop-after <seconds>` to close by itself, and `--tray` to start hidden in the
//! notification area.

use std::env;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject,
    DrawTextW, EndPaint, InvalidateRect, ScreenToClient, SelectObject, DT_CALCRECT, DT_CENTER,
    DT_END_ELLIPSIS, DT_LEFT, DT_RIGHT, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK, HDC, HFONT,
    PAINTSTRUCT, SRCCOPY,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{
    GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    AdjustWindowRect, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    GetClientRect, GetCursorPos, GetMessageW, GetSystemMetrics, GetWindowLongPtrW, LoadCursorW, LoadIconW,
    PostQuitMessage, RegisterClassW, SetCursor, SetForegroundWindow, SetTimer, SetWindowLongPtrW,
    SetWindowPos, ShowWindow, TranslateMessage, CW_USEDEFAULT, GWL_EXSTYLE, IDC_ARROW, IDC_HAND,
    MSG, SM_CXSCREEN, SM_CYSCREEN, SWP_NOZORDER, SW_HIDE, SW_SHOWNOACTIVATE, SW_SHOWNORMAL,
    WINDOW_EX_STYLE, WINDOW_STYLE, WM_DESTROY, WM_ERASEBKGND, WM_LBUTTONUP, WM_PAINT,
    WM_SETCURSOR, WM_TIMER, WNDCLASSW, WS_CAPTION, WS_EX_APPWINDOW, WS_EX_LAYERED,
    WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT, WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU,
};

mod paint;
mod texts;
mod theme;
mod tray;

use paint::Art;
use texts::Texts;
use tray::create_tray_icon;

/// Size of the window content, in pixels, on a screen set to 100 %.
const WIDTH: i32 = 470;
const HEIGHT: i32 = 478;
const BANNER_HEIGHT: i32 = 150;
const PADDING: i32 = 24;
const ICON_SIZE: i32 = 76;
const TIMER_ID: usize = 1;

/// The window cannot be resized: its layout is designed for the size above.
const WINDOW_STYLE_FIXED: WINDOW_STYLE =
    WINDOW_STYLE(WS_OVERLAPPED.0 | WS_CAPTION.0 | WS_SYSMENU.0 | WS_MINIMIZEBOX.0);

const SOURCE_URL: &str = "https://github.com/firedave-dev/Discord-Quest-Completer";

#[derive(Debug)]
struct Config {
    title: String,
    texts: &'static Texts,
    start_minimized: bool,
    banner: Option<PathBuf>,
    icon: Option<PathBuf>,
    /// Time after which the window closes by itself, when there is one.
    stop_after: Option<Duration>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            title: "Discord Quest Completer".to_string(),
            texts: texts::for_language("en"),
            start_minimized: false,
            banner: None,
            icon: None,
            stop_after: None,
        }
    }
}

fn parse_args() -> Config {
    let args: Vec<String> = env::args().collect();
    let mut config = Config::default();

    let mut i = 1; // The first argument is the name of the program.
    while i < args.len() {
        match args[i].as_str() {
            "--title" => {
                if i + 1 < args.len() {
                    config.title = args[i + 1].clone();
                    i += 2;
                } else {
                    i += 1;
                }
            }
            "--lang" => {
                if i + 1 < args.len() {
                    config.texts = texts::for_language(&args[i + 1]);
                    i += 2;
                } else {
                    i += 1;
                }
            }
            "--image" => {
                if i + 1 < args.len() {
                    config.banner = Some(PathBuf::from(&args[i + 1]));
                    i += 2;
                } else {
                    i += 1;
                }
            }
            "--icon" => {
                if i + 1 < args.len() {
                    config.icon = Some(PathBuf::from(&args[i + 1]));
                    i += 2;
                } else {
                    i += 1;
                }
            }
            "--stop-after" => {
                if i + 1 < args.len() {
                    config.stop_after = parse_stop_after(&args[i + 1]);
                    i += 2;
                } else {
                    i += 1;
                }
            }
            "--tray" => {
                config.start_minimized = true;
                i += 1;
            }
            _ => {
                i += 1;
            }
        }
    }

    config
}

/// Reads a number of seconds. Zero or anything else means "never close by itself".
fn parse_stop_after(text: &str) -> Option<Duration> {
    text.parse().ok().filter(|&seconds| seconds > 0).map(Duration::from_secs)
}

/// Writes a number of seconds as `HH:MM:SS`.
fn format_clock(seconds: u64) -> String {
    format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600,
        (seconds % 3600) / 60,
        seconds % 60
    )
}

/// Everything needed to draw the window.
struct AppState {
    title: String,
    texts: &'static Texts,
    /// Letter shown when the game has no artwork.
    initial: String,
    banner: Option<Art>,
    icon: Option<Art>,
    started: Instant,
    stop_after: Option<Duration>,
    /// Position of the link at the bottom of the window, to detect clicks on it.
    link_rect: RECT,
    /// Scale chosen in the Windows display settings (1.5 for 150 %).
    scale: f32,
}

impl AppState {
    /// Applies the Windows display scale to a size.
    fn px(&self, value: i32) -> i32 {
        (value as f32 * self.scale).round() as i32
    }

    /// Whole seconds left before the window closes by itself.
    ///
    /// Computed from the elapsed time shown on screen, so that the two clocks
    /// always change at the same moment.
    fn seconds_left(&self) -> Option<u64> {
        let total = self.stop_after?.as_secs();
        Some(total.saturating_sub(self.started.elapsed().as_secs()))
    }
}

/// First letter or digit of the title, in upper case.
fn title_initial(title: &str) -> String {
    title
        .chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "?".to_string())
}

static mut STATE_PTR: *mut AppState = std::ptr::null_mut();

/// Gives access to the state from `window_proc`, which Windows calls directly.
///
/// This is safe because the whole program runs on a single thread.
unsafe fn state<'a>() -> Option<&'a mut AppState> {
    unsafe { STATE_PTR.as_mut() }
}

fn point_in_rect(rect: &RECT, x: i32, y: i32) -> bool {
    x >= rect.left && x < rect.right && y >= rect.top && y < rect.bottom
}

fn measure_text(hdc: HDC, text: &str, font: HFONT) -> (i32, i32) {
    unsafe {
        let old_font = SelectObject(hdc, font.into());
        let mut bounds = RECT::default();
        let mut buffer: Vec<u16> = text.encode_utf16().collect();
        DrawTextW(hdc, &mut buffer, &mut bounds, DT_CALCRECT | DT_SINGLELINE);
        SelectObject(hdc, old_font);
        (bounds.right - bounds.left, bounds.bottom - bounds.top)
    }
}

/// Draws the square tile that overlaps the banner.
///
/// It shows the icon of the game, otherwise its banner, otherwise its first letter.
fn render_icon_tile(hdc: HDC, app: &AppState, icon_rect: RECT) {
    let radius = app.px(16);

    // A border in the background colour separates the tile from the banner.
    let ring = app.px(4);
    paint::fill_round_rect(
        hdc,
        RECT {
            left: icon_rect.left - ring,
            top: icon_rect.top - ring,
            right: icon_rect.right + ring,
            bottom: icon_rect.bottom + ring,
        },
        app.px(20),
        theme::BACKGROUND,
        Some((theme::BACKGROUND, 1)),
    );

    match (&app.icon, &app.banner) {
        (Some(art), _) | (None, Some(art)) => {
            paint::fill_round_rect(hdc, icon_rect, radius, theme::SURFACE, None);
            paint::draw_rounded_art(hdc, art, icon_rect, radius);
        }
        (None, None) => {
            paint::fill_round_rect(hdc, icon_rect, radius, theme::ACCENT, None);
            let font = paint::create_font(app.px(36), 600, "Segoe UI");
            paint::draw_text(
                hdc,
                &app.initial,
                icon_rect,
                font,
                theme::TEXT,
                DT_CENTER | DT_SINGLELINE | DT_VCENTER,
            );
            unsafe {
                let _ = DeleteObject(font.into());
            }
        }
    }
}

/// Draws the whole window.
fn render(hdc: HDC, client: RECT, app: &mut AppState) {
    let width = client.right - client.left;
    let height = client.bottom - client.top;

    let banner_height = app.px(BANNER_HEIGHT);
    let pad = app.px(PADDING);
    let icon_size = app.px(ICON_SIZE);

    // Background
    paint::fill_rect(hdc, client, theme::BACKGROUND);

    // Banner: artwork of the game, or a plain gradient
    let banner_rect = RECT {
        left: 0,
        top: 0,
        right: width,
        bottom: banner_height,
    };
    match &app.banner {
        // The artwork is darkened so that the icon stands out.
        Some(art) => art.draw_cover(hdc, banner_rect, 0.62),
        None => paint::fill_gradient(hdc, banner_rect, theme::ACCENT, theme::ACCENT_DARK),
    }

    // Coloured line under the banner
    paint::fill_rect(
        hdc,
        RECT {
            left: 0,
            top: banner_height,
            right: width,
            bottom: banner_height + app.px(3),
        },
        theme::ACCENT,
    );

    let icon_top = banner_height - app.px(38);
    render_icon_tile(
        hdc,
        app,
        RECT {
            left: pad,
            top: icon_top,
            right: pad + icon_size,
            bottom: icon_top + icon_size,
        },
    );

    let font_title = paint::create_font(app.px(21), 600, "Segoe UI");
    let font_body = paint::create_font(app.px(13), 400, "Segoe UI");
    let font_small = paint::create_font(app.px(11), 600, "Segoe UI");
    let font_timer = paint::create_font(app.px(30), 600, "Consolas");

    // Name of the game
    paint::draw_text(
        hdc,
        &app.title,
        RECT {
            left: pad,
            top: app.px(200),
            right: width - pad,
            bottom: app.px(234),
        },
        font_title,
        theme::TEXT,
        DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
    );

    // "Simulation running" label
    let pill_label = app.texts.running;
    let (label_width, _) = measure_text(hdc, pill_label, font_body);
    let pill_rect = RECT {
        left: pad,
        top: app.px(242),
        right: pad + label_width + app.px(38),
        bottom: app.px(242) + app.px(28),
    };
    paint::fill_round_rect(
        hdc,
        pill_rect,
        app.px(14),
        theme::SURFACE_SOFT,
        Some((theme::SEPARATOR, 1)),
    );
    let dot = app.px(8);
    let dot_top = pill_rect.top + (pill_rect.bottom - pill_rect.top - dot) / 2;
    paint::fill_round_rect(
        hdc,
        RECT {
            left: pill_rect.left + app.px(11),
            top: dot_top,
            right: pill_rect.left + app.px(11) + dot,
            bottom: dot_top + dot,
        },
        dot / 2,
        theme::ONLINE,
        None,
    );
    paint::draw_text(
        hdc,
        pill_label,
        RECT {
            left: pill_rect.left + app.px(27),
            top: pill_rect.top,
            right: pill_rect.right,
            bottom: pill_rect.bottom,
        },
        font_body,
        theme::TEXT,
        DT_LEFT | DT_SINGLELINE | DT_VCENTER,
    );

    paint::draw_separator(hdc, pad, width - pad, app.px(288), app.px(1));

    // Elapsed time
    paint::draw_text(
        hdc,
        app.texts.elapsed,
        RECT {
            left: pad,
            top: app.px(302),
            right: width - pad,
            bottom: app.px(318),
        },
        font_small,
        theme::TEXT_MUTED,
        DT_LEFT | DT_SINGLELINE | DT_VCENTER,
    );
    paint::draw_text(
        hdc,
        &format_clock(app.started.elapsed().as_secs()),
        RECT {
            left: pad,
            top: app.px(320),
            right: width - pad,
            bottom: app.px(360),
        },
        font_timer,
        theme::TEXT,
        DT_LEFT | DT_SINGLELINE | DT_VCENTER,
    );

    // Time left, on the right, when the window closes by itself
    if let Some(seconds) = app.seconds_left() {
        paint::draw_text(
            hdc,
            app.texts.closes_in,
            RECT {
                left: width / 2,
                top: app.px(302),
                right: width - pad,
                bottom: app.px(318),
            },
            font_small,
            theme::TEXT_MUTED,
            DT_RIGHT | DT_SINGLELINE | DT_VCENTER,
        );
        paint::draw_text(
            hdc,
            &format_clock(seconds),
            RECT {
                left: width / 2,
                top: app.px(320),
                right: width - pad,
                bottom: app.px(360),
            },
            font_timer,
            theme::TEXT,
            DT_RIGHT | DT_SINGLELINE | DT_VCENTER,
        );
    }

    // Instructions
    paint::draw_text(
        hdc,
        app.texts.hint,
        RECT {
            left: pad,
            top: app.px(372),
            right: width - pad,
            bottom: height - app.px(60),
        },
        font_body,
        theme::TEXT_MUTED,
        DT_LEFT | DT_WORDBREAK,
    );

    // Bottom of the window: link and name of the application
    paint::draw_separator(hdc, pad, width - pad, height - app.px(52), app.px(1));

    let link_label = app.texts.source_link;
    let (link_width, _) = measure_text(hdc, link_label, font_body);
    let link_rect = RECT {
        left: pad,
        top: height - app.px(40),
        right: pad + link_width,
        bottom: height - app.px(16),
    };
    paint::draw_text(
        hdc,
        link_label,
        link_rect,
        font_body,
        theme::LINK,
        DT_LEFT | DT_SINGLELINE | DT_VCENTER,
    );
    // Underline of the link
    paint::fill_rect(
        hdc,
        RECT {
            left: link_rect.left,
            top: link_rect.bottom - app.px(5),
            right: link_rect.right,
            bottom: link_rect.bottom - app.px(5) + app.px(1).max(1),
        },
        theme::LINK,
    );
    app.link_rect = link_rect;

    paint::draw_text(
        hdc,
        "Discord Quest Completer",
        RECT {
            left: width / 2,
            top: link_rect.top,
            right: width - pad,
            bottom: link_rect.bottom,
        },
        font_small,
        theme::TEXT_MUTED,
        DT_RIGHT | DT_SINGLELINE | DT_VCENTER,
    );

    unsafe {
        let _ = DeleteObject(font_title.into());
        let _ = DeleteObject(font_body.into());
        let _ = DeleteObject(font_small.into());
        let _ = DeleteObject(font_timer.into());
    }
}

/// Draws the window in memory, then copies it to the screen in one go to avoid flicker.
unsafe fn on_paint(hwnd: HWND) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let hdc = BeginPaint(hwnd, &mut ps);

        let mut client = RECT::default();
        let _ = GetClientRect(hwnd, &mut client);

        let buffer_dc = CreateCompatibleDC(Some(hdc));
        let buffer_bitmap =
            CreateCompatibleBitmap(hdc, client.right - client.left, client.bottom - client.top);
        let old_bitmap = SelectObject(buffer_dc, buffer_bitmap.into());

        if let Some(app) = state() {
            render(buffer_dc, client, app);
        }

        let _ = BitBlt(
            hdc,
            0,
            0,
            client.right - client.left,
            client.bottom - client.top,
            Some(buffer_dc),
            0,
            0,
            SRCCOPY,
        );

        SelectObject(buffer_dc, old_bitmap);
        let _ = DeleteObject(buffer_bitmap.into());
        let _ = DeleteDC(buffer_dc);
        let _ = EndPaint(hwnd, &ps);
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match msg {
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            // Tells Windows not to erase the background: WM_PAINT redraws everything.
            WM_ERASEBKGND => LRESULT(1),
            WM_PAINT => {
                on_paint(hwnd);
                LRESULT(0)
            }
            WM_TIMER if wparam.0 == TIMER_ID => {
                if state().and_then(|app| app.seconds_left()) == Some(0) {
                    let _ = DestroyWindow(hwnd);
                } else {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_SETCURSOR => {
                let mut point = POINT::default();
                if GetCursorPos(&mut point).is_ok() && ScreenToClient(hwnd, &mut point).as_bool() {
                    if let Some(app) = state() {
                        if point_in_rect(&app.link_rect, point.x, point.y) {
                            if let Ok(cursor) = LoadCursorW(None, IDC_HAND) {
                                SetCursor(Some(cursor));
                                return LRESULT(1);
                            }
                        }
                    }
                }
                if let Ok(cursor) = LoadCursorW(None, IDC_ARROW) {
                    SetCursor(Some(cursor));
                }
                LRESULT(1)
            }
            WM_LBUTTONUP => {
                let x = (lparam.0 & 0xFFFF) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                let clicked = state()
                    .map(|app| point_in_rect(&app.link_rect, x, y))
                    .unwrap_or(false);
                if clicked {
                    let url = paint::wide(SOURCE_URL);
                    let operation = paint::wide("open");
                    ShellExecuteW(
                        None,
                        PCWSTR(operation.as_ptr()),
                        PCWSTR(url.as_ptr()),
                        None,
                        None,
                        SW_SHOWNORMAL,
                    );
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

fn create_native_window(title: &str) -> Result<(HWND, HINSTANCE), Box<dyn std::error::Error>> {
    unsafe {
        let instance = GetModuleHandleW(None)?;
        // `wide` keeps every character of titles such as 蒼の彼方のフォーリズム.
        let class_name = paint::wide("DiscordQuestCompleter");
        let window_title = paint::wide(title);

        let wc = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: HINSTANCE(instance.0),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            hIcon: LoadIconW(Some(HINSTANCE(instance.0)), PCWSTR(1 as _)).unwrap_or_default(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };

        RegisterClassW(&wc);

        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            PCWSTR(class_name.as_ptr()),
            PCWSTR(window_title.as_ptr()),
            WINDOW_STYLE_FIXED,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            WIDTH,
            HEIGHT,
            None,
            None,
            Some(HINSTANCE(instance.0)),
            None,
        );

        match hwnd {
            Ok(hwnd) if !hwnd.0.is_null() => {
                // Dark title bar. Older versions of Windows ignore this setting.
                let dark: windows::core::BOOL = true.into();
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_USE_IMMERSIVE_DARK_MODE,
                    &dark as *const _ as *const core::ffi::c_void,
                    std::mem::size_of::<windows::core::BOOL>() as u32,
                );
                Ok((hwnd, HINSTANCE(instance.0)))
            }
            _ => Err("Failed to create window".into()),
        }
    }
}

/// Gives the window its final size and centres it on the screen.
fn size_and_center(hwnd: HWND, scale: f32) -> Result<(), windows::core::Error> {
    unsafe {
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: (WIDTH as f32 * scale).round() as i32,
            bottom: (HEIGHT as f32 * scale).round() as i32,
        };
        AdjustWindowRect(&mut rect, WINDOW_STYLE_FIXED, false)?;

        let outer_width = rect.right - rect.left;
        let outer_height = rect.bottom - rect.top;
        let x = (GetSystemMetrics(SM_CXSCREEN) - outer_width) / 2;
        let y = (GetSystemMetrics(SM_CYSCREEN) - outer_height) / 2;

        SetWindowPos(
            hwnd,
            None,
            x.max(0),
            y.max(0),
            outer_width,
            outer_height,
            SWP_NOZORDER,
        )
    }
}

fn main() {
    let config = parse_args();

    unsafe {
        // Without this call, the window is blurry when the display scale is above 100 %.
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }

    let tray_menu = tray_icon::menu::Menu::new();
    let quit_i = tray_icon::menu::MenuItem::new(config.texts.quit, true, None);
    let show_i = tray_icon::menu::MenuItem::new(config.texts.show, true, None);
    let hide_i = tray_icon::menu::MenuItem::new(config.texts.hide, true, None);

    let _tray_menu = tray_menu.append_items(&[
        &show_i,
        &hide_i,
        &tray_icon::menu::PredefinedMenuItem::separator(),
        &quit_i,
    ]);

    let _tray = create_tray_icon(tray_menu, &config.title);

    let (hwnd, _instance) = match create_native_window(&config.title) {
        Ok(result) => result,
        Err(e) => {
            eprintln!("Failed to create window: {}", e);
            return;
        }
    };

    // GDI+ is the part of Windows that reads images. It must be started first.
    let _gdiplus_token = paint::init_gdiplus();

    let scale = unsafe {
        let dpi = GetDpiForWindow(hwnd);
        if dpi == 0 {
            1.0
        } else {
            dpi as f32 / 96.0
        }
    };

    let mut app = Box::new(AppState {
        initial: title_initial(&config.title),
        title: config.title.clone(),
        texts: config.texts,
        banner: config.banner.as_deref().and_then(Art::load),
        icon: config.icon.as_deref().and_then(Art::load),
        started: Instant::now(),
        stop_after: config.stop_after,
        link_rect: RECT::default(),
        scale,
    });

    unsafe {
        STATE_PTR = app.as_mut() as *mut AppState;
    }

    let _ = size_and_center(hwnd, scale);

    unsafe {
        SetTimer(Some(hwnd), TIMER_ID, 1000, None);

        if config.start_minimized {
            // Start hidden: no window and no taskbar button, only the tray icon.
            let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let new_ex_style = (ex_style & !WS_EX_APPWINDOW.0 as isize)
                | WS_EX_TOOLWINDOW.0 as isize
                | WS_EX_TRANSPARENT.0 as isize
                | WS_EX_LAYERED.0 as isize;

            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_ex_style);
            let _ = ShowWindow(hwnd, SW_HIDE);
        } else {
            // Show the window without taking the focus from the current one.
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }

        // Main loop: runs until the window is closed
        let mut msg = MSG::default();
        loop {
            // Clicks in the menu of the tray icon
            if let Ok(event) = tray_icon::menu::MenuEvent::receiver().try_recv() {
                if event.id == quit_i.id() {
                    PostQuitMessage(0);
                }

                if event.id == show_i.id() {
                    // Restore the window and its taskbar button
                    let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
                    let new_ex_style = (ex_style
                        & !(WS_EX_TOOLWINDOW.0 as isize
                            | WS_EX_TRANSPARENT.0 as isize
                            | WS_EX_LAYERED.0 as isize))
                        | WS_EX_APPWINDOW.0 as isize;

                    SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_ex_style);
                    let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
                    let _ = SetForegroundWindow(hwnd);
                }

                if event.id == hide_i.id() {
                    // Same state as with the `--tray` option
                    let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
                    let new_ex_style = (ex_style & !WS_EX_APPWINDOW.0 as isize)
                        | WS_EX_TOOLWINDOW.0 as isize
                        | WS_EX_TRANSPARENT.0 as isize
                        | WS_EX_LAYERED.0 as isize;

                    SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_ex_style);
                    let _ = ShowWindow(hwnd, SW_HIDE);
                }
            }

            let ret = GetMessageW(&mut msg, None, 0, 0);
            if ret.0 == 0 || ret.0 == -1 {
                break;
            }

            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        STATE_PTR = std::ptr::null_mut();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_closing_time() {
        assert_eq!(parse_stop_after("900"), Some(Duration::from_secs(900)));
        for invalid in ["0", "-5", "abc", "1.5", ""] {
            assert_eq!(parse_stop_after(invalid), None, "{invalid:?}");
        }
    }

    #[test]
    fn writes_the_time() {
        assert_eq!(format_clock(0), "00:00:00");
        assert_eq!(format_clock(900), "00:15:00");
        assert_eq!(format_clock(3661), "01:01:01");
    }
}
