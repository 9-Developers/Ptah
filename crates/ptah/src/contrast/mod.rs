//! Theme compiler.

pub mod apca;
pub mod wcag;

pub use apca::*;
pub use wcag::*;

/// Contrast calculations.
#[derive(Debug, PartialEq)]
pub struct Contrast {
    /// APCA contrast.
    pub(crate) apca: Apca,
    /// WCAG contrast.
    pub(crate) wcag: Wcag,
}
