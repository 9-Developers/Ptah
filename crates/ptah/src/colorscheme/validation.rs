//! Color scheme validation.

use std::{
    collections::HashSet,
    error::Error,
    fmt::{self, Display, Formatter},
};

use crate::colorscheme::{Color, ColorScheme, NamedPalette, Palettes, Report, Themes, Variant};

/* ********************************************************************************************** *
 *                                             Types                                              *
 * ********************************************************************************************** */

/// Reasons a color scheme is invalid.
#[derive(Debug, Eq, PartialEq)]
pub enum ColorSchemeError {
    /// A theme refers to a color that the palette does not define.
    ColorIndexOutOfRange {
        /// Name of the palette whose own themes are invalid, or `None` for the shared themes.
        palette: Option<String>,
        /// Color index.
        index: usize,
        /// Number of colors in the palette.
        colors: usize,
    },
    /// Two names are the same when written as CSS variables.
    DuplicateName {
        /// What is named.
        kind: NameKind,
        /// The later of the two names.
        name: String,
    },
    /// A name cannot be written as a CSS variable.
    InvalidName {
        /// What is named.
        kind: NameKind,
        /// The name.
        name: String,
    },
    /// The color scheme has no palettes.
    NoPalettes,
    /// The color scheme has no shared themes.
    NoThemes,
    /// A palette does not define the same color names in the same order as the first palette.
    PaletteMismatch {
        /// Name of the palette that differs from the first one.
        palette: String,
        /// Index of the first color that differs.
        index: usize,
        /// Color name in the first palette, or `None` if it has no color at `index`.
        expected: Option<String>,
        /// Color name in `palette`, or `None` if it has no color at `index`.
        actual: Option<String>,
    },
    /// A surface or terminal background is translucent.
    ///
    /// Contrast depends on what is behind a translucent background, and that is unknown.
    TranslucentBackground {
        /// Palette name, or `None` if the color scheme has a single palette.
        palette: Option<String>,
        /// Color name.
        color: String,
    },
}

/// Things in a color scheme whose names become CSS variables.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NameKind {
    /// A color.
    Color,
    /// A palette.
    Palette,
    /// A UI surface.
    Surface,
}

/* ********************************************************************************************** *
 *                                        Implementations                                         *
 * ********************************************************************************************** */

impl ColorScheme {
    /// Check that the color scheme is well-formed, then measure the contrast of every pairing.
    ///
    /// An unmet accessibility claim is not an error here, because the results are still useful.
    /// Use [`Report::meets_claim`] or [`Report::require_claim`] to check it.
    ///
    /// # Errors
    ///
    /// Returns every structural problem found. Nothing is measured in that case.
    pub fn validate(&self) -> Result<Report<'_>, Vec<ColorSchemeError>> {
        let mut errors = Vec::new();

        if self.shared_themes.is_empty() {
            errors.push(ColorSchemeError::NoThemes);
        }

        match &self.palettes {
            Palettes::Single(palette) => {
                validate_color_names(&palette.colors, &mut errors);
                validate_themes(None, &self.shared_themes, &palette.colors, &mut errors);
            }
            Palettes::Multiple(palettes) => self.validate_palettes(palettes, &mut errors),
        }

        for variant in self.variants() {
            validate_backgrounds(&variant, &mut errors);
        }

        if errors.is_empty() {
            Ok(Report::new(self))
        } else {
            Err(errors)
        }
    }

    fn validate_palettes(&self, palettes: &[NamedPalette], errors: &mut Vec<ColorSchemeError>) {
        let Some((first, rest)) = palettes.split_first() else {
            errors.push(ColorSchemeError::NoPalettes);
            return;
        };

        validate_names(
            NameKind::Palette,
            palettes.iter().map(|palette| palette.name.as_str()),
            errors,
        );
        // The other palettes must have the same color names, so checking them would only repeat
        // the same errors.
        validate_color_names(&first.colors, errors);
        for palette in rest {
            validate_matches(first, palette, errors);
        }

        validate_themes(None, &self.shared_themes, &first.colors, errors);
        for palette in palettes {
            validate_themes(
                Some(&palette.name),
                &palette.themes,
                &palette.colors,
                errors,
            );
        }
    }
}

impl Display for ColorSchemeError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::ColorIndexOutOfRange {
                palette,
                index,
                colors,
            } => {
                match palette {
                    Some(palette) => write!(f, "theme for palette \"{palette}\"")?,
                    None => f.write_str("shared theme")?,
                }
                write!(
                    f,
                    " refers to color index {index}, but the palette has {colors} colors"
                )
            }
            Self::DuplicateName { kind, name } => write!(
                f,
                "{kind} name \"{name}\" is the same CSS variable as another {kind} name"
            ),
            Self::InvalidName { kind, name } => write!(
                f,
                "{kind} name \"{name}\" cannot be a CSS variable: use letters, digits, spaces, \
                 \"-\", and \"_\""
            ),
            Self::NoPalettes => f.write_str("color scheme has no palettes"),
            Self::NoThemes => f.write_str("color scheme has no shared themes"),
            Self::PaletteMismatch {
                palette,
                index,
                expected,
                actual,
            } => {
                write!(f, "palette \"{palette}\" has ")?;
                write_color(f, actual.as_deref())?;
                write!(f, " at index {index}, but the first palette has ")?;
                write_color(f, expected.as_deref())
            }
            Self::TranslucentBackground { palette, color } => {
                write!(f, "color \"{color}\"")?;
                if let Some(palette) = palette {
                    write!(f, " in palette \"{palette}\"")?;
                }
                f.write_str(" is used as a background, but is translucent")
            }
        }
    }
}

impl Error for ColorSchemeError {}

impl Display for NameKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Color => "color",
            Self::Palette => "palette",
            Self::Surface => "surface",
        })
    }
}

/* ********************************************************************************************** *
 *                                       Private functions                                        *
 * ********************************************************************************************** */

/// Convert a name to the part of a CSS variable after `--`, so "Subtext 1" becomes `subtext-1`.
///
/// Returns `None` if the name is blank or has a character that CSS would need escaped.
fn css_name(name: &str) -> Option<String> {
    let name = name
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("-")
        .to_lowercase();

    (!name.is_empty() && name.chars().all(is_css_ident)).then_some(name)
}

/// Whether CSS allows a character in an identifier without escaping it.
///
/// See [CSS Syntax](https://drafts.csswg.org/css-syntax-3/#ident-code-point).
const fn is_css_ident(character: char) -> bool {
    matches!(
        character,
        'a'..='z'
            | 'A'..='Z'
            | '0'..='9'
            | '-'
            | '_'
            | '\u{b7}'
            | '\u{c0}'..='\u{d6}'
            | '\u{d8}'..='\u{f6}'
            | '\u{f8}'..='\u{37d}'
            | '\u{37f}'..='\u{1fff}'
            | '\u{200c}'
            | '\u{200d}'
            | '\u{203f}'
            | '\u{2040}'
            | '\u{2070}'..='\u{218f}'
            | '\u{2c00}'..='\u{2fef}'
            | '\u{3001}'..='\u{d7ff}'
            | '\u{f900}'..='\u{fdcf}'
            | '\u{fdf0}'..='\u{fffd}'
            | '\u{10000}'..
    )
}

/// Add an error, unless the same problem was already found elsewhere in the color scheme.
fn push_unique(errors: &mut Vec<ColorSchemeError>, error: ColorSchemeError) {
    if !errors.contains(&error) {
        errors.push(error);
    }
}

/// Check that surface and terminal backgrounds are opaque.
fn validate_backgrounds(variant: &Variant<'_>, errors: &mut Vec<ColorSchemeError>) {
    let surfaces = variant.ui.map_or_default(|ui| ui.surfaces());
    let backgrounds = surfaces
        .into_iter()
        .map(|surface| surface.background)
        .chain(variant.terminal.map(|terminal| terminal.background));

    // Indices that are out of range are reported separately.
    for color in backgrounds.filter_map(|index| variant.colors.get(index)) {
        if !color.is_opaque() {
            push_unique(
                errors,
                ColorSchemeError::TranslucentBackground {
                    palette: variant.name.map(String::from),
                    color: color.name().to_string(),
                },
            );
        }
    }
}

fn validate_color_names(colors: &[Color], errors: &mut Vec<ColorSchemeError>) {
    validate_names(NameKind::Color, colors.iter().map(Color::name), errors);
}

/// Check that a palette has the same color names in the same order as the first palette.
fn validate_matches(
    first: &NamedPalette,
    palette: &NamedPalette,
    errors: &mut Vec<ColorSchemeError>,
) {
    for index in 0..first.colors.len().max(palette.colors.len()) {
        let expected = first.colors.get(index).map(Color::name);
        let actual = palette.colors.get(index).map(Color::name);

        if expected != actual {
            errors.push(ColorSchemeError::PaletteMismatch {
                palette: palette.name.clone(),
                index,
                expected: expected.map(String::from),
                actual: actual.map(String::from),
            });
            // One missing color shifts all the colors after it.
            return;
        }
    }
}

/// Check that names can be CSS variables, and that no two are the same variable.
fn validate_names<'a>(
    kind: NameKind,
    names: impl Iterator<Item = &'a str>,
    errors: &mut Vec<ColorSchemeError>,
) {
    let mut seen = HashSet::new();

    for name in names {
        let error = match css_name(name).map(|css_name| seen.insert(css_name)) {
            None => ColorSchemeError::InvalidName {
                kind,
                name: name.to_string(),
            },
            Some(false) => ColorSchemeError::DuplicateName {
                kind,
                name: name.to_string(),
            },
            Some(true) => continue,
        };
        push_unique(errors, error);
    }
}

/// Check surface names, and that every color the themes refer to exists.
fn validate_themes(
    palette: Option<&str>,
    themes: &Themes,
    colors: &[Color],
    errors: &mut Vec<ColorSchemeError>,
) {
    validate_names(
        NameKind::Surface,
        themes
            .surfaces()
            .into_iter()
            .map(|surface| surface.name.as_str()),
        errors,
    );

    for index in themes.color_indices() {
        if index >= colors.len() {
            push_unique(
                errors,
                ColorSchemeError::ColorIndexOutOfRange {
                    palette: palette.map(String::from),
                    index,
                    colors: colors.len(),
                },
            );
        }
    }
}

fn write_color(f: &mut Formatter<'_>, name: Option<&str>) -> fmt::Result {
    match name {
        Some(name) => write!(f, "color \"{name}\""),
        None => f.write_str("no color"),
    }
}

/* ********************************************************************************************** *
 *                                             Tests                                              *
 * ********************************************************************************************** */

#[allow(non_snake_case)]
#[cfg(test)]
mod tests {
    use super::*;
    use crate::colorscheme::{
        ActionSurfaces, Overlay, Palette, StatusSurfaces, Surface, UiTheme,
        test_util::{pairing, palette, single, surface, terminal, ui},
    };

    fn validate(palettes: Palettes, shared_themes: Themes) -> Result<(), Vec<ColorSchemeError>> {
        ColorScheme {
            name: String::from("Test"),
            claim: None,
            palettes,
            shared_themes,
        }
        .validate()
        .map(|_| ())
    }

    #[test]
    fn GIVEN_matching_palettes_WHEN_validated_THEN_passes() {
        let palettes = Palettes::Multiple(vec![
            palette("Latte", &["Base", "Subtext 1"]),
            palette("Frappé", &["Base", "Subtext 1"]),
        ]);

        assert_eq!(
            validate(palettes, ui(surface("Side bar", 0, 1), None)),
            Ok(())
        );
    }

    #[test]
    fn GIVEN_nothing_defined_WHEN_validated_THEN_returns_every_error() {
        assert_eq!(
            validate(Palettes::Multiple(vec![]), Themes::default()),
            Err(vec![
                ColorSchemeError::NoThemes,
                ColorSchemeError::NoPalettes
            ])
        );
    }

    #[test]
    fn GIVEN_different_palettes_WHEN_validated_THEN_returns_first_mismatch() {
        let cases = [
            (vec!["Text", "Base"], 0, Some("Base"), Some("Text")),
            (vec!["Base"], 1, Some("Text"), None),
            (vec!["Base", "Text", "Red"], 2, None, Some("Red")),
        ];
        for (names, index, expected, actual) in cases {
            let palettes = Palettes::Multiple(vec![
                palette("Latte", &["Base", "Text"]),
                palette("Mocha", &names),
            ]);

            assert_eq!(
                validate(palettes, terminal(0, None)),
                Err(vec![ColorSchemeError::PaletteMismatch {
                    palette: String::from("Mocha"),
                    index,
                    expected: expected.map(String::from),
                    actual: actual.map(String::from),
                }]),
            );
        }
    }

    #[test]
    fn GIVEN_index_out_of_range_WHEN_validated_THEN_returns_error() {
        let nested = |foreground, color| Surface {
            overlays: vec![Overlay::Background {
                color: 2,
                foregrounds: Some(vec![pairing(foreground)]),
                overlays: vec![Overlay::Ui { color }],
            }],
            ..surface("Main", 0, 1)
        };
        let cases = [
            ui(surface("Main", 3, 1), None),
            ui(surface("Main", 0, 3), None),
            ui(nested(3, 1), None),
            ui(nested(1, 3), None),
            ui(surface("Main", 0, 1), Some(surface("Danger", 3, 1))),
            terminal(3, None),
            terminal(0, Some(3)),
        ];
        for themes in cases {
            let context = format!("{themes:?}");

            assert_eq!(
                validate(single(), themes),
                Err(vec![ColorSchemeError::ColorIndexOutOfRange {
                    palette: None,
                    index: 3,
                    colors: 3
                }]),
                "{context}"
            );
        }
    }

    #[test]
    fn GIVEN_action_and_status_surfaces_WHEN_validated_THEN_checks_every_surface() {
        // Each surface has its own out of range background.
        let themes = Themes {
            ui: Some(UiTheme {
                primary: surface("Main", 0, 1),
                secondary: vec![surface("Card", 3, 1)],
                actions: ActionSurfaces {
                    primary: Some(surface("Action", 4, 1)),
                    danger: Some(surface("Danger", 5, 1)),
                },
                statuses: StatusSurfaces {
                    error: Some(surface("Error", 6, 1)),
                    info: Some(surface("Info", 7, 1)),
                    success: Some(surface("Success", 8, 1)),
                    warning: Some(surface("Warning", 9, 1)),
                },
            }),
            ..Themes::default()
        };

        let expected = (3..=9)
            .map(|index| ColorSchemeError::ColorIndexOutOfRange {
                palette: None,
                index,
                colors: 3,
            })
            .collect();
        assert_eq!(validate(single(), themes), Err(expected));
    }

    #[test]
    fn GIVEN_index_out_of_range_in_override_WHEN_validated_THEN_error_names_palette() {
        let palettes = Palettes::Multiple(vec![
            palette("Dark", &["Base", "Text"]),
            NamedPalette {
                themes: ui(surface("Main", 0, 2), None),
                ..palette("Light", &["Base", "Text"])
            },
        ]);

        let errors = validate(palettes, terminal(0, None)).expect_err("Override is invalid");

        assert_eq!(
            errors.iter().map(ToString::to_string).collect::<Vec<_>>(),
            ["theme for palette \"Light\" refers to color index 2, but the palette has 2 colors"]
        );
    }

    #[test]
    fn GIVEN_translucent_background_WHEN_validated_THEN_error_names_palette_and_color() {
        // Only the light palette's base is translucent.
        let light = NamedPalette {
            colors: vec![
                Color::from_rgba("Base", &[255, 255, 255, 254]),
                Color::from_rgb("Text", &[0; 3]),
            ],
            ..palette("Light", &[])
        };
        let palettes = Palettes::Multiple(vec![palette("Dark", &["Base", "Text"]), light]);
        let themes = Themes {
            ui: ui(surface("Main", 0, 1), None).ui,
            ..terminal(0, None)
        };

        let errors = validate(palettes, themes).expect_err("Background is translucent");

        assert_eq!(
            errors.iter().map(ToString::to_string).collect::<Vec<_>>(),
            ["color \"Base\" in palette \"Light\" is used as a background, but is translucent"]
        );
    }

    #[test]
    fn GIVEN_translucent_terminal_background_WHEN_validated_THEN_returns_error() {
        let palettes = Palettes::Single(Palette {
            colors: vec![
                Color::from_rgba("Base", &[0, 0, 0, 128]),
                Color::from_rgb("Text", &[255; 3]),
            ],
        });

        assert_eq!(
            validate(palettes, terminal(0, None)),
            Err(vec![ColorSchemeError::TranslucentBackground {
                palette: None,
                color: String::from("Base"),
            }])
        );
    }

    #[test]
    fn GIVEN_background_alpha_WHEN_validated_THEN_passes_only_if_fully_opaque() {
        // 99.9% rounds to an RGB alpha of 255.
        for (alpha, opaque) in [(100., true), (99.9, false)] {
            let mut set_hsl = Color::from_rgb("Base", &[0; 3]);
            set_hsl
                .set_hsl([0., 0., 0., alpha].into())
                .expect("HSL is valid");
            let mut set_oklch = Color::from_rgb("Base", &[0; 3]);
            set_oklch
                .set_oklch([0., 0., 0., alpha].into())
                .expect("OKLCH is valid");
            let backgrounds = [
                Color::from_hsla("Base", &[0., 0., 0., alpha]).expect("HSL is valid"),
                Color::from_oklcha("Base", &[0., 0., 0., alpha]).expect("OKLCH is valid"),
                set_hsl,
                set_oklch,
            ];

            for background in backgrounds {
                let context = format!("{background:?}");
                let palettes = Palettes::Single(Palette {
                    colors: vec![background, Color::from_rgb("Text", &[255; 3])],
                });
                let expected = if opaque {
                    Ok(())
                } else {
                    Err(vec![ColorSchemeError::TranslucentBackground {
                        palette: None,
                        color: String::from("Base"),
                    }])
                };

                assert_eq!(validate(palettes, terminal(0, None)), expected, "{context}");
            }
        }
    }

    #[test]
    fn GIVEN_translucent_overlays_and_foregrounds_WHEN_validated_THEN_passes() {
        let palettes = Palettes::Single(Palette {
            colors: vec![
                Color::from_rgb("Base", &[0; 3]),
                Color::from_rgba("Text", &[255, 255, 255, 200]),
                Color::from_rgba("Hover", &[255, 255, 255, 20]),
            ],
        });
        let main = Surface {
            overlays: vec![Overlay::Background {
                color: 2,
                foregrounds: None,
                overlays: vec![Overlay::Ui { color: 2 }],
            }],
            ..surface("Main", 0, 1)
        };

        assert_eq!(validate(palettes, ui(main, None)), Ok(()));
    }

    #[test]
    fn GIVEN_invalid_names_WHEN_validated_THEN_returns_error_for_each_kind() {
        let palettes = Palettes::Multiple(vec![
            palette("Dark!", &["Base/1", "Text"]),
            palette("Light", &["Base/1", "Text"]),
        ]);

        let invalid = |kind, name: &str| ColorSchemeError::InvalidName {
            kind,
            name: name.to_string(),
        };
        assert_eq!(
            validate(palettes, ui(surface(" ", 0, 1), None)),
            Err(vec![
                invalid(NameKind::Palette, "Dark!"),
                invalid(NameKind::Color, "Base/1"),
                invalid(NameKind::Surface, " "),
            ])
        );
    }

    #[test]
    fn GIVEN_names_with_same_css_variable_WHEN_validated_THEN_returns_error_for_each_kind() {
        let palettes = Palettes::Multiple(vec![
            palette("Dark", &["Sub Text", "sub-text"]),
            palette("dark", &["Sub Text", "sub-text"]),
        ]);
        let themes = ui(surface("Main", 0, 1), Some(surface("MAIN", 0, 1)));

        let duplicate = |kind, name: &str| ColorSchemeError::DuplicateName {
            kind,
            name: name.to_string(),
        };
        assert_eq!(
            validate(palettes, themes),
            Err(vec![
                duplicate(NameKind::Palette, "dark"),
                duplicate(NameKind::Color, "sub-text"),
                duplicate(NameKind::Surface, "MAIN"),
            ])
        );
    }

    #[test]
    fn GIVEN_names_WHEN_converted_to_css_THEN_returns_variable_name_or_none() {
        let cases = [
            ("Base", Some("base")),
            ("Subtext 1", Some("subtext-1")),
            (
                "  THE BLOOD OF  THE OLD GODS ",
                Some("the-blood-of-the-old-gods"),
            ),
            ("100", Some("100")),
            ("error_text", Some("error_text")),
            ("Rosé", Some("rosé")),
            ("青", Some("青")),
            ("", None),
            ("red;", None),
            ("a.b", None),
            ("“red”", None),
        ];
        for (name, expected) in cases {
            assert_eq!(css_name(name).as_deref(), expected, "{name:?}");
        }
    }
}
