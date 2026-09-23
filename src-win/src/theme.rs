//! Palette et helpers de dessin de la fenetre de simulation.
//!
//! Les couleurs sont exprimees en `COLORREF`, c'est-a-dire `0x00BBGGRR` :
//! `rgb()` evite d'avoir a inverser les octets a la main.

use windows::Win32::Foundation::COLORREF;

pub const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF((r as u32) | ((g as u32) << 8) | ((b as u32) << 16))
}

/// Fond principal de la fenetre.
pub const BACKGROUND: COLORREF = rgb(0x14, 0x15, 0x1B);
/// Fond des zones sans illustration (banniere de secours, tuile d'icone).
pub const SURFACE: COLORREF = rgb(0x23, 0x26, 0x35);
/// Fond des elements secondaires (pastille d'etat).
pub const SURFACE_SOFT: COLORREF = rgb(0x1E, 0x20, 0x29);
/// Bleu Discord, utilise comme accent.
pub const ACCENT: COLORREF = rgb(0x58, 0x65, 0xF2);
/// Variante sombre de l'accent pour les degrades de secours.
pub const ACCENT_DARK: COLORREF = rgb(0x27, 0x2C, 0x5E);
/// Texte principal.
pub const TEXT: COLORREF = rgb(0xF2, 0xF3, 0xF5);
/// Texte secondaire.
pub const TEXT_MUTED: COLORREF = rgb(0x8A, 0x90, 0xA2);
/// Couleur du lien du pied de page.
pub const LINK: COLORREF = rgb(0x8A, 0xA1, 0xFF);
/// Indicateur « en cours ».
pub const ONLINE: COLORREF = rgb(0x3B, 0xA5, 0x5D);
/// Filets de separation.
pub const SEPARATOR: COLORREF = rgb(0x26, 0x28, 0x32);
