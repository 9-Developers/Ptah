//! Color scheme definitions.

use crate::{
    colorscheme::{CodeTheme, Color, TerminalTheme, TextSize, Themes, UiTheme, Usage},
    contrast::{ApcaBand, WcagLevel},
};

/* ********************************************************************************************** *
 *                                             Types                                              *
 * ********************************************************************************************** */

/// Accessibility level claimed for every pairing in a color scheme.
#[derive(Debug, Eq, PartialEq)]
pub enum AccessibilityClaim {
    /// WCAG level only.
    Wcag(WcagLevel),
    /// APCA Lc bands only.
    Apca(ApcaClaim),
    /// WCAG level and APCA Lc bands.
    Both(WcagLevel, ApcaClaim),
}

/// APCA Lc band claimed for each [`Usage`].
#[derive(Debug, Eq, PartialEq)]
pub struct ApcaClaim {
    /// Band for normal-size text.
    pub text: ApcaBand,
    /// Band for large text.
    pub large_text: ApcaBand,
    /// Band for UI elements.
    pub ui: ApcaBand,
}

/// Color scheme definition.
///
/// Themes refer to colors by index, and the same index is used in every palette. A color scheme
/// can be built in any state: call [`ColorScheme::validate`] before relying on its indices.
#[derive(Debug, PartialEq)]
pub struct ColorScheme {
    /// Color scheme name.
    pub name: String,
    /// Claimed accessibility level, or `None` to make no claim.
    pub claim: Option<AccessibilityClaim>,
    /// Color scheme color palettes.
    pub palettes: Palettes,
    /// Themes for every palette that does not override them.
    ///
    /// Use [`ColorScheme::variants`] to get the themes that apply to a palette.
    pub shared_themes: Themes,
}

/// Named color palette.
#[derive(Debug, PartialEq)]
pub struct NamedPalette {
    /// Palette name.
    pub name: String,
    /// Palette color definitions.
    pub colors: Vec<Color>,
    /// Themes that replace the color scheme's shared themes for this palette.
    ///
    /// Each kind of theme is replaced as a whole. `None` means use the shared theme.
    pub themes: Themes,
}

/// Unnamed color palette.
#[derive(Debug, PartialEq)]
pub struct Palette {
    /// Palette color definitions.
    pub colors: Vec<Color>,
}

/// Color scheme palette options.
#[derive(Debug, PartialEq)]
pub enum Palettes {
    /// Single palette (monokai).
    Single(Palette),
    /// Multiple palettes (catppuccin).
    Multiple(Vec<NamedPalette>),
}

/// A palette and the themes that apply to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Variant<'a> {
    /// Palette name, or `None` if the color scheme has a single palette.
    pub name: Option<&'a str>,
    /// Palette color definitions.
    pub colors: &'a [Color],
    /// Code editor theme.
    pub code: Option<&'a CodeTheme>,
    /// Terminal theme.
    pub terminal: Option<&'a TerminalTheme>,
    /// UI theme.
    pub ui: Option<&'a UiTheme>,
}

/* ********************************************************************************************** *
 *                                        Implementations                                         *
 * ********************************************************************************************** */

impl AccessibilityClaim {
    /// Claimed WCAG level.
    #[must_use]
    pub const fn wcag(&self) -> Option<WcagLevel> {
        match self {
            Self::Wcag(level) | Self::Both(level, _) => Some(*level),
            Self::Apca(_) => None,
        }
    }

    /// Claimed APCA bands.
    #[must_use]
    pub const fn apca(&self) -> Option<&ApcaClaim> {
        match self {
            Self::Apca(claim) | Self::Both(_, claim) => Some(claim),
            Self::Wcag(_) => None,
        }
    }
}

impl ApcaClaim {
    /// Band claimed for a usage, or `None` if it has no requirement.
    #[must_use]
    pub const fn band(&self, usage: Usage) -> Option<ApcaBand> {
        match usage {
            Usage::Exempt => None,
            Usage::Ui => Some(self.ui),
            Usage::Text {
                size: TextSize::Large,
                ..
            } => Some(self.large_text),
            Usage::Text {
                size: TextSize::Normal,
                ..
            } => Some(self.text),
        }
    }
}

impl ColorScheme {
    /// Every palette with the themes that apply to it, in definition order.
    #[must_use]
    pub fn variants(&self) -> Vec<Variant<'_>> {
        let shared = &self.shared_themes;

        match &self.palettes {
            Palettes::Single(palette) => vec![Variant {
                name: None,
                colors: &palette.colors,
                code: shared.code.as_ref(),
                terminal: shared.terminal.as_ref(),
                ui: shared.ui.as_ref(),
            }],
            Palettes::Multiple(palettes) => palettes
                .iter()
                .map(
                    |NamedPalette {
                         name,
                         colors,
                         themes,
                     }| Variant {
                        name: Some(name),
                        colors,
                        code: themes.code.as_ref().or(shared.code.as_ref()),
                        terminal: themes.terminal.as_ref().or(shared.terminal.as_ref()),
                        ui: themes.ui.as_ref().or(shared.ui.as_ref()),
                    },
                )
                .collect(),
        }
    }
}

/* ********************************************************************************************** *
 *                                             Tests                                              *
 * ********************************************************************************************** */

#[allow(non_snake_case)]
#[cfg(test)]
mod tests {
    use super::*;
    use crate::colorscheme::test_util::{palette, single, surface, terminal, ui};

    fn scheme(palettes: Palettes, shared_themes: Themes) -> ColorScheme {
        ColorScheme {
            name: String::from("Test"),
            claim: None,
            palettes,
            shared_themes,
        }
    }

    /// Two palettes, where only the second has its own themes.
    fn overridden(themes: Themes) -> Palettes {
        Palettes::Multiple(vec![
            palette("Dark", &["Base", "Text"]),
            NamedPalette {
                themes,
                ..palette("Light", &["Base", "Text"])
            },
        ])
    }

    #[test]
    fn GIVEN_no_overrides_WHEN_resolved_THEN_variants_use_shared_themes() {
        let scheme = scheme(overridden(Themes::default()), terminal(0, None));

        let variants = scheme.variants();

        assert_eq!(
            variants
                .iter()
                .map(|variant| variant.name)
                .collect::<Vec<_>>(),
            [Some("Dark"), Some("Light")]
        );
        for variant in variants {
            assert_eq!(variant.colors.len(), 2);
            assert!(variant.terminal.is_some());
            assert_eq!(variant.terminal, scheme.shared_themes.terminal.as_ref());
            assert!(variant.ui.is_none());
            assert!(variant.code.is_none());
        }
    }

    #[test]
    fn GIVEN_ui_override_WHEN_resolved_THEN_replaces_only_that_palettes_ui_theme() {
        let shared = Themes {
            ui: ui(surface("Main", 0, 1), None).ui,
            ..terminal(0, None)
        };
        let own = ui(surface("Main", 1, 0), None);
        let scheme = scheme(overridden(own), shared);

        let variants = scheme.variants();

        assert_eq!(variants[0].ui, scheme.shared_themes.ui.as_ref());
        assert_eq!(variants[1].ui, ui(surface("Main", 1, 0), None).ui.as_ref());
        for variant in variants {
            assert_eq!(variant.terminal, terminal(0, None).terminal.as_ref());
        }
    }

    #[test]
    fn GIVEN_override_of_kind_not_shared_WHEN_resolved_THEN_only_that_palette_has_it() {
        let own = ui(surface("Main", 0, 1), None);
        let scheme = scheme(overridden(own), terminal(0, None));

        let variants = scheme.variants();

        assert!(variants[0].ui.is_none());
        assert!(variants[1].ui.is_some());
    }

    #[test]
    fn GIVEN_single_palette_WHEN_resolved_THEN_returns_one_unnamed_variant() {
        let scheme = scheme(single(), terminal(0, None));

        let variants = scheme.variants();

        assert_eq!(variants.len(), 1);
        assert_eq!(variants[0].name, None);
        assert_eq!(variants[0].colors.len(), 3);
        assert!(variants[0].terminal.is_some());
    }
}
