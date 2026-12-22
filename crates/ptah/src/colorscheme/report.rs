//! Contrast measurements for every pairing in a color scheme.

use std::{
    error::Error,
    fmt::{self, Display, Formatter},
};

use crate::{
    colorscheme::{
        AccessibilityClaim, Color, ColorScheme, Overlay, Pairing, Rgb, Surface, TerminalTheme,
        TextSize, Usage, Variant,
    },
    contrast::{ApcaBand, Contrast},
};

/* ********************************************************************************************** *
 *                                           Constants                                            *
 * ********************************************************************************************** */

/// Usage of terminal text, which has no declared [`Usage`].
const TERMINAL_TEXT: Usage = Usage::Text {
    size: TextSize::Normal,
    role: None,
};

/* ********************************************************************************************** *
 *                                             Types                                              *
 * ********************************************************************************************** */

/// A color scheme does not meet the accessibility level it claims.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClaimError {
    /// Number of measurements that fall short of the claim.
    pub shortfalls: usize,
    /// Number of measurements in the report.
    pub measurements: usize,
}

/// Where in a variant a measurement was taken.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Location<'a> {
    /// The UI surface with this name.
    Surface(&'a str),
    /// The terminal.
    Terminal(TerminalPart),
}

/// Contrast of one foreground on one background.
#[derive(Debug, PartialEq)]
pub struct Measurement<'a> {
    /// Where the colors are used.
    pub location: Location<'a>,
    /// Foreground, or the color of an [`Overlay::Ui`]. May be translucent.
    pub foreground: &'a Color,
    /// Background of the surface or terminal.
    pub background: &'a Color,
    /// Colors between the foreground and `background`, bottom first.
    pub overlays: Vec<&'a Color>,
    /// `background` with every overlay blended over it. The contrast is measured against this.
    pub backdrop: Rgb,
    /// What the foreground is used for.
    pub usage: Usage,
    /// Measured contrast.
    pub contrast: Contrast,
    /// How much the WCAG contrast ratio must increase to meet the claim.
    ///
    /// `None` if it meets the claim, is exempt, or no WCAG level is claimed.
    pub wcag_shortfall: Option<f64>,
    /// How much the magnitude of the APCA Lc must increase to meet the claim.
    ///
    /// `None` if it meets the claim, is exempt, or no APCA bands are claimed.
    pub apca_shortfall: Option<f64>,
}

/// Contrast of every pairing in a color scheme, from [`ColorScheme::validate`].
///
/// A report does not mean that the color scheme meets its accessibility claim: check
/// [`Report::meets_claim`] or call [`Report::require_claim`].
#[derive(Debug, PartialEq)]
#[must_use = "the color scheme may not meet its accessibility claim"]
pub struct Report<'a> {
    /// Every variant, in definition order.
    pub variants: Vec<VariantReport<'a>>,
}

/// Parts of a terminal that have their own colors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TerminalPart {
    /// Text under the cursor.
    Cursor,
    /// The color at this index in the 16 color palette.
    Palette(usize),
    /// Selected text.
    Selection,
    /// Default text.
    Text,
}

/// Contrast of every pairing in a [`Variant`].
#[derive(Debug, PartialEq)]
pub struct VariantReport<'a> {
    /// Palette name, or `None` if the color scheme has a single palette.
    pub name: Option<&'a str>,
    /// Every measurement: UI surfaces first, then the terminal.
    pub measurements: Vec<Measurement<'a>>,
}

/// A background and the overlays on it, which foregrounds are measured against.
struct Backdrop<'a> {
    location: Location<'a>,
    background: &'a Color,
    overlays: Vec<&'a Color>,
    blended: Rgb,
}

/// Measures the pairings in one variant.
struct Measurer<'a> {
    claim: Option<&'a AccessibilityClaim>,
    colors: &'a [Color],
    measurements: Vec<Measurement<'a>>,
}

/* ********************************************************************************************** *
 *                                        Implementations                                         *
 * ********************************************************************************************** */

impl Display for ClaimError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let Self {
            shortfalls,
            measurements,
        } = self;

        write!(
            f,
            "{shortfalls} of {measurements} measured pairings fall short of the claimed \
             accessibility level"
        )
    }
}

impl Error for ClaimError {}

impl Measurement<'_> {
    /// Whether the contrast is too low for the color scheme's accessibility claim.
    #[must_use]
    pub const fn falls_short(&self) -> bool {
        self.wcag_shortfall.is_some() || self.apca_shortfall.is_some()
    }
}

impl<'a> Report<'a> {
    /// Measure every pairing. The color scheme's structure must be valid.
    pub(super) fn new(scheme: &'a ColorScheme) -> Self {
        Self {
            variants: scheme
                .variants()
                .into_iter()
                .map(|variant| VariantReport::new(scheme.claim.as_ref(), variant))
                .collect(),
        }
    }

    /// Every measurement in every variant.
    pub fn measurements(&self) -> impl Iterator<Item = &Measurement<'a>> {
        self.variants
            .iter()
            .flat_map(|variant| &variant.measurements)
    }

    /// Every measurement that falls short of the accessibility claim.
    pub fn shortfalls(&self) -> impl Iterator<Item = &Measurement<'a>> {
        self.measurements()
            .filter(|measurement| measurement.falls_short())
    }

    /// Whether every measurement meets the accessibility claim.
    ///
    /// Always true if the color scheme makes no claim.
    #[must_use]
    pub fn meets_claim(&self) -> bool {
        self.shortfalls().next().is_none()
    }

    /// Turn an unmet accessibility claim into an error.
    ///
    /// # Errors
    ///
    /// Returns an error if any measurement falls short of the claim. Never fails if the color
    /// scheme makes no claim.
    ///
    /// # Examples
    ///
    /// ```
    /// use ptah::{Error, colorscheme::ColorScheme};
    ///
    /// fn check(scheme: &ColorScheme) -> Result<(), Error> {
    ///     scheme.validate()?.require_claim()?;
    ///     Ok(())
    /// }
    /// ```
    pub fn require_claim(&self) -> Result<(), ClaimError> {
        match self.shortfalls().count() {
            0 => Ok(()),
            shortfalls => Err(ClaimError {
                shortfalls,
                measurements: self.measurements().count(),
            }),
        }
    }
}

impl<'a> VariantReport<'a> {
    fn new(claim: Option<&'a AccessibilityClaim>, variant: Variant<'a>) -> Self {
        let mut measurer = Measurer {
            claim,
            colors: variant.colors,
            measurements: Vec::new(),
        };

        if let Some(ui) = variant.ui {
            for surface in ui.surfaces() {
                measurer.surface(surface);
            }
        }
        if let Some(terminal) = variant.terminal {
            measurer.terminal(terminal);
        }

        Self {
            name: variant.name,
            measurements: measurer.measurements,
        }
    }
}

impl<'a> Backdrop<'a> {
    fn new(location: Location<'a>, background: &'a Color) -> Self {
        Self {
            location,
            background,
            overlays: Vec::new(),
            blended: background.rgb().clone(),
        }
    }

    /// This backdrop with one more color drawn over it.
    fn with_overlay(&self, location: Location<'a>, overlay: &'a Color) -> Self {
        let mut overlays = self.overlays.clone();
        overlays.push(overlay);

        Self {
            location,
            background: self.background,
            overlays,
            blended: overlay.rgb().blend_over(&self.blended),
        }
    }
}

impl<'a> Measurer<'a> {
    fn measure(&mut self, backdrop: &Backdrop<'a>, foreground: usize, usage: Usage) {
        let foreground = &self.colors[foreground];
        let contrast = Contrast::from_rgb(foreground.rgb(), &backdrop.blended);

        let wcag_required = self
            .claim
            .and_then(AccessibilityClaim::wcag)
            .and_then(|level| level.min_contrast(usage));
        let apca_required = self
            .claim
            .and_then(AccessibilityClaim::apca)
            .and_then(|claim| claim.band(usage))
            .map(ApcaBand::min_contrast);

        self.measurements.push(Measurement {
            location: backdrop.location,
            foreground,
            background: backdrop.background,
            overlays: backdrop.overlays.clone(),
            backdrop: backdrop.blended.clone(),
            usage,
            wcag_shortfall: shortfall(wcag_required, contrast.wcag.contrast),
            apca_shortfall: shortfall(apca_required, contrast.apca.contrast.abs()),
            contrast,
        });
    }

    fn surface(&mut self, surface: &'a Surface) {
        let backdrop = Backdrop::new(
            Location::Surface(&surface.name),
            &self.colors[surface.background],
        );
        self.layer(&backdrop, &surface.foregrounds, &surface.overlays);
    }

    /// Measure everything drawn on a backdrop.
    fn layer(&mut self, backdrop: &Backdrop<'a>, foregrounds: &[Pairing], overlays: &[Overlay]) {
        for pairing in foregrounds {
            self.measure(backdrop, pairing.foreground, pairing.usage);
        }
        for overlay in overlays {
            match overlay {
                Overlay::Background {
                    color,
                    foregrounds: own,
                    overlays,
                } => {
                    let backdrop = backdrop.with_overlay(backdrop.location, &self.colors[*color]);
                    self.layer(&backdrop, own.as_deref().unwrap_or(foregrounds), overlays);
                }
                Overlay::Ui { color } => self.measure(backdrop, *color, Usage::Ui),
            }
        }
    }

    fn terminal(&mut self, terminal: &TerminalTheme) {
        let backdrop = Backdrop::new(
            Location::Terminal(TerminalPart::Text),
            &self.colors[terminal.background],
        );
        self.measure(&backdrop, terminal.foreground, TERMINAL_TEXT);

        if let Some(background) = terminal.selection_background {
            let backdrop = backdrop.with_overlay(
                Location::Terminal(TerminalPart::Selection),
                &self.colors[background],
            );
            let foreground = terminal.selection_foreground.unwrap_or(terminal.foreground);
            self.measure(&backdrop, foreground, TERMINAL_TEXT);
        }

        // Terminals choose a missing cursor color themselves, so there is nothing to measure.
        if let (Some(background), Some(foreground)) =
            (terminal.cursor_background, terminal.cursor_foreground)
        {
            let backdrop = backdrop.with_overlay(
                Location::Terminal(TerminalPart::Cursor),
                &self.colors[background],
            );
            self.measure(&backdrop, foreground, TERMINAL_TEXT);
        }

        for (index, color) in terminal.palette.into_iter().enumerate() {
            let backdrop = Backdrop::new(
                Location::Terminal(TerminalPart::Palette(index)),
                backdrop.background,
            );
            self.measure(&backdrop, color, Usage::Exempt);
        }
    }
}

/* ********************************************************************************************** *
 *                                       Private functions                                        *
 * ********************************************************************************************** */

/// How far a contrast is below the required one, or `None` if it is high enough.
fn shortfall(required: Option<f64>, actual: f64) -> Option<f64> {
    required
        .map(|required| required - actual)
        .filter(|shortfall| *shortfall > 0.)
}

/* ********************************************************************************************** *
 *                                             Tests                                              *
 * ********************************************************************************************** */

#[allow(non_snake_case)]
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        colorscheme::{
            ApcaClaim, NamedPalette, Palette, Palettes, Themes,
            test_util::{pairing, surface, terminal, ui},
        },
        contrast::{Apca, Wcag, WcagLevel},
    };

    const BLACK: [u8; 4] = [0, 0, 0, 255];
    const WHITE: [u8; 4] = [255; 4];
    /// 4.48:1 on white, just under AA for normal text.
    const GRAY: [u8; 4] = [0x77, 0x77, 0x77, 255];

    fn colors(colors: &[[u8; 4]]) -> Vec<Color> {
        colors
            .iter()
            .enumerate()
            .map(|(index, rgba)| Color::from_rgba(&format!("Color {index}"), rgba))
            .collect()
    }

    fn scheme(
        claim: Option<AccessibilityClaim>,
        rgba: &[[u8; 4]],
        shared_themes: Themes,
    ) -> ColorScheme {
        ColorScheme {
            name: String::from("Test"),
            claim,
            palettes: Palettes::Single(Palette {
                colors: colors(rgba),
            }),
            shared_themes,
        }
    }

    fn report(scheme: &ColorScheme) -> Report<'_> {
        scheme.validate().expect("Color scheme is valid")
    }

    const fn apca_claim() -> ApcaClaim {
        ApcaClaim {
            text: ApcaBand::Lc75,
            large_text: ApcaBand::Lc60,
            ui: ApcaBand::Lc45,
        }
    }

    fn assert_close(actual: Option<f64>, expected: f64) {
        let actual = actual.expect("Falls short");
        assert!(
            (actual - expected).abs() < 1e-6,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn GIVEN_no_claim_WHEN_validated_THEN_reports_low_contrast_without_failing() {
        let scheme = scheme(None, &[BLACK, BLACK], ui(surface("Main", 0, 1), None));

        let report = report(&scheme);

        let measurement = &report.variants[0].measurements[0];
        assert_eq!(measurement.location, Location::Surface("Main"));
        assert!((measurement.contrast.wcag.contrast - 1.).abs() < 1e-6);
        assert!(!measurement.falls_short());
        assert!(report.meets_claim());
        assert_eq!(report.require_claim(), Ok(()));
    }

    #[test]
    fn GIVEN_claims_WHEN_contrast_is_too_low_THEN_reports_shortfall_for_claimed_metrics() {
        let wcag = 4.5 - 4.478_089;
        let gray_on_white = Apca::from_rgb(&Rgb::from([0x77; 3]), &Rgb::from([255; 3]));
        // Lc 90 is out of reach for this gray.
        let lc90 = || ApcaClaim {
            text: ApcaBand::Lc90,
            ..apca_claim()
        };
        let apca = 90. - gray_on_white.contrast;
        let cases = [
            (AccessibilityClaim::Wcag(WcagLevel::AA), Some(wcag), None),
            (AccessibilityClaim::Apca(lc90()), None, Some(apca)),
            (
                AccessibilityClaim::Both(WcagLevel::AA, lc90()),
                Some(wcag),
                Some(apca),
            ),
        ];
        for (claim, wcag, apca) in cases {
            let scheme = scheme(
                Some(claim),
                &[WHITE, GRAY, BLACK],
                ui(surface("Main", 0, 1), Some(surface("Danger", 0, 2))),
            );

            let report = report(&scheme);

            let shortfalls = report.shortfalls().collect::<Vec<_>>();
            assert_eq!(shortfalls.len(), 1);
            assert_eq!(shortfalls[0].wcag_shortfall.is_some(), wcag.is_some());
            assert_eq!(shortfalls[0].apca_shortfall.is_some(), apca.is_some());
            if let Some(wcag) = wcag {
                assert_close(shortfalls[0].wcag_shortfall, wcag);
            }
            if let Some(apca) = apca {
                assert_close(shortfalls[0].apca_shortfall, apca);
            }
            assert!(!report.meets_claim());
            assert_eq!(
                report.require_claim(),
                Err(ClaimError {
                    shortfalls: 1,
                    measurements: 2
                })
            );
        }
    }

    #[test]
    fn GIVEN_light_text_on_dark_WHEN_apca_claimed_THEN_compares_magnitude() {
        let claim = AccessibilityClaim::Apca(apca_claim());
        let scheme = scheme(
            Some(claim),
            &[BLACK, WHITE],
            ui(surface("Main", 0, 1), None),
        );

        let report = report(&scheme);

        assert!(report.variants[0].measurements[0].contrast.apca.contrast < 0.);
        assert!(report.meets_claim());
    }

    #[test]
    fn GIVEN_usages_WHEN_measured_THEN_each_has_its_own_requirement() {
        let text = |size| Usage::Text { size, role: None };
        let cases = [
            (WcagLevel::AA, Usage::Exempt, false),
            (WcagLevel::AA, Usage::Ui, false),
            (WcagLevel::AA, text(TextSize::Large), false),
            (WcagLevel::AA, text(TextSize::Normal), true),
            (WcagLevel::AAA, Usage::Exempt, false),
            (WcagLevel::AAA, Usage::Ui, false),
            (WcagLevel::AAA, text(TextSize::Large), true),
            (WcagLevel::AAA, text(TextSize::Normal), true),
        ];
        for (level, usage, falls_short) in cases {
            let main = Surface {
                foregrounds: vec![Pairing {
                    foreground: 1,
                    usage,
                }],
                ..surface("Main", 0, 1)
            };
            let scheme = scheme(
                Some(AccessibilityClaim::Wcag(level)),
                &[WHITE, GRAY],
                ui(main, None),
            );

            assert_eq!(
                report(&scheme).meets_claim(),
                !falls_short,
                "{level:?} {usage:?}"
            );
        }
    }

    #[test]
    fn GIVEN_translucent_text_WHEN_it_meets_claim_only_before_blending_THEN_falls_short() {
        let scheme = scheme(
            Some(AccessibilityClaim::Wcag(WcagLevel::AA)),
            &[WHITE, [0, 0, 0, 64]],
            ui(surface("Main", 0, 1), None),
        );

        assert!(!report(&scheme).meets_claim());
    }

    #[test]
    fn GIVEN_nested_overlays_WHEN_measured_THEN_blends_in_order_and_inherits_foregrounds() {
        let hover = [255, 0, 0, 128];
        let active = [0, 0, 255, 128];
        let main = Surface {
            overlays: vec![
                Overlay::Background {
                    color: 2,
                    foregrounds: None,
                    overlays: vec![
                        Overlay::Background {
                            color: 3,
                            foregrounds: None,
                            overlays: vec![],
                        },
                        Overlay::Ui { color: 3 },
                    ],
                },
                Overlay::Background {
                    color: 3,
                    foregrounds: Some(vec![pairing(0)]),
                    overlays: vec![],
                },
            ],
            ..surface("Main", 0, 1)
        };
        let scheme = scheme(None, &[WHITE, BLACK, hover, active], ui(main, None));

        let report = report(&scheme);

        let base = Rgb::from([255; 3]);
        let hovered = Rgb::from(&hover).blend_over(&base);
        let both = Rgb::from(&active).blend_over(&hovered);
        let activated = Rgb::from(&active).blend_over(&base);
        let text = pairing(1).usage;
        let expected = [
            ("Color 1", vec![], &base, text),
            ("Color 1", vec!["Color 2"], &hovered, text),
            ("Color 1", vec!["Color 2", "Color 3"], &both, text),
            ("Color 3", vec!["Color 2"], &hovered, Usage::Ui),
            ("Color 0", vec!["Color 3"], &activated, text),
        ];
        let measurements = &report.variants[0].measurements;
        assert_eq!(measurements.len(), expected.len());
        for (actual, (foreground, overlays, backdrop, usage)) in measurements.iter().zip(expected) {
            assert_eq!(actual.foreground.name(), foreground);
            assert_eq!(actual.background.name(), "Color 0");
            assert_eq!(
                actual
                    .overlays
                    .iter()
                    .map(|color| color.name())
                    .collect::<Vec<_>>(),
                overlays
            );
            assert_eq!(&actual.backdrop, backdrop);
            assert_eq!(actual.usage, usage);
            assert_eq!(
                actual.contrast.wcag,
                Wcag::from_rgb(actual.foreground.rgb(), backdrop)
            );
        }
    }

    #[test]
    fn GIVEN_terminal_WHEN_measured_THEN_palette_is_exempt_and_text_is_not() {
        // Every palette color is the background color.
        let scheme = scheme(
            Some(AccessibilityClaim::Wcag(WcagLevel::AA)),
            &[WHITE, GRAY],
            terminal(0, None),
        );

        let report = report(&scheme);

        assert_eq!(report.measurements().count(), 17);
        assert_eq!(
            report
                .shortfalls()
                .map(|measurement| measurement.location)
                .collect::<Vec<_>>(),
            [Location::Terminal(TerminalPart::Text)]
        );
    }

    #[test]
    fn GIVEN_optional_terminal_colors_WHEN_measured_THEN_uses_fallback_or_skips() {
        let cursor = TerminalPart::Cursor;
        let selection = TerminalPart::Selection;
        // (selection background, selection text, cursor background, cursor text)
        let cases = [
            ([None, None, None, None], vec![]),
            ([None, Some(2), None, None], vec![]),
            ([Some(2), None, None, None], vec![(selection, "Color 1")]),
            ([Some(2), Some(0), None, None], vec![(selection, "Color 0")]),
            ([None, None, Some(2), None], vec![]),
            ([None, None, None, Some(2)], vec![]),
            ([None, None, Some(2), Some(0)], vec![(cursor, "Color 0")]),
        ];
        for (optional, expected) in cases {
            let mut themes = terminal(0, None);
            let theme = themes.terminal.as_mut().expect("Terminal theme is set");
            [
                theme.selection_background,
                theme.selection_foreground,
                theme.cursor_background,
                theme.cursor_foreground,
            ] = optional;
            let scheme = scheme(None, &[WHITE, BLACK, [0, 0, 255, 64]], themes);

            let report = report(&scheme);

            let blended = Rgb::from(&[0, 0, 255, 64]).blend_over(&Rgb::from([255; 3]));
            let actual = report
                .measurements()
                .filter_map(|measurement| match measurement.location {
                    Location::Terminal(part @ (TerminalPart::Cursor | TerminalPart::Selection)) => {
                        assert_eq!(measurement.backdrop, blended);
                        Some((part, measurement.foreground.name()))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>();
            assert_eq!(actual, expected, "{optional:?}");
        }
    }

    #[test]
    fn GIVEN_multiple_palettes_WHEN_measured_THEN_only_low_contrast_variant_falls_short() {
        let named = |name: &str, rgba: &[[u8; 4]]| NamedPalette {
            name: name.to_string(),
            colors: colors(rgba),
            themes: Themes::default(),
        };
        let scheme = ColorScheme {
            palettes: Palettes::Multiple(vec![
                named("Dark", &[BLACK, WHITE]),
                named("Light", &[WHITE, GRAY]),
            ]),
            ..scheme(
                Some(AccessibilityClaim::Wcag(WcagLevel::AA)),
                &[],
                ui(surface("Main", 0, 1), None),
            )
        };

        let report = report(&scheme);

        let actual = report
            .variants
            .iter()
            .map(|variant| (variant.name, variant.measurements[0].falls_short()))
            .collect::<Vec<_>>();
        assert_eq!(actual, [(Some("Dark"), false), (Some("Light"), true)]);
    }
}
