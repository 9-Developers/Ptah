//! WCAG contrast utilities.

use std::fmt::Display;

use crate::colorscheme::{Color, Rgb};

/* ********************************************************************************************** *
 *                                             Types                                              *
 * ********************************************************************************************** */

/// WCAG contrast calculation.
#[derive(Debug, PartialEq)]
pub struct Wcag {
    /// What level the contrast passes at.
    pub class: WcagContrastClass,
    /// Contrast ratio to one (I.e., `contrast: 3.9` means 3.9:1).
    pub contrast: f64,
}

/// WCAG contrast classes.
#[derive(Debug, Eq, PartialEq)]
pub enum WcagContrastClass {
    /// Less than 3:1 contrast ratio.
    BelowThree,
    /// At least 3:1 ratio.
    Three,
    /// At least 4.5:1 ratio.
    HalfFour,
    /// At least 7:1 ratio.
    Seven,
}

/* ********************************************************************************************** *
 *                                        Implementations                                         *
 * ********************************************************************************************** */

impl Wcag {
    /// Calculate WCAG contrast ratio from theme color.
    #[must_use]
    pub fn from_color(color1: &Color, color2: &Color) -> Self {
        Self::from_rgb(&color1.rgb, &color2.rgb)
    }

    /// Calculate WCAG contrast ratio from RGB.
    #[must_use]
    pub fn from_rgb(color1: &Rgb, color2: &Rgb) -> Self {
        // Normalize RGB
        let r1_srgb: f64 = f64::from(color1.r) / 255.;
        let g1_srgb: f64 = f64::from(color1.g) / 255.;
        let b1_srgb: f64 = f64::from(color1.b) / 255.;
        let r2_srgb: f64 = f64::from(color2.r) / 255.;
        let g2_srgb: f64 = f64::from(color2.g) / 255.;
        let b2_srgb: f64 = f64::from(color2.b) / 255.;

        // Transform RGB
        let r1 = transform(r1_srgb);
        let g1 = transform(g1_srgb);
        let b1 = transform(b1_srgb);
        let r2 = transform(r2_srgb);
        let g2 = transform(g2_srgb);
        let b2 = transform(b2_srgb);

        // Calculate luminance
        let luminance1: f64 = b1.mul_add(0.0722, g1.mul_add(0.7152, r1 * 0.2126));
        let luminance2: f64 = b2.mul_add(0.0722, g2.mul_add(0.7152, r2 * 0.2126));

        let contrast = if luminance1 > luminance2 {
            (luminance1 + 0.05) / (luminance2 + 0.05)
        } else {
            (luminance2 + 0.05) / (luminance1 + 0.05)
        };

        Self {
            class: WcagContrastClass::from_contrast(contrast),
            contrast,
        }
    }
}

impl Display for Wcag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self { class, contrast } = self;

        match class {
            WcagContrastClass::BelowThree => f.write_str(&format!("0 <= {contrast:.1} < 3")),
            WcagContrastClass::Three => f.write_str(&format!("3 <= {contrast:.1} < 4.5")),
            WcagContrastClass::HalfFour => f.write_str(&format!("4.5 <= {contrast:.1} < 7")),
            WcagContrastClass::Seven => f.write_str(&format!("7 <= {contrast:.1} <= 21")),
        }
    }
}

impl WcagContrastClass {
    const fn from_contrast(contrast: f64) -> Self {
        match contrast.abs() {
            3.0..4.5 => Self::Three,
            4.5..7.0 => Self::HalfFour,
            7.0.. => Self::Seven,
            _ => Self::BelowThree,
        }
    }
}

impl Display for WcagContrastClass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BelowThree => f.write_str("BelowThree"),
            Self::Three => f.write_str("Three"),
            Self::HalfFour => f.write_str("HalfFour"),
            Self::Seven => f.write_str("Seven"),
        }
    }
}

/* ********************************************************************************************** *
 *                                       Private functions                                        *
 * ********************************************************************************************** */

#[inline]
fn transform(color: f64) -> f64 {
    if color <= 0.04045 {
        color / 12.92
    } else {
        ((color + 0.055) / 1.055).powf(2.4)
    }
}

/* ********************************************************************************************** *
 *                                             Tests                                              *
 * ********************************************************************************************** */

#[allow(non_snake_case)]
#[cfg(test)]
mod tests {
    use super::*;
    use WcagContrastClass::{BelowThree, HalfFour, Seven, Three};

    #[test]
    fn GIVEN_reference_pairs_WHEN_measured_in_either_order_THEN_ratio_and_class_match() {
        let cases = [
            ([0; 3], [255; 3], 21., Seven),
            ([128; 3], [128; 3], 1., BelowThree),
            // These adjacent grays straddle the sRGB linearization cutoff.
            ([10; 3], [11; 3], 1.005_869, BelowThree),
            // Both ratios display as 4.5:1, but only the second meets the threshold.
            ([0x77; 3], [255; 3], 4.478_089, Three),
            ([0x76; 3], [255; 3], 4.542_225, HalfFour),
            // Catppuccin Mocha and Latte text on their respective bases.
            ([0xcd, 0xd6, 0xf4], [0x1e, 0x1e, 0x2e], 11.341_133, Seven),
            ([0x4c, 0x4f, 0x69], [0xef, 0xf1, 0xf5], 7.062_000, Seven),
        ];
        for (text, background, expected, class) in cases {
            for (first, second) in [(text, background), (background, text)] {
                let actual = Wcag::from_rgb(&Rgb::from(first), &Rgb::from(second));

                assert!(
                    (actual.contrast - expected).abs() < 1e-6,
                    "{first:?} on {second:?}: expected {expected}, got {actual}"
                );
                assert_eq!(actual.class, class);
            }
        }
    }

    #[test]
    fn GIVEN_contrast_ratios_WHEN_classified_THEN_thresholds_are_inclusive() {
        let boundaries = [
            (3., BelowThree, Three),
            (4.5, Three, HalfFour),
            (7., HalfFour, Seven),
        ];
        for (threshold, below, at) in boundaries {
            assert_eq!(WcagContrastClass::from_contrast(threshold - 0.001), below);
            assert_eq!(WcagContrastClass::from_contrast(threshold), at);
        }
    }
}
