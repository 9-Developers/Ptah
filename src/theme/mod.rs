//! Theme definition.

pub mod apca;
pub mod color;
pub mod wcag;

use std::collections::HashMap;

pub use apca::*;
pub use color::*;
pub use wcag::*;

/* ********************************************************************************************** *
 *                                             Types                                              *
 * ********************************************************************************************** */

/// Contrast calculations.
#[derive(Debug, PartialEq)]
pub struct Contrast {
    /// APCA contrast.
    pub(crate) apca: Apca,
    /// WCAG contrast.
    pub(crate) wcag: Wcag,
}

/// Theme/colorscheme definition.
#[derive(Debug, PartialEq)]
pub struct Theme {
    /// Theme name.
    pub name: String,
    /// Theme variants.
    pub variants: Vec<Variant>,
}

/// Theme variant (light, dark, frappe, etc.).
#[derive(Debug, PartialEq)]
pub struct Variant {
    /// Color definitions.
    pub colors: Vec<Color>,
    /// Contrast calculations.
    pub contrast_map: HashMap<String, HashMap<String, Contrast>>,
    /// Variant name.
    pub name: String,
    /// Indices into `colors` for terminal colors.
    pub term_color_indices: [isize; 16],
}

/* ********************************************************************************************** *
 *                                        Implementations                                         *
 * ********************************************************************************************** */

impl Theme {
    #[must_use]
    pub fn from(name: &str, variants: Vec<Variant>) -> Self {
        Self {
            name: name.to_string(),
            variants,
        }
    }
}

impl Variant {
    #[must_use]
    pub fn from(name: &str, colors: Vec<Color>) -> Self {
        let mut contrast_map: HashMap<String, HashMap<String, Contrast>> = HashMap::new();

        for background_color in &colors {
            if !is_background(background_color) {
                continue;
            }

            let mut background_map: HashMap<String, Contrast> = HashMap::new();

            for foreground_color in &colors {
                if is_foreground(foreground_color) {
                    background_map.insert(
                        foreground_color.name.clone(),
                        Contrast {
                            apca: Apca::from_color(foreground_color, background_color),
                            wcag: Wcag::from_color(foreground_color, background_color),
                        },
                    );
                }
            }

            contrast_map.insert(background_color.name.clone(), background_map);
        }

        Self {
            colors,
            contrast_map,
            name: name.to_string(),
            term_color_indices: [-1; 16],
        }
    }
}

/* ********************************************************************************************** *
 *                                        Public functions                                        *
 * ********************************************************************************************** */

#[inline]
#[must_use]
pub fn is_background(
    Color {
        flags,
        name: _,
        oklch: _,
        rgb: _,
    }: &Color,
) -> bool {
    (flags & DANGER_BACKGROUND_FLAG != 0)
        || (flags & INFO_BACKGROUND_FLAG != 0)
        || (flags & PRIMARY_BACKGROUND_FLAG != 0)
        || (flags & SECONDARY_BACKGROUND_FLAG != 0)
        || (flags & SUCCESS_BACKGROUND_FLAG != 0)
        || (flags & WARNING_BACKGROUND_FLAG != 0)
}

#[inline]
#[must_use]
pub fn is_element(
    Color {
        flags,
        name: _,
        oklch: _,
        rgb: _,
    }: &Color,
) -> bool {
    (flags & BORDER_ACTIVE_FLAG != 0)
        || (flags & BORDER_INACTIVE_FLAG != 0)
        || (flags & CURSOR_FLAG != 0)
        || (flags & DANGER_ELEMENT_FLAG != 0)
        || (flags & FOCUS_FLAG != 0)
        || (flags & INFO_ELEMENT_FLAG != 0)
        || (flags & SECONDARY_ELEMENT_FLAG != 0)
        || (flags & SUCCESS_ELEMENT_FLAG != 0)
        || (flags & WARNING_ELEMENT_FLAG != 0)
}

#[inline]
#[must_use]
pub fn is_foreground(
    Color {
        flags,
        name: _,
        oklch: _,
        rgb: _,
    }: &Color,
) -> bool {
    (flags & DANGER_FOREGROUND_FLAG != 0)
        || (flags & INFO_FOREGROUND_FLAG != 0)
        || (flags & PRIMARY_FOREGROUND_FLAG != 0)
        || (flags & SECONDARY_FOREGROUND_FLAG != 0)
        || (flags & SUCCESS_FOREGROUND_FLAG != 0)
        || (flags & WARNING_FOREGROUND_FLAG != 0)
}
