//! Theme color definitions.

use std::{error::Error, fmt};

/* ********************************************************************************************** *
 *                                           Constants                                            *
 * ********************************************************************************************** */

/// How far a linear sRGB channel may be outside [0, 1] and still count as in gamut.
///
/// Rounding OKLCH to four decimals, as [`Oklch::from`] does, moves some sRGB colors out of gamut by
/// up to 0.00044.
const GAMUT_TOLERANCE: f64 = 0.0005;

/* ********************************************************************************************** *
 *                                             Types                                              *
 * ********************************************************************************************** */

/// Theme variant color definition.
///
/// Every format describes the same color: setting one updates the others.
#[derive(Debug, PartialEq)]
pub struct Color {
    /// Color name (red, error text, THE BLOOD OF THE OLD GODS, etc.).
    name: String,
    /// OKLCH formatted color definition.
    oklch: Oklch,
    /// RGB hexadecimal formatted color definition.
    rgb: Rgb,
    /// HSL color definition.
    hsl: Hsl,
}

/// Reasons a color is invalid.
#[derive(Debug, PartialEq)]
pub enum ColorError {
    /// The color cannot be displayed in sRGB.
    OutOfGamut {
        /// Color name.
        name: String,
        /// Color definition.
        oklch: Oklch,
    },
    /// A component is not a number that its notation allows.
    OutOfRange {
        /// Color name.
        name: String,
        /// Component name.
        component: &'static str,
        /// Component value.
        value: f64,
        /// Highest value allowed. The lowest is always 0.
        max: f64,
    },
}

/// Hsl color definition.
#[derive(Debug, PartialEq)]
pub struct Hsl {
    /// Hue [0, 360].
    pub h: f64,
    /// Saturation [0, 100].
    pub s: f64,
    /// Lightness [0, 100].
    pub l: f64,
    /// Alpha/opacity [0, 100].
    pub a: f64,
}

/// OKLCH color definition.
#[derive(Debug, PartialEq)]
pub struct Oklch {
    /// Lightness [0, 1].
    pub l: f64,
    /// Chroma [0, 0.4].
    pub c: f64,
    /// Hue [0, 360].
    pub h: f64,
    /// Alpha/opacity [0, 100].
    pub a: f64,
}

/// RGB color definition.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Rgb {
    /// Red [0, 255].
    pub r: u8,
    /// Green [0, 255].
    pub g: u8,
    /// Blue [0, 255].
    pub b: u8,
    /// Alpha/opacity [0, 255].
    pub a: u8,
}

/* ********************************************************************************************** *
 *                                        Implementations                                         *
 * ********************************************************************************************** */

impl Color {
    /// Create an opaque color from HSL hue, saturation, and lightness.
    ///
    /// # Errors
    ///
    /// Returns an error if a component is out of range.
    pub fn from_hsl(name: &str, hsl: &[f64; 3]) -> Result<Self, ColorError> {
        Self::new_hsl(name, Hsl::from(hsl))
    }

    /// Create a color from HSL hue, saturation, lightness, and alpha.
    ///
    /// # Errors
    ///
    /// Returns an error if a component is out of range.
    pub fn from_hsla(name: &str, hsl: &[f64; 4]) -> Result<Self, ColorError> {
        Self::new_hsl(name, Hsl::from(hsl))
    }

    /// Create an opaque color from OKLCH lightness, chroma, and hue.
    ///
    /// # Errors
    ///
    /// Returns an error if a component is out of range or the color is outside the sRGB gamut.
    pub fn from_oklch(name: &str, oklch: &[f64; 3]) -> Result<Self, ColorError> {
        Self::new_oklch(name, Oklch::from(oklch))
    }

    /// Create a color from OKLCH lightness, chroma, hue, and alpha.
    ///
    /// # Errors
    ///
    /// Returns an error if a component is out of range or the color is outside the sRGB gamut.
    pub fn from_oklcha(name: &str, oklch: &[f64; 4]) -> Result<Self, ColorError> {
        Self::new_oklch(name, Oklch::from(oklch))
    }

    /// Create an opaque color from red, green, and blue.
    #[must_use]
    pub fn from_rgb(name: &str, rgb: &[u8; 3]) -> Self {
        Self::new_rgb(name, Rgb::from(rgb))
    }

    /// Create a color from red, green, blue, and alpha.
    #[must_use]
    pub fn from_rgba(name: &str, rgb: &[u8; 4]) -> Self {
        Self::new_rgb(name, Rgb::from(rgb))
    }

    /// Color name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// HSL color definition.
    #[must_use]
    pub const fn hsl(&self) -> &Hsl {
        &self.hsl
    }

    /// OKLCH color definition.
    #[must_use]
    pub const fn oklch(&self) -> &Oklch {
        &self.oklch
    }

    /// RGB color definition.
    #[must_use]
    pub const fn rgb(&self) -> &Rgb {
        &self.rgb
    }

    /// Whether the color is fully opaque in every format.
    ///
    /// RGB alone is not enough: an alpha such as 99.9% rounds to 255.
    pub(super) const fn is_opaque(&self) -> bool {
        self.rgb.a == u8::MAX && self.hsl.a >= 100. && self.oklch.a >= 100.
    }

    /// Rename the color.
    pub fn set_name(&mut self, name: &str) {
        self.name = name.to_string();
    }

    /// Change the color in every format.
    ///
    /// # Errors
    ///
    /// Returns an error, and leaves the color unchanged, if a component is out of range.
    pub fn set_hsl(&mut self, hsl: Hsl) -> Result<(), ColorError> {
        *self = Self::new_hsl(&self.name, hsl)?;
        Ok(())
    }

    /// Change the color in every format.
    ///
    /// # Errors
    ///
    /// Returns an error, and leaves the color unchanged, if a component is out of range or the
    /// color is outside the sRGB gamut.
    pub fn set_oklch(&mut self, oklch: Oklch) -> Result<(), ColorError> {
        *self = Self::new_oklch(&self.name, oklch)?;
        Ok(())
    }

    /// Change the color in every format.
    pub fn set_rgb(&mut self, rgb: Rgb) {
        *self = Self::new_rgb(&self.name, rgb);
    }

    fn new_hsl(name: &str, hsl: Hsl) -> Result<Self, ColorError> {
        validate_components(
            name,
            [
                ("hue", hsl.h, 360.),
                ("saturation", hsl.s, 100.),
                ("lightness", hsl.l, 100.),
                ("alpha", hsl.a, 100.),
            ],
        )?;

        let rgb = Rgb::from(&hsl);
        let oklch = Oklch::from(&rgb);

        Ok(Self {
            name: name.to_string(),
            oklch,
            rgb,
            hsl,
        })
    }

    fn new_oklch(name: &str, oklch: Oklch) -> Result<Self, ColorError> {
        // The gamut check limits chroma further, by lightness and hue.
        validate_components(
            name,
            [
                ("lightness", oklch.l, 1.),
                ("chroma", oklch.c, 1.),
                ("hue", oklch.h, 360.),
                ("alpha", oklch.a, 100.),
            ],
        )?;
        if !oklch.is_in_srgb_gamut() {
            return Err(ColorError::OutOfGamut {
                name: name.to_string(),
                oklch,
            });
        }

        let rgb = Rgb::from(&oklch);
        let hsl = Hsl::from(&rgb);

        Ok(Self {
            name: name.to_string(),
            oklch,
            rgb,
            hsl,
        })
    }

    fn new_rgb(name: &str, rgb: Rgb) -> Self {
        let oklch = Oklch::from(&rgb);
        let hsl = Hsl::from(&rgb);

        Self {
            name: name.to_string(),
            oklch,
            rgb,
            hsl,
        }
    }
}

impl fmt::Display for ColorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfGamut { name, oklch } => {
                write!(f, "color \"{name}\" is outside the sRGB gamut: {oklch}")
            }
            Self::OutOfRange {
                name,
                component,
                value,
                max,
            } => write!(
                f,
                "color \"{name}\" has {component} {value}, which is not between 0 and {max}"
            ),
        }
    }
}

impl Error for ColorError {}

impl From<&[f64; 3]> for Hsl {
    fn from(value: &[f64; 3]) -> Self {
        Self {
            h: value[0],
            s: value[1],
            l: value[2],
            a: 100.,
        }
    }
}

impl From<[f64; 3]> for Hsl {
    fn from(value: [f64; 3]) -> Self {
        Self::from(&value)
    }
}

impl From<&[f64; 4]> for Hsl {
    fn from(value: &[f64; 4]) -> Self {
        Self {
            h: value[0],
            s: value[1],
            l: value[2],
            a: value[3],
        }
    }
}

impl From<[f64; 4]> for Hsl {
    fn from(value: [f64; 4]) -> Self {
        Self::from(&value)
    }
}

impl fmt::Display for Hsl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "hsl({:.4} {:.4}% {:.4}%", self.h, self.s, self.l)?;
        if self.a < 100.0 {
            write!(f, " / {:.2}%", self.a)?;
        }
        f.write_str(")")
    }
}

impl From<&Rgb> for Hsl {
    #[allow(clippy::many_single_char_names)]
    fn from(value: &Rgb) -> Self {
        let r = f64::from(value.r) / 255.;
        let g = f64::from(value.g) / 255.;
        let b = f64::from(value.b) / 255.;

        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let chroma = max - min;
        let l = f64::midpoint(max, min);

        // Compare the integer channels so grays never reach the divisions below.
        let (h, s) = if value.r == value.g && value.g == value.b {
            (0., 0.)
        } else {
            let sector = if value.r >= value.g && value.r >= value.b {
                (g - b) / chroma
            } else if value.g >= value.b {
                (b - r) / chroma + 2.
            } else {
                (r - g) / chroma + 4.
            };

            (
                (sector * 60.).rem_euclid(360.),
                chroma / (1. - 2.0_f64.mul_add(l, -1.).abs()),
            )
        };

        Self {
            h: (h * 10_000.).round() / 10_000.,
            s: (s * 1_000_000.).round() / 10_000.,
            l: (l * 1_000_000.).round() / 10_000.,
            a: f64::from(value.a) / 255. * 100.,
        }
    }
}

impl From<Rgb> for Hsl {
    fn from(value: Rgb) -> Self {
        Self::from(&value)
    }
}

impl Oklch {
    /// Whether sRGB can display this color, within [`GAMUT_TOLERANCE`].
    fn is_in_srgb_gamut(&self) -> bool {
        self.to_linear_srgb()
            .iter()
            .all(|channel| (-GAMUT_TOLERANCE..=1. + GAMUT_TOLERANCE).contains(channel))
    }

    /// Convert to linear sRGB channels, which are outside [0, 1] for colors outside the gamut.
    #[allow(clippy::many_single_char_names)]
    fn to_linear_srgb(&self) -> [f64; 3] {
        let (sin_h, cos_h): (f64, f64) = self.h.to_radians().sin_cos();
        let a: f64 = self.c * cos_h;
        let b: f64 = self.c * sin_h;

        let l = 0.999_999_998_450_519_8_f64
            .mul_add(
                self.l,
                0.396_337_792_173_767_86_f64.mul_add(a, 0.215_803_758_060_758_8 * b),
            )
            .powi(3);
        let m = 1.000_000_008_881_760_9_f64
            .mul_add(
                self.l,
                (-0.105_561_342_323_656_35_f64).mul_add(a, -0.063_854_174_771_705_91 * b),
            )
            .powi(3);
        let s = 1.000_000_054_672_410_8_f64
            .mul_add(
                self.l,
                (-0.089_484_182_094_965_75_f64).mul_add(a, -1.291_485_537_864_091_7 * b),
            )
            .powi(3);

        let r = 4.076_741_661_347_994_f64.mul_add(
            l,
            (-3.307_711_590_408_193_3_f64).mul_add(m, 0.230_969_928_729_427_9 * s),
        );
        let g = (-1.268_438_004_092_176_f64).mul_add(
            l,
            2.609_757_400_663_371_5_f64.mul_add(m, -0.341_319_396_310_219_6 * s),
        );
        let b = (-0.004_196_086_541_837_109_f64).mul_add(
            l,
            (-0.703_418_614_459_449_6_f64).mul_add(m, 1.707_614_700_930_944_8 * s),
        );

        [r, g, b]
    }
}

impl From<&[f64; 3]> for Oklch {
    fn from(value: &[f64; 3]) -> Self {
        Self {
            l: value[0],
            c: value[1],
            h: value[2],
            a: 100.,
        }
    }
}

impl From<[f64; 3]> for Oklch {
    fn from(value: [f64; 3]) -> Self {
        Self::from(&value)
    }
}

impl From<&[f64; 4]> for Oklch {
    fn from(value: &[f64; 4]) -> Self {
        Self {
            l: value[0],
            c: value[1],
            h: value[2],
            a: value[3],
        }
    }
}

impl From<[f64; 4]> for Oklch {
    fn from(value: [f64; 4]) -> Self {
        Self::from(&value)
    }
}

impl fmt::Display for Oklch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "oklch({:.4} {:.4} {:.4}", self.l, self.c, self.h)?;
        if self.a < 100.0 {
            write!(f, " / {:.2}%", self.a)?;
        }
        f.write_str(")")
    }
}

impl From<&Rgb> for Oklch {
    #[allow(clippy::many_single_char_names)]
    fn from(value: &Rgb) -> Self {
        // sRGB to gamma linear
        let l_r: f64 = srgb_to_linear(value.r);
        let l_g: f64 = srgb_to_linear(value.g);
        let l_b: f64 = srgb_to_linear(value.b);

        // Approximate cone responses
        let cone_l: f64 = l_b
            .mul_add(
                0.051_445_992_9,
                l_g.mul_add(0.536_332_536_3, l_r * 0.412_221_470_8),
            )
            .cbrt();
        let cone_m: f64 = l_b
            .mul_add(
                0.107_396_956_6,
                l_g.mul_add(0.680_699_545_1, l_r * 0.211_903_498_2),
            )
            .cbrt();
        let cone_s: f64 = l_b
            .mul_add(
                0.629_978_700_5,
                l_g.mul_add(0.281_718_837_6, l_r * 0.088_302_461_9),
            )
            .cbrt();

        // Lab perceptual polar coordinates
        let l: f64 = cone_l.mul_add(
            0.210_454_255_3,
            cone_m.mul_add(0.793_617_785_0, -0.004_072_046_8 * cone_s),
        );
        let a: f64 = cone_l.mul_add(
            1.977_998_495_1,
            cone_m.mul_add(-2.428_592_205_0, 0.450_593_709_9 * cone_s),
        );
        let b: f64 = cone_l.mul_add(
            0.025_904_037_1,
            cone_m.mul_add(0.782_771_766_2, -0.808_675_766_0 * cone_s),
        );

        // OKLCH chroma
        let c: f64 = a.hypot(b);
        // OKLCH hue
        let h: f64 = b.atan2(a).to_degrees().rem_euclid(360.);

        Self {
            l: (l * 10_000.).round() / 10_000.,
            c: (c * 10_000.).round() / 10_000.,
            h: (h * 10_000.).round() / 10_000.,
            a: f64::from(value.a) / 255. * 100.,
        }
    }
}

impl From<Rgb> for Oklch {
    fn from(value: Rgb) -> Self {
        Self::from(&value)
    }
}

impl Rgb {
    /// Blend this color over a background, in 8-bit sRGB.
    ///
    /// The background is treated as opaque; if it is translucent, blend it over its own
    /// backdrop first.
    #[must_use]
    pub fn blend_over(&self, background: &Self) -> Self {
        let alpha = f64::from(self.a) / 255.;
        #[allow(clippy::cast_possible_truncation)]
        #[allow(clippy::cast_sign_loss)]
        let blend = |foreground: u8, background: u8| {
            let base = f64::from(background);
            alpha.mul_add(f64::from(foreground) - base, base).round() as u8
        };

        Self {
            r: blend(self.r, background.r),
            g: blend(self.g, background.g),
            b: blend(self.b, background.b),
            a: u8::MAX,
        }
    }
}

impl From<&[u8; 3]> for Rgb {
    fn from(value: &[u8; 3]) -> Self {
        Self {
            r: value[0],
            g: value[1],
            b: value[2],
            a: 0xff,
        }
    }
}

impl From<[u8; 3]> for Rgb {
    fn from(value: [u8; 3]) -> Self {
        Self::from(&value)
    }
}

impl From<&[u8; 4]> for Rgb {
    fn from(value: &[u8; 4]) -> Self {
        Self {
            r: value[0],
            g: value[1],
            b: value[2],
            a: value[3],
        }
    }
}

impl From<[u8; 4]> for Rgb {
    fn from(value: [u8; 4]) -> Self {
        Self::from(&value)
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.r, self.g, self.b)?;
        if self.a != u8::MAX {
            write!(f, "{:02x}", self.a)?;
        }
        Ok(())
    }
}

#[allow(clippy::cast_possible_truncation)]
#[allow(clippy::cast_sign_loss)]
impl From<&Hsl> for Rgb {
    fn from(value: &Hsl) -> Self {
        let saturation = (value.s / 100.).clamp(0., 1.);
        let lightness = (value.l / 100.).clamp(0., 1.);
        let amplitude = saturation * lightness.min(1. - lightness);
        // CSS Color 4 HSL to sRGB; `offset` selects the channel.
        let channel = |offset: f64| {
            let k = (offset + value.h / 30.).rem_euclid(12.);
            let color = amplitude.mul_add(-(k - 3.).min(9. - k).clamp(-1., 1.), lightness);
            (color * 255.).round() as u8
        };

        Self {
            r: channel(0.),
            g: channel(8.),
            b: channel(4.),
            a: ((value.a / 100.0).clamp(0.0, 1.0) * 255.0).round() as u8,
        }
    }
}

impl From<Hsl> for Rgb {
    fn from(value: Hsl) -> Self {
        Self::from(&value)
    }
}

#[allow(clippy::cast_possible_truncation)]
#[allow(clippy::cast_sign_loss)]
impl From<&Oklch> for Rgb {
    /// Clips channels outside the sRGB gamut. [`Color::from_oklch`] rejects them instead.
    fn from(value: &Oklch) -> Self {
        let [r, g, b] = value.to_linear_srgb();

        Self {
            r: linear_to_srgb(r),
            g: linear_to_srgb(g),
            b: linear_to_srgb(b),
            a: ((value.a / 100.0).clamp(0.0, 1.0) * 255.0).round() as u8,
        }
    }
}

impl From<Oklch> for Rgb {
    fn from(value: Oklch) -> Self {
        Self::from(&value)
    }
}

/* ********************************************************************************************** *
 *                                       Private functions                                        *
 * ********************************************************************************************** */

/// Check that each component, given as its name, value, and highest value, is in range.
fn validate_components(
    name: &str,
    components: [(&'static str, f64, f64); 4],
) -> Result<(), ColorError> {
    for (component, value, max) in components {
        // Also false for NaN.
        if !(0. ..=max).contains(&value) {
            return Err(ColorError::OutOfRange {
                name: name.to_string(),
                component,
                value,
                max,
            });
        }
    }

    Ok(())
}

#[inline]
fn srgb_to_linear(color: u8) -> f64 {
    let color: f64 = f64::from(color) / 255f64;

    if color <= 0.04045 {
        color / 12.92
    } else {
        ((color + 0.055) / 1.055).powf(2.4)
    }
}

#[allow(clippy::cast_possible_truncation)]
#[allow(clippy::cast_sign_loss)]
#[inline]
fn linear_to_srgb(color: f64) -> u8 {
    let color: f64 = color.clamp(0., 1.);
    let color: f64 = if color <= 0.003_130_8 {
        color * 12.92
    } else {
        color.powf(1. / 2.4).mul_add(1.055, -0.055)
    };

    (color * 255.).round() as u8
}

/* ********************************************************************************************** *
 *                                             Tests                                              *
 * ********************************************************************************************** */

#[allow(non_snake_case)]
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn GIVEN_reference_colors_WHEN_Hsl_from_sRGB_THEN_returns_correct_value() {
        let cases = [
            ([0x00, 0x00, 0x00], [0., 0., 0.]),
            ([0xff, 0xff, 0xff], [0., 0., 100.]),
            ([0x80, 0x80, 0x80], [0., 0., 50.1961]),
            ([0xff, 0x00, 0x00], [0., 100., 50.]),
            ([0x00, 0xff, 0x00], [120., 100., 50.]),
            ([0x00, 0x00, 0xff], [240., 100., 50.]),
            // Red is the largest channel and blue exceeds green, so the hue wraps past 0.
            ([0xff, 0x00, 0x80], [329.8824, 100., 50.]),
            // Catppuccin Mocha base.
            ([0x1e, 0x1e, 0x2e], [240., 21.0526, 14.9020]),
        ];
        for (rgb, hsl) in cases {
            assert_eq!(Hsl::from(Rgb::from(rgb)), Hsl::from(hsl), "{rgb:?}");
        }
    }

    #[test]
    fn GIVEN_sRGB_colors_WHEN_converted_through_Hsl_THEN_round_trips() {
        for r in (0..=255).step_by(15) {
            for g in (0..=255).step_by(15) {
                for b in (0..=255).step_by(15) {
                    let rgb = Rgb::from([r, g, b, r]);
                    assert_eq!(Rgb::from(Hsl::from(&rgb)), rgb);
                }
            }
        }
    }

    #[test]
    fn GIVEN_any_notation_WHEN_Color_created_THEN_all_formats_agree() {
        let red = Rgb::from([0xff, 0x00, 0x00]);
        let colors = [
            Color::from_rgb("Red", &[0xff, 0x00, 0x00]),
            Color::from_hsl("Red", &[0., 100., 50.]).expect("Red is in range"),
            Color::from_oklch("Red", &[0.628, 0.2577, 29.2339]).expect("Red is in gamut"),
        ];
        for color in colors {
            assert_eq!(color.rgb, red, "{color:?}");
            assert_eq!(color.hsl, Hsl::from(&red), "{color:?}");
            assert!((color.oklch.l - 0.628).abs() < 0.001, "{color:?}");
            assert!((color.oklch.a - 100.).abs() < f64::EPSILON, "{color:?}");
        }
    }

    #[test]
    fn GIVEN_translucent_color_WHEN_created_THEN_alpha_is_a_percentage() {
        let colors = [
            Color::from_hsla("Hover", &[0., 100., 50., 20.]).expect("Red is in range"),
            Color::from_oklcha("Hover", &[0.628, 0.2577, 29.2339, 20.]).expect("Red is in gamut"),
            Color::from_rgba("Hover", &[0xff, 0x00, 0x00, 51]),
        ];
        for color in colors {
            assert_eq!(color.rgb.a, 51, "{color:?}");
            assert!((color.hsl.a - 20.).abs() < 1e-9, "{color:?}");
            assert!((color.oklch.a - 20.).abs() < 1e-9, "{color:?}");
        }
    }

    #[test]
    fn GIVEN_catppuccin_base_WHEN_Oklch_from_sRGB_THEN_returns_correct_value() {
        // Given
        // #1e1e2e
        let rgb = Rgb {
            r: 0x1e,
            g: 0x1e,
            b: 0x2e,
            a: 0xff,
        };
        // oklch(0.243 0.030 283.911)
        let expected = Oklch {
            l: 0.2429,
            c: 0.0304,
            h: 283.9110,
            a: 100.,
        };

        // When
        let actual: Oklch = Oklch::from(rgb);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_base_WHEN_sRGB_from_Oklch_THEN_returns_correct_value() {
        // Given
        // oklch(0.243 0.030 283.911)
        let oklch = Oklch {
            l: 0.2429,
            c: 0.0304,
            h: 283.9110,
            a: 100.,
        };
        // #1e1e2e
        let expected = Rgb {
            r: 0x1e,
            g: 0x1e,
            b: 0x2e,
            a: 0xff,
        };

        // When
        let actual: Rgb = Rgb::from(oklch);

        // Then
        assert_eq!(actual, expected, "Oklch should convert to RGB");
    }

    #[test]
    fn GIVEN_catppuccin_crust_WHEN_Oklch_from_sRGB_THEN_returns_correct_value() {
        // Given
        // #11111b
        let rgb = Rgb {
            r: 0x11,
            g: 0x11,
            b: 0x1b,
            a: 0xff,
        };
        // oklch(0.183 0.020 284.204)
        let expected = Oklch {
            l: 0.1828,
            c: 0.0204,
            h: 284.2039,
            a: 100.,
        };

        // When
        let actual: Oklch = Oklch::from(rgb);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_crust_WHEN_sRGB_from_Oklch_THEN_returns_correct_value() {
        // Given
        // oklch(0.183 0.020 284.204)
        let oklch = Oklch {
            l: 0.1828,
            c: 0.0204,
            h: 284.2039,
            a: 100.,
        };
        // #11111b
        let expected = Rgb {
            r: 0x11,
            g: 0x11,
            b: 0x1b,
            a: 0xff,
        };

        // When
        let actual: Rgb = Rgb::from(oklch);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_text_WHEN_Oklch_from_sRGB_THEN_returns_correct_value() {
        // Given
        // #cdd6f4
        let rgb = Rgb {
            r: 0xcd,
            g: 0xd6,
            b: 0xf4,
            a: 0xff,
        };
        // oklch(0.879 0.043 272.277)
        let expected = Oklch {
            l: 0.8787,
            c: 0.0426,
            h: 272.2767,
            a: 100.,
        };

        // When
        let actual: Oklch = Oklch::from(rgb);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_text_WHEN_sRGB_from_Oklch_THEN_returns_correct_value() {
        // Given
        // oklch(0.879 0.043 272.277)
        let oklch = Oklch {
            l: 0.8787,
            c: 0.0426,
            h: 272.2767,
            a: 100.,
        };
        // #cdd6f4
        let expected = Rgb {
            r: 0xcd,
            g: 0xd6,
            b: 0xf4,
            a: 0xff,
        };

        // When
        let actual: Rgb = Rgb::from(oklch);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_pink_WHEN_Oklch_from_sRGB_THEN_returns_correct_value() {
        // Given
        // #f5c2e7
        let rgb = Rgb {
            r: 0xf5,
            g: 0xc2,
            b: 0xe7,
            a: 0xff,
        };
        // oklch(0.870 0.075 336.304)
        let expected = Oklch {
            l: 0.8700,
            c: 0.0752,
            h: 336.3041,
            a: 100.,
        };

        // When
        let actual: Oklch = Oklch::from(rgb);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_pink_WHEN_sRGB_from_Oklch_THEN_returns_correct_value() {
        // Given
        // oklch(0.870 0.075 336.304)
        let oklch = Oklch {
            l: 0.8700,
            c: 0.0752,
            h: 336.3041,
            a: 100.,
        };
        // #f5c2e7
        let expected = Rgb {
            r: 0xf5,
            g: 0xc2,
            b: 0xe7,
            a: 0xff,
        };

        // When
        let actual: Rgb = Rgb::from(oklch);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_red_WHEN_Oklch_from_sRGB_THEN_returns_correct_value() {
        // Given
        // #f38ba8
        let rgb = Rgb {
            r: 0xf3,
            g: 0x8b,
            b: 0xa8,
            a: 0xff,
        };
        // oklch(0.756 0.130 2.764)
        let expected = Oklch {
            l: 0.7556,
            c: 0.1297,
            h: 2.7642,
            a: 100.,
        };

        // When
        let actual: Oklch = Oklch::from(rgb);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_red_WHEN_sRGB_from_Oklch_THEN_returns_correct_value() {
        // Given
        // oklch(0.756 0.130 2.764)
        let oklch = Oklch {
            l: 0.7556,
            c: 0.1297,
            h: 2.7642,
            a: 100.,
        };
        // #f38ba8
        let expected = Rgb {
            r: 0xf3,
            g: 0x8b,
            b: 0xa8,
            a: 0xff,
        };

        // When
        let actual: Rgb = Rgb::from(oklch);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_maroon_WHEN_Oklch_from_sRGB_THEN_returns_correct_value() {
        // Given
        // #eba0ac
        let rgb = Rgb {
            r: 0xeb,
            g: 0xa0,
            b: 0xac,
            a: 0xff,
        };
        // oklch(0.782 0.090 8.848)
        let expected = Oklch {
            l: 0.7821,
            c: 0.0903,
            h: 8.8482,
            a: 100.,
        };

        // When
        let actual: Oklch = Oklch::from(rgb);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_maroon_WHEN_sRGB_from_Oklch_THEN_returns_correct_value() {
        // Given
        // oklch(0.782 0.090 8.848)
        let oklch = Oklch {
            l: 0.7821,
            c: 0.0903,
            h: 8.8482,
            a: 100.,
        };
        // #eba0ac
        let expected = Rgb {
            r: 0xeb,
            g: 0xa0,
            b: 0xac,
            a: 0xff,
        };

        // When
        let actual: Rgb = Rgb::from(oklch);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_peach_WHEN_Oklch_from_sRGB_THEN_returns_correct_value() {
        // Given
        // #fab387
        let rgb = Rgb {
            r: 0xfa,
            g: 0xb3,
            b: 0x87,
            a: 0xff,
        };
        // oklch(0.824 0.101 52.629)
        let expected = Oklch {
            l: 0.8237,
            c: 0.1015,
            h: 52.6294,
            a: 100.,
        };

        // When
        let actual: Oklch = Oklch::from(rgb);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_peach_WHEN_sRGB_from_Oklch_THEN_returns_correct_value() {
        // Given
        // oklch(0.824 0.101 52.629)
        let oklch = Oklch {
            l: 0.8237,
            c: 0.1015,
            h: 52.6294,
            a: 100.,
        };
        // #fab387
        let expected = Rgb {
            r: 0xfa,
            g: 0xb3,
            b: 0x87,
            a: 0xff,
        };

        // When
        let actual: Rgb = Rgb::from(oklch);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_yellow_WHEN_Oklch_from_sRGB_THEN_returns_correct_value() {
        // Given
        // #f9e2af
        let rgb = Rgb {
            r: 0xf9,
            g: 0xe2,
            b: 0xaf,
            a: 0xff,
        };
        // oklch(0.919 0.070 86.528)
        let expected = Oklch {
            l: 0.9193,
            c: 0.0704,
            h: 86.5281,
            a: 100.,
        };

        // When
        let actual: Oklch = Oklch::from(rgb);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_yellow_WHEN_sRGB_from_Oklch_THEN_returns_correct_value() {
        // Given
        // oklch(0.919 0.070 86.528)
        let oklch = Oklch {
            l: 0.9193,
            c: 0.0704,
            h: 86.5281,
            a: 100.,
        };
        // #f9e2af
        let expected = Rgb {
            r: 0xf9,
            g: 0xe2,
            b: 0xaf,
            a: 0xff,
        };

        // When
        let actual: Rgb = Rgb::from(oklch);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_green_WHEN_Oklch_from_sRGB_THEN_returns_correct_value() {
        // Given
        // #a6e3a1
        let rgb = Rgb {
            r: 0xa6,
            g: 0xe3,
            b: 0xa1,
            a: 0xff,
        };
        // oklch(0.858 0.109 142.715)
        let expected = Oklch {
            l: 0.8577,
            c: 0.1092,
            h: 142.7153,
            a: 100.,
        };

        // When
        let actual: Oklch = Oklch::from(rgb);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_green_WHEN_sRGB_from_Oklch_THEN_returns_correct_value() {
        // Given
        // oklch(0.858 0.109 142.715)
        let oklch = Oklch {
            l: 0.8577,
            c: 0.1092,
            h: 142.7153,
            a: 100.,
        };
        // #a6e3a1
        let expected = Rgb {
            r: 0xa6,
            g: 0xe3,
            b: 0xa1,
            a: 0xff,
        };

        // When
        let actual: Rgb = Rgb::from(oklch);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_teal_WHEN_Oklch_from_sRGB_THEN_returns_correct_value() {
        // Given
        // #94e2d5
        let rgb = Rgb {
            r: 0x94,
            g: 0xe2,
            b: 0xd5,
            a: 0xff,
        };
        // oklch(0.858 0.079 182.750)
        let expected = Oklch {
            l: 0.8585,
            c: 0.0792,
            h: 182.7495,
            a: 100.,
        };

        // When
        let actual: Oklch = Oklch::from(rgb);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_teal_WHEN_sRGB_from_Oklch_THEN_returns_correct_value() {
        // Given
        // oklch(0.858 0.079 182.750)
        let oklch = Oklch {
            l: 0.8585,
            c: 0.0792,
            h: 182.7495,
            a: 100.,
        };
        // #94e2d5
        let expected = Rgb {
            r: 0x94,
            g: 0xe2,
            b: 0xd5,
            a: 0xff,
        };

        // When
        let actual: Rgb = Rgb::from(oklch);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_sky_WHEN_Oklch_from_sRGB_THEN_returns_correct_value() {
        // Given
        // #89dceb
        let rgb = Rgb {
            r: 0x89,
            g: 0xdc,
            b: 0xeb,
            a: 0xff,
        };
        // oklch(0.847 0.083 210.255)
        let expected = Oklch {
            l: 0.8467,
            c: 0.0833,
            h: 210.2545,
            a: 100.,
        };

        // When
        let actual: Oklch = Oklch::from(rgb);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_sky_WHEN_sRGB_from_Oklch_THEN_returns_correct_value() {
        // Given
        // oklch(0.847 0.083 210.255)
        let oklch = Oklch {
            l: 0.8467,
            c: 0.0833,
            h: 210.2545,
            a: 100.,
        };
        // #89dceb
        let expected = Rgb {
            r: 0x89,
            g: 0xdc,
            b: 0xeb,
            a: 0xff,
        };

        // When
        let actual: Rgb = Rgb::from(oklch);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_sapphire_WHEN_Oklch_from_sRGB_THEN_returns_correct_value() {
        // Given
        // #74c7ec
        let rgb = Rgb {
            r: 0x74,
            g: 0xc7,
            b: 0xec,
            a: 0xff,
        };
        // oklch(0.791 0.096 228.653)
        let expected = Oklch {
            l: 0.7906,
            c: 0.0965,
            h: 228.6527,
            a: 100.,
        };

        // When
        let actual: Oklch = Oklch::from(rgb);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_sapphire_WHEN_sRGB_from_Oklch_THEN_returns_correct_value() {
        // Given
        // oklch(0.791 0.096 228.653)
        let oklch = Oklch {
            l: 0.7906,
            c: 0.0965,
            h: 228.6527,
            a: 100.,
        };
        // #74c7ec
        let expected = Rgb {
            r: 0x74,
            g: 0xc7,
            b: 0xec,
            a: 0xff,
        };

        // When
        let actual: Rgb = Rgb::from(oklch);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_blue_WHEN_Oklch_from_sRGB_THEN_returns_correct_value() {
        // Given
        // #89b4fa
        let rgb = Rgb {
            r: 0x89,
            g: 0xb4,
            b: 0xfa,
            a: 0xff,
        };
        // oklch(0.766 0.111 259.885)
        let expected = Oklch {
            l: 0.7664,
            c: 0.1113,
            h: 259.8850,
            a: 100.,
        };

        // When
        let actual: Oklch = Oklch::from(rgb);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_blue_WHEN_sRGB_from_Oklch_THEN_returns_correct_value() {
        // Given
        // oklch(0.766 0.111 259.885)
        let oklch = Oklch {
            l: 0.7664,
            c: 0.1113,
            h: 259.8850,
            a: 100.,
        };
        // #89b4fa
        let expected = Rgb {
            r: 0x89,
            g: 0xb4,
            b: 0xfa,
            a: 0xff,
        };

        // When
        let actual: Rgb = Rgb::from(oklch);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_mauve_WHEN_Oklch_from_sRGB_THEN_returns_correct_value() {
        // Given
        // #cba6f7
        let rgb = Rgb {
            r: 0xcb,
            g: 0xa6,
            b: 0xf7,
            a: 0xff,
        };
        // oklch(0.787 0.119 304.769)
        let expected = Oklch {
            l: 0.7871,
            c: 0.1187,
            h: 304.7693,
            a: 100.,
        };

        // When
        let actual: Oklch = Oklch::from(rgb);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_mauve_WHEN_sRGB_from_Oklch_THEN_returns_correct_value() {
        // Given
        // oklch(0.787 0.119 304.769)
        let oklch = Oklch {
            l: 0.7871,
            c: 0.1187,
            h: 304.7693,
            a: 100.,
        };
        // #cba6f7
        let expected = Rgb {
            r: 0xcb,
            g: 0xa6,
            b: 0xf7,
            a: 0xff,
        };

        // When
        let actual: Rgb = Rgb::from(oklch);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_lavender_WHEN_Oklch_from_sRGB_THEN_returns_correct_value() {
        // Given
        // #b4befe
        let rgb = Rgb {
            r: 0xb4,
            g: 0xbe,
            b: 0xfe,
            a: 0xff,
        };
        // oklch(0.817 0.091 277.309)
        let expected = Oklch {
            l: 0.8166,
            c: 0.0910,
            h: 277.3092,
            a: 100.,
        };

        // When
        let actual: Oklch = Oklch::from(rgb);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_catppuccin_lavender_WHEN_sRGB_from_Oklch_THEN_returns_correct_value() {
        // Given
        // oklch(0.817 0.091 277.309)
        let oklch = Oklch {
            l: 0.8171,
            c: 0.0910,
            h: 277.3092,
            a: 100.,
        };
        // #b4befe
        let expected = Rgb {
            r: 0xb4,
            g: 0xbe,
            b: 0xfe,
            a: 0xff,
        };

        // When
        let actual: Rgb = Rgb::from(oklch);

        // Then
        assert_eq!(actual, expected, "RGB should convert to OKLCH");
    }

    #[test]
    fn GIVEN_color_outside_sRGB_WHEN_created_from_oklch_THEN_returns_error() {
        let cases = [
            // Display P3 green.
            [0.8486, 0.3685, 145.6449],
            // Slightly more chroma than sRGB red.
            [0.628, 0.262, 29.2339],
            // As light as white, but not neutral.
            [1., 0.01, 0.],
        ];
        for [l, c, h] in cases {
            for actual in [
                Color::from_oklch("Vivid", &[l, c, h]),
                Color::from_oklcha("Vivid", &[l, c, h, 50.]),
            ] {
                assert!(
                    matches!(&actual, Err(ColorError::OutOfGamut { name, .. }) if name == "Vivid"),
                    "{actual:?}"
                );
            }
        }
    }

    #[test]
    fn GIVEN_sRGB_color_WHEN_created_from_its_oklch_THEN_is_in_gamut() {
        let accepts = |rgb: [u8; 3]| {
            let Oklch { l, c, h, .. } = Oklch::from(Rgb::from(rgb));
            let actual = Color::from_oklch("Boundary", &[l, c, h]);
            assert!(actual.is_ok(), "{rgb:?}: {actual:?}");
        };

        // The sRGB color that rounding moves furthest out of gamut.
        accepts([252, 253, 255]);
        for r in (0..=255).step_by(15) {
            for g in (0..=255).step_by(15) {
                for b in (0..=255).step_by(15) {
                    accepts([r, g, b]);
                }
            }
        }
    }

    #[test]
    fn GIVEN_component_out_of_range_WHEN_created_THEN_returns_error() {
        let cases = [
            (Color::from_hsla("Bad", &[361., 0., 0., 0.]), "hue"),
            (Color::from_hsla("Bad", &[0., 150., 0., 0.]), "saturation"),
            (Color::from_hsla("Bad", &[0., 0., -1., 0.]), "lightness"),
            (Color::from_hsla("Bad", &[0., 0., 0., 150.]), "alpha"),
            (Color::from_hsl("Bad", &[f64::NAN, 0., 0.]), "hue"),
            (Color::from_oklcha("Bad", &[1.001, 0., 0., 0.]), "lightness"),
            (Color::from_oklcha("Bad", &[0.5, -0.1, 0., 0.]), "chroma"),
            (Color::from_oklcha("Bad", &[0.5, 0., -1., 0.]), "hue"),
            (Color::from_oklcha("Bad", &[0.5, 0., 0., f64::NAN]), "alpha"),
        ];
        for (actual, expected) in cases {
            assert!(
                matches!(&actual, Err(ColorError::OutOfRange { component, .. }) if *component == expected),
                "{expected}: {actual:?}"
            );
        }
    }

    #[test]
    fn GIVEN_color_WHEN_any_format_set_THEN_all_formats_change() {
        let blue = Color::from_rgb("Accent", &[0, 0, 0xff]);
        let mut color = Color::from_rgb("Accent", &[0xff, 0, 0]);

        color.set_rgb(Rgb::from([0, 0, 0xff]));
        assert_eq!(color, blue);

        color
            .set_hsl(Hsl::from([120., 100., 50.]))
            .expect("Green is in range");
        assert_eq!(color, Color::from_rgb("Accent", &[0, 0xff, 0]));

        color
            .set_oklch(Oklch::from(Rgb::from([0, 0, 0xff])))
            .expect("Blue is in gamut");
        assert_eq!(color, blue);
    }

    #[test]
    fn GIVEN_invalid_value_WHEN_set_THEN_color_is_unchanged() {
        let mut color = Color::from_rgb("Accent", &[0xff, 0, 0]);

        assert!(color.set_hsl(Hsl::from([0., 101., 50.])).is_err());
        assert!(color.set_oklch(Oklch::from([0.7, 0.3, 150.])).is_err());
        assert_eq!(color, Color::from_rgb("Accent", &[0xff, 0, 0]));
    }
}
