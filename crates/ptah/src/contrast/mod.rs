//! Contrast calculations.

pub mod apca;
pub mod wcag;

pub use apca::*;
pub use wcag::*;

use crate::colorscheme::Rgb;

/// Contrast calculations.
#[derive(Debug, PartialEq)]
pub struct Contrast {
    /// APCA contrast.
    pub apca: Apca,
    /// WCAG contrast.
    pub wcag: Wcag,
}

impl Contrast {
    /// Calculate the WCAG and APCA contrast of `foreground` on an opaque `background`.
    ///
    /// A translucent foreground is blended over the background first.
    #[must_use]
    pub fn from_rgb(foreground: &Rgb, background: &Rgb) -> Self {
        Self {
            apca: Apca::from_rgb(foreground, background),
            wcag: Wcag::from_rgb(foreground, background),
        }
    }
}
