//! Color scheme definitions.

use crate::colorscheme::{Color, Themes};

/* ********************************************************************************************** *
 *                                             Types                                              *
 * ********************************************************************************************** */

/// Color scheme definition.
#[derive(Debug, PartialEq)]
pub struct ColorScheme<const C: usize, const V: usize> {
    /// Color scheme name.
    pub name: String,
    /// Color scheme color palettes.
    pub palettes: Palettes<C, V>,
    /// Color scheme themes.
    pub themes: Themes,
}

/// Named color palette.
#[derive(Debug, PartialEq)]
pub struct NamedPalette<const C: usize> {
    /// Palette name.
    pub name: String,
    /// Palette color definitions.
    pub colors: [Color; C],
}

/// Unnamed color palette.
#[derive(Debug, PartialEq)]
pub struct Palette<const C: usize> {
    /// Palette color definitions.
    pub colors: [Color; C],
}

/// Color scheme palette options.
#[derive(Debug, PartialEq)]
pub enum Palettes<const C: usize, const V: usize> {
    /// Single palette (monokai).
    Single(Palette<C>),
    /// Multiple palettes (catppuccin).
    Multiple([NamedPalette<C>; V]),
}
