//! Colours of the simulation window.

use windows::Win32::Foundation::COLORREF;

/// Windows stores colours as blue, green, red. This function accepts the usual order.
pub const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF((r as u32) | ((g as u32) << 8) | ((b as u32) << 16))
}

/// Background of the window.
pub const BACKGROUND: COLORREF = rgb(0x14, 0x15, 0x1B);
/// Background of the icon tile.
pub const SURFACE: COLORREF = rgb(0x23, 0x26, 0x35);
/// Background of the "Simulation running" label.
pub const SURFACE_SOFT: COLORREF = rgb(0x1E, 0x20, 0x29);
/// Main accent colour.
pub const ACCENT: COLORREF = rgb(0x58, 0x65, 0xF2);
/// Darker accent, used at the bottom of the gradient.
pub const ACCENT_DARK: COLORREF = rgb(0x27, 0x2C, 0x5E);
/// Main text.
pub const TEXT: COLORREF = rgb(0xF2, 0xF3, 0xF5);
/// Secondary text.
pub const TEXT_MUTED: COLORREF = rgb(0x8A, 0x90, 0xA2);
/// Link at the bottom of the window.
pub const LINK: COLORREF = rgb(0x8A, 0xA1, 0xFF);
/// Green dot of the "Simulation running" label.
pub const ONLINE: COLORREF = rgb(0x3B, 0xA5, 0x5D);
/// Horizontal lines.
pub const SEPARATOR: COLORREF = rgb(0x26, 0x28, 0x32);
