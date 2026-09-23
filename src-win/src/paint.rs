//! Dessin de la fenetre de simulation : illustrations GDI+ et primitives GDI.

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

/// Convertit une chaine Rust en tampon UTF-16 termine par un zero.
pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Initialise GDI+. Doit etre appele avant tout chargement d'illustration.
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

/// Une illustration chargee en memoire par GDI+.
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
    /// Charge une image depuis le disque ; `None` si le fichier est absent ou illisible.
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

    /// Dessine l'illustration en remplissant `dst` et en rognant le debordement
    /// (equivalent de `object-fit: cover`).
    ///
    /// `brightness` (1.0 = intact) assombrit l'image pour qu'elle serve de toile
    /// de fond lisible derriere le texte et la tuile d'icone.
    pub fn draw_cover(&self, hdc: HDC, dst: RECT, brightness: f32) {
        let dst_w = dst.right - dst.left;
        let dst_h = dst.bottom - dst.top;
        if dst_w <= 0 || dst_h <= 0 {
            return;
        }

        // Comparaison des rapports d'aspect en produits croises, pour rester en entiers.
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

    /// Dessine l'illustration entierement visible et centree dans `dst`
    /// (equivalent de `object-fit: contain`).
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

            // Une matrice de couleurs sert d'assombrissement : GDI ne connait pas
            // la transparence, c'est le moyen le plus simple d'obtenir un voile.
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

/// Remplit un rectangle d'une couleur unie.
pub fn fill_rect(hdc: HDC, rect: RECT, color: COLORREF) {
    unsafe {
        let brush = CreateSolidBrush(color);
        FillRect(hdc, &rect, brush);
        let _ = DeleteObject(brush.into());
    }
}

/// Degrade vertical, utilise comme banniere de secours.
pub fn fill_gradient(hdc: HDC, rect: RECT, top: COLORREF, bottom: COLORREF) {
    // TRIVERTEX attend des composantes 16 bits : on decale l'octet vers le poids fort.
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

/// Rectangle aux coins arrondis, avec bordure optionnelle.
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

/// Dessine `art` en le rognant aux coins arrondis de `rect`.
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

/// Cree une police de `height` pixels dans la fonte demandee.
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

/// Ecrit du texte dans `rect` avec la police et la couleur fournies.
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

/// Filet de separation horizontal.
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
