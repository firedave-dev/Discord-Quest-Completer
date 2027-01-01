//! Drawing tools of the simulation window: images, shapes and text.

use windows::core::PCWSTR;
use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::{
    CreateFontW, CreatePen, CreateRoundRectRgn, CreateSolidBrush, DeleteObject, DrawTextW,
    FillRect, GradientFill, RoundRect, SelectClipRgn, SelectObject, SetBkMode, SetTextColor,
    CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, DRAW_TEXT_FORMAT,
    FF_DONTCARE, GRADIENT_FILL_RECT_V, GRADIENT_RECT, HDC, HFONT, OUT_DEFAULT_PRECIS, PS_SOLID,
    TRANSPARENT, TRIVERTEX,
};
use windows::Win32::Graphics::GdiPlus::{
    GdipCreateBitmapFromFile, GdipCreateFromHDC, GdipCreateImageAttributes, GdipDeleteGraphics,
    GdipDisposeImage, GdipDisposeImageAttributes, GdipDrawImageRectRectI, GdipGetImageHeight,
    GdipGetImageWidth, GdipSetImageAttributesColorMatrix, GdipSetInterpolationMode,
    GdiplusStartup, GdiplusStartupInput, GdiplusStartupOutput, ColorAdjustTypeBitmap, ColorMatrix,
    ColorMatrixFlagsDefault, GpBitmap, GpGraphics, GpImage, GpImageAttributes,
    InterpolationModeHighQualityBicubic, Status, UnitPixel,
};

use crate::theme;

const GDIPLUS_OK: Status = Status(0);

/// Converts a text to the format expected by Windows (UTF-16, ending with a zero).
pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Starts GDI+, the part of Windows that reads images. Call it before `Art::load`.
pub fn init_gdiplus() -> Option<usize> {
    unsafe {
        let input = GdiplusStartupInput {
            GdiplusVersion: 1,
            ..Default::default()
        };
        let mut token: usize = 0;
        let mut output = GdiplusStartupOutput::default();
        if GdiplusStartup(&mut token, &input, &mut output) == GDIPLUS_OK {
            Some(token)
        } else {
            None
        }
    }
}

/// An image loaded in memory.
pub struct Art {
    image: *mut GpImage,
    width: i32,
    height: i32,
}

impl Drop for Art {
    fn drop(&mut self) {
        unsafe {
            GdipDisposeImage(self.image);
        }
    }
}

impl Art {
    /// Loads an image file. Returns `None` if it is missing or unreadable.
    pub fn load(path: &std::path::Path) -> Option<Art> {
        unsafe {
            let wide_path = wide(&path.to_string_lossy());
            let mut bitmap: *mut GpBitmap = std::ptr::null_mut();
            if GdipCreateBitmapFromFile(PCWSTR(wide_path.as_ptr()), &mut bitmap) != GDIPLUS_OK
                || bitmap.is_null()
            {
                return None;
            }

            let image = bitmap as *mut GpImage;
            let mut width: u32 = 0;
            let mut height: u32 = 0;
            if GdipGetImageWidth(image, &mut width) != GDIPLUS_OK
                || GdipGetImageHeight(image, &mut height) != GDIPLUS_OK
                || width == 0
                || height == 0
            {
                GdipDisposeImage(image);
                return None;
            }

            Some(Art {
                image,
                width: width as i32,
                height: height as i32,
            })
        }
    }

    /// Fills the whole `dst` area with the image, cropping what does not fit.
    ///
    /// `brightness` darkens the image: 1.0 leaves it unchanged, 0.0 makes it black.
    pub fn draw_cover(&self, hdc: HDC, dst: RECT, brightness: f32) {
        let dst_w = dst.right - dst.left;
        let dst_h = dst.bottom - dst.top;
        if dst_w <= 0 || dst_h <= 0 {
            return;
        }

        // Is the image wider than the area? Then crop the sides, otherwise the top and bottom.
        let (src_w, src_h) = if self.width * dst_h > dst_w * self.height {
            (self.height * dst_w / dst_h, self.height)
        } else {
            (self.width, self.width * dst_h / dst_w)
        };

        self.blit(
            hdc,
            dst,
            (self.width - src_w) / 2,
            (self.height - src_h) / 2,
            src_w.max(1),
            src_h.max(1),
            brightness,
        );
    }

    /// Draws the whole image, without cropping, in the centre of the `dst` area.
    pub fn draw_contain(&self, hdc: HDC, dst: RECT) {
        let dst_w = dst.right - dst.left;
        let dst_h = dst.bottom - dst.top;
        if dst_w <= 0 || dst_h <= 0 {
            return;
        }

        let (out_w, out_h) = if self.width * dst_h > dst_w * self.height {
            (dst_w, (self.height * dst_w / self.width).max(1))
        } else {
            ((self.width * dst_h / self.height).max(1), dst_h)
        };

        let offset_x = dst.left + (dst_w - out_w) / 2;
        let offset_y = dst.top + (dst_h - out_h) / 2;
        let target = RECT {
            left: offset_x,
            top: offset_y,
            right: offset_x + out_w,
            bottom: offset_y + out_h,
        };

        self.blit(hdc, target, 0, 0, self.width, self.height, 1.0);
    }

    /// Draws the `src` part of the image in the `dst` area.
    fn blit(
        &self,
        hdc: HDC,
        dst: RECT,
        src_x: i32,
        src_y: i32,
        src_w: i32,
        src_h: i32,
        brightness: f32,
    ) {
        unsafe {
            let mut graphics: *mut GpGraphics = std::ptr::null_mut();
            if GdipCreateFromHDC(hdc, &mut graphics) != GDIPLUS_OK || graphics.is_null() {
                return;
            }
            GdipSetInterpolationMode(graphics, InterpolationModeHighQualityBicubic);

            // To darken the image, its red, green and blue values are multiplied
            // by `brightness`. They are at positions 0, 6 and 12 of the matrix.
            let mut attributes: *mut GpImageAttributes = std::ptr::null_mut();
            if brightness < 1.0 && GdipCreateImageAttributes(&mut attributes) == GDIPLUS_OK {
                let mut matrix = ColorMatrix { m: [0.0; 25] };
                matrix.m[0] = brightness;
                matrix.m[6] = brightness;
                matrix.m[12] = brightness;
                matrix.m[18] = 1.0;
                matrix.m[24] = 1.0;
                GdipSetImageAttributesColorMatrix(
                    attributes,
                    ColorAdjustTypeBitmap,
                    true,
                    &matrix,
                    std::ptr::null(),
                    ColorMatrixFlagsDefault,
                );
            }

            GdipDrawImageRectRectI(
                graphics,
                self.image,
                dst.left,
                dst.top,
                dst.right - dst.left,
                dst.bottom - dst.top,
                src_x,
                src_y,
                src_w,
                src_h,
                UnitPixel,
                attributes,
                0,
                std::ptr::null_mut(),
            );

            if !attributes.is_null() {
                GdipDisposeImageAttributes(attributes);
            }
            GdipDeleteGraphics(graphics);
        }
    }
}

/// Fills a rectangle with a single colour.
pub fn fill_rect(hdc: HDC, rect: RECT, color: COLORREF) {
    unsafe {
        let brush = CreateSolidBrush(color);
        FillRect(hdc, &rect, brush);
        let _ = DeleteObject(brush.into());
    }
}

/// Fills a rectangle with a gradient from `top` to `bottom`.
pub fn fill_gradient(hdc: HDC, rect: RECT, top: COLORREF, bottom: COLORREF) {
    // Windows expects values from 0 to 65535 here, instead of the usual 0 to 255.
    fn channels(color: COLORREF) -> (u16, u16, u16) {
        let expand = |c: u32| ((c & 0xFF) as u16) << 8;
        (
            expand(color.0),
            expand(color.0 >> 8),
            expand(color.0 >> 16),
        )
    }

    unsafe {
        let (r1, g1, b1) = channels(top);
        let (r2, g2, b2) = channels(bottom);
        let vertices = [
            TRIVERTEX {
                x: rect.left,
                y: rect.top,
                Red: r1,
                Green: g1,
                Blue: b1,
                Alpha: 0,
            },
            TRIVERTEX {
                x: rect.right,
                y: rect.bottom,
                Red: r2,
                Green: g2,
                Blue: b2,
                Alpha: 0,
            },
        ];
        let mesh = GRADIENT_RECT {
            UpperLeft: 0,
            LowerRight: 1,
        };
        let _ = GradientFill(
            hdc,
            &vertices,
            &mesh as *const _ as *const core::ffi::c_void,
            1,
            GRADIENT_FILL_RECT_V,
        );
    }
}

/// Draws a rectangle with rounded corners and, if requested, a border.
pub fn fill_round_rect(
    hdc: HDC,
    rect: RECT,
    radius: i32,
    fill: COLORREF,
    border: Option<(COLORREF, i32)>,
) {
    unsafe {
        let brush = CreateSolidBrush(fill);
        let (border_color, border_width) = border.unwrap_or((fill, 1));
        let pen = CreatePen(PS_SOLID, border_width, border_color);
        let old_brush = SelectObject(hdc, brush.into());
        let old_pen = SelectObject(hdc, pen.into());

        let _ = RoundRect(
            hdc,
            rect.left,
            rect.top,
            rect.right,
            rect.bottom,
            radius * 2,
            radius * 2,
        );

        SelectObject(hdc, old_brush);
        SelectObject(hdc, old_pen);
        let _ = DeleteObject(brush.into());
        let _ = DeleteObject(pen.into());
    }
}

/// Draws an image with rounded corners.
pub fn draw_rounded_art(hdc: HDC, art: &Art, rect: RECT, radius: i32) {
    unsafe {
        let region = CreateRoundRectRgn(
            rect.left,
            rect.top,
            rect.right + 1,
            rect.bottom + 1,
            radius * 2,
            radius * 2,
        );
        SelectClipRgn(hdc, Some(region));
        art.draw_contain(hdc, rect);
        SelectClipRgn(hdc, None);
        let _ = DeleteObject(region.into());
    }
}

/// Creates a font. `weight` is 400 for normal text and 600 for semi-bold.
pub fn create_font(height: i32, weight: i32, face: &str) -> HFONT {
    unsafe {
        let face_wide = wide(face);
        CreateFontW(
            -height,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
            PCWSTR(face_wide.as_ptr()),
        )
    }
}

/// Writes text inside `rect`.
pub fn draw_text(
    hdc: HDC,
    text: &str,
    rect: RECT,
    font: HFONT,
    color: COLORREF,
    format: DRAW_TEXT_FORMAT,
) {
    unsafe {
        let mut bounds = rect;
        let old_font = SelectObject(hdc, font.into());
        SetBkMode(hdc, TRANSPARENT);
        SetTextColor(hdc, color);
        let mut buffer: Vec<u16> = text.encode_utf16().collect();
        DrawTextW(hdc, &mut buffer, &mut bounds, format);
        SelectObject(hdc, old_font);
    }
}

/// Draws a horizontal line.
pub fn draw_separator(hdc: HDC, left: i32, right: i32, y: i32, thickness: i32) {
    fill_rect(
        hdc,
        RECT {
            left,
            top: y,
            right,
            bottom: y + thickness.max(1),
        },
        theme::SEPARATOR,
    );
}
