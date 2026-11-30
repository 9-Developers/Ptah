//! Theme color definitions.

use std::fmt;

/* ********************************************************************************************** *
 *                                           Constants                                            *
 * ********************************************************************************************** */

pub const BORDER_ACTIVE_FLAG: u32 = 1;
pub const BORDER_INACTIVE_FLAG: u32 = 1 << 1;
pub const CURSOR_FLAG: u32 = 1 << 2;
pub const DANGER_BACKGROUND_FLAG: u32 = 1 << 3;
pub const DANGER_ELEMENT_FLAG: u32 = 1 << 4;
pub const DANGER_FOREGROUND_FLAG: u32 = 1 << 5;
pub const FOCUS_FLAG: u32 = 1 << 6;
pub const INFO_BACKGROUND_FLAG: u32 = 1 << 7;
pub const INFO_ELEMENT_FLAG: u32 = 1 << 8;
pub const INFO_FOREGROUND_FLAG: u32 = 1 << 9;
pub const OVERLAY_FLAG: u32 = 1 << 10;
pub const PRIMARY_BACKGROUND_FLAG: u32 = 1 << 11;
pub const PRIMARY_HEADING_FLAG: u32 = 1 << 12;
pub const PRIMARY_FOREGROUND_FLAG: u32 = 1 << 13;
pub const SECONDARY_BACKGROUND_FLAG: u32 = 1 << 14;
pub const SECONDARY_ELEMENT_FLAG: u32 = 1 << 15;
pub const SECONDARY_HEADING_FLAG: u32 = 1 << 16;
pub const SECONDARY_FOREGROUND_FLAG: u32 = 1 << 17;
pub const SUCCESS_BACKGROUND_FLAG: u32 = 1 << 18;
pub const SUCCESS_ELEMENT_FLAG: u32 = 1 << 19;
pub const SUCCESS_FOREGROUND_FLAG: u32 = 1 << 20;
pub const SURFACE_FLAG: u32 = 1 << 21;
pub const WARNING_BACKGROUND_FLAG: u32 = 1 << 22;
pub const WARNING_ELEMENT_FLAG: u32 = 1 << 23;
pub const WARNING_FOREGROUND_FLAG: u32 = 1 << 24;

/* ********************************************************************************************** *
 *                                             Types                                              *
 * ********************************************************************************************** */

/// Theme variant color definition.
#[derive(Debug, PartialEq)]
pub struct Color {
    /// Color usage flags.
    pub flags: u32,
    /// Color name (red, error text, THE BLOOD OF THE OLD GODS, etc.).
    pub name: String,
    /// OKLCH formatted color definition.
    pub oklch: Oklch,
    /// RGB hexadecimal formatted color definition.
    pub rgb: Rgb,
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
#[derive(Debug, Eq, PartialEq)]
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
    #[must_use]
    pub fn from_oklch(name: &str, oklch: &[f64; 3], flags: u32) -> Self {
        let oklch = Oklch::from(oklch);
        let rgb = Rgb::from(&oklch);

        Self {
            flags,
            name: name.to_string(),
            oklch,
            rgb,
        }
    }

    #[must_use]
    pub fn from_oklcha(name: &str, oklch: &[f64; 4], flags: u32) -> Self {
        let oklch = Oklch::from(oklch);
        let rgb = Rgb::from(&oklch);

        Self {
            flags,
            name: name.to_string(),
            oklch,
            rgb,
        }
    }

    #[must_use]
    pub fn from_rgb(name: &str, rgb: &[u8; 3], flags: u32) -> Self {
        let rgb = Rgb::from(rgb);
        let oklch = Oklch::from(&rgb);

        Self {
            flags,
            name: name.to_string(),
            oklch,
            rgb,
        }
    }

    #[must_use]
    pub fn from_rgba(name: &str, rgb: &[u8; 4], flags: u32) -> Self {
        let rgb = Rgb::from(rgb);
        let oklch = Oklch::from(&rgb);

        Self {
            flags,
            name: name.to_string(),
            oklch,
            rgb,
        }
    }
}

impl From<&[f64; 3]> for Oklch {
    fn from(value: &[f64; 3]) -> Self {
        Self {
            l: value[0],
            c: value[1],
            h: value[2],
            a: 1.,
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
impl From<&Oklch> for Rgb {
    #[allow(clippy::many_single_char_names)]
    fn from(value: &Oklch) -> Self {
        let (sin_h, cos_h): (f64, f64) = value.h.to_radians().sin_cos();
        let a: f64 = value.c * cos_h;
        let b: f64 = value.c * sin_h;

        let l = 0.999_999_998_450_519_8_f64
            .mul_add(
                value.l,
                0.396_337_792_173_767_86_f64.mul_add(a, 0.215_803_758_060_758_8 * b),
            )
            .powi(3);
        let m = 1.000_000_008_881_760_9_f64
            .mul_add(
                value.l,
                (-0.105_561_342_323_656_35_f64).mul_add(a, -0.063_854_174_771_705_91 * b),
            )
            .powi(3);
        let s = 1.000_000_054_672_410_8_f64
            .mul_add(
                value.l,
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
    use crate::theme::*;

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
}
