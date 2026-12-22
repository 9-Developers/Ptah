//! APCA contrast utilities.

use std::fmt::Display;

use crate::colorscheme::{Color, Rgb};

/* ********************************************************************************************** *
 *                                             Types                                              *
 * ********************************************************************************************** */

/// APCA contrast calculation.
#[derive(Debug, PartialEq)]
pub struct Apca {
    /// Highest threshold reached by the magnitude of the contrast.
    pub class: ApcaContrastClass,
    /// Unrounded lightness contrast (Lc): positive for dark text on light,
    /// negative for light text on dark.
    pub contrast: f64,
}

/// APCA Lc bands that a color scheme can claim.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ApcaBand {
    /// Lc 15 or higher.
    Lc15,
    /// Lc 30 or higher.
    Lc30,
    /// Lc 45 or higher.
    Lc45,
    /// Lc 60 or higher.
    Lc60,
    /// Lc 75 or higher.
    Lc75,
    /// Lc 90 or higher.
    Lc90,
}

/// APCA contrast thresholds.
///
/// [APCA use-case bands](https://git.apcacontrast.com/documentation/APCA_in_a_Nutshell.html).
#[derive(Debug, Eq, PartialEq)]
pub enum ApcaContrastClass {
    /// Below Lc 15: indiscernible to many users.
    BelowLc15,
    /// Lc 15: discernible non-semantic elements, such as thick dividers.
    Lc15,
    /// Lc 30: spot-readable text and large, solid icons.
    Lc30,
    /// Lc 45: large, heavy text such as headings.
    Lc45,
    /// Lc 60: content text outside blocks of body text.
    Lc60,
    /// Lc 75: minimum for body text.
    Lc75,
    /// Lc 90: preferred for body text.
    Lc90,
}

/* ********************************************************************************************** *
 *                                        Implementations                                         *
 * ********************************************************************************************** */

impl Apca {
    #[must_use]
    pub fn from_color(foreground: &Color, background: &Color) -> Self {
        Self::from_rgb(foreground.rgb(), background.rgb())
    }

    /// Calculate the signed APCA lightness contrast of `foreground` on `background`.
    ///
    /// Translucent text is composited in 8-bit sRGB before measuring contrast. The background
    /// is treated as opaque; if it is translucent, composite it onto its backdrop first.
    ///
    /// # Examples
    ///
    /// ```
    /// use ptah::colorscheme::Rgb;
    /// use ptah::contrast::{Apca, ApcaContrastClass};
    ///
    /// let white_on_black = Apca::from_rgb(&Rgb::from([255; 3]), &Rgb::from([0; 3]));
    /// assert!(white_on_black.contrast < -100.);
    /// assert_eq!(white_on_black.class, ApcaContrastClass::Lc90);
    /// ```
    #[must_use]
    pub fn from_rgb(foreground: &Rgb, background: &Rgb) -> Self {
        let text = foreground.blend_over(background);
        let text_y =
            soft_clamped_luminance(f64::from(text.r), f64::from(text.g), f64::from(text.b));
        let background_y = soft_clamped_luminance(
            f64::from(background.r),
            f64::from(background.g),
            f64::from(background.b),
        );
        let contrast = signed_contrast(text_y, background_y);

        Self {
            class: ApcaContrastClass::from_contrast(contrast),
            contrast,
        }
    }
}

impl Display for Apca {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self { class, contrast } = self;

        match class {
            ApcaContrastClass::BelowLc15 => f.write_str(&format!("0 <= |{contrast:.1}| < 15")),
            ApcaContrastClass::Lc15 => f.write_str(&format!("15 <= |{contrast:.1}| < 30")),
            ApcaContrastClass::Lc30 => f.write_str(&format!("30 <= |{contrast:.1}| < 45")),
            ApcaContrastClass::Lc45 => f.write_str(&format!("45 <= |{contrast:.1}| < 60")),
            ApcaContrastClass::Lc60 => f.write_str(&format!("60 <= |{contrast:.1}| < 75")),
            ApcaContrastClass::Lc75 => f.write_str(&format!("75 <= |{contrast:.1}| < 90")),
            ApcaContrastClass::Lc90 => f.write_str(&format!("90 <= |{contrast:.1}| <= 108")),
        }
    }
}

impl ApcaBand {
    /// Lowest Lc magnitude in the band.
    #[must_use]
    pub const fn min_contrast(self) -> f64 {
        match self {
            Self::Lc15 => 15.,
            Self::Lc30 => 30.,
            Self::Lc45 => 45.,
            Self::Lc60 => 60.,
            Self::Lc75 => 75.,
            Self::Lc90 => 90.,
        }
    }
}

impl ApcaContrastClass {
    const fn from_contrast(contrast: f64) -> Self {
        match contrast.abs() {
            15.0..30.0 => Self::Lc15,
            30.0..45.0 => Self::Lc30,
            45.0..60.0 => Self::Lc45,
            60.0..75.0 => Self::Lc60,
            75.0..90.0 => Self::Lc75,
            90.0.. => Self::Lc90,
            _ => Self::BelowLc15,
        }
    }
}

impl Display for ApcaContrastClass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BelowLc15 => f.write_str("BelowLc15"),
            Self::Lc15 => f.write_str("Lc15"),
            Self::Lc30 => f.write_str("Lc30"),
            Self::Lc45 => f.write_str("Lc45"),
            Self::Lc60 => f.write_str("Lc60"),
            Self::Lc75 => f.write_str("Lc75"),
            Self::Lc90 => f.write_str("Lc90"),
        }
    }
}

/* ********************************************************************************************** *
 *                                       Private functions                                        *
 * ********************************************************************************************** */

fn soft_clamped_luminance(red: f64, green: f64, blue: f64) -> f64 {
    const BLACK_THRESHOLD: f64 = 0.022;
    let linear = |channel: f64| (channel / 255.).powf(2.4);
    let y = linear(red).mul_add(
        0.212_672_9,
        linear(green).mul_add(0.715_152_2, linear(blue) * 0.072_175),
    );
    if y < BLACK_THRESHOLD {
        y + (BLACK_THRESHOLD - y).powf(1.414)
    } else {
        y
    }
}

fn signed_contrast(text_y: f64, background_y: f64) -> f64 {
    if (background_y - text_y).abs() < 0.0005 {
        return 0.;
    }

    let difference = if background_y > text_y {
        background_y.powf(0.56) - text_y.powf(0.57)
    } else {
        background_y.powf(0.65) - text_y.powf(0.62)
    };
    let scaled = difference * 1.14;
    if scaled.abs() < 0.1 {
        return 0.;
    }
    // Above the low-contrast cutoff, the offset moves both polarities toward zero.
    (scaled - 0.027_f64.copysign(scaled)) * 100.
}

/* ********************************************************************************************** *
 *                                             Tests                                              *
 * ********************************************************************************************** */

#[allow(non_snake_case)]
#[cfg(test)]
mod tests {
    use super::*;
    use ApcaContrastClass::{BelowLc15, Lc15, Lc30, Lc45, Lc60, Lc75, Lc90};

    #[test]
    fn GIVEN_reference_pairs_WHEN_measured_THEN_signed_contrast_and_class_match() {
        let cases = [
            ([0; 3], [255; 3], 106.040_673, Lc90),
            ([255; 3], [0; 3], -107.884_733, Lc90),
            // Rounding this score before classification would promote it to Lc15.
            ([82; 3], [0; 3], -14.957_810, BelowLc15),
            // Catppuccin Mocha and Latte text on their respective bases.
            ([0xcd, 0xd6, 0xf4], [0x1e, 0x1e, 0x2e], -79.971_162, Lc75),
            ([0x4c, 0x4f, 0x69], [0xef, 0xf1, 0xf5], 79.274_752, Lc75),
        ];
        for (text, background, expected, class) in cases {
            let actual = Apca::from_rgb(&Rgb::from(text), &Rgb::from(background));

            assert!(
                (actual.contrast - expected).abs() < 1e-6,
                "{text:?} on {background:?}: {actual:?}"
            );
            assert_eq!(actual.class, class);
        }
    }

    #[test]
    fn GIVEN_identical_or_nearby_colors_WHEN_measured_THEN_contrast_is_zero() {
        let background = Rgb::from([128; 3]);
        for text in [[127; 3], [128; 3], [129; 3]] {
            assert_eq!(
                Apca::from_rgb(&Rgb::from(text), &background),
                Apca {
                    class: BelowLc15,
                    contrast: 0.
                },
            );
        }
    }

    #[test]
    fn GIVEN_translucent_text_WHEN_measured_THEN_contrast_matches_composited_srgb() {
        let background = Rgb::from([0xef, 0xf1, 0xf5]);
        for (alpha, blended) in [(0, [0xef, 0xf1, 0xf5]), (128, [0x9d, 0xa0, 0xaf])] {
            let text = Rgb::from([0x4c, 0x4f, 0x69, alpha]);
            assert_eq!(
                Apca::from_rgb(&text, &background),
                Apca::from_rgb(&Rgb::from(blended), &background),
            );
        }
    }

    #[test]
    fn GIVEN_either_polarity_WHEN_classified_THEN_thresholds_are_inclusive() {
        let boundaries = [
            (15., BelowLc15, Lc15),
            (30., Lc15, Lc30),
            (45., Lc30, Lc45),
            (60., Lc45, Lc60),
            (75., Lc60, Lc75),
            (90., Lc75, Lc90),
        ];
        for (threshold, below, at) in boundaries {
            for sign in [-1., 1.] {
                assert_eq!(
                    ApcaContrastClass::from_contrast(sign * (threshold - 0.001)),
                    below
                );
                assert_eq!(ApcaContrastClass::from_contrast(sign * threshold), at);
            }
        }
    }
}
