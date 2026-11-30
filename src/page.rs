//! Page handlers

use std::collections::HashMap;

use askama::Template;
use axum::{http::StatusCode, response::Html};

use crate::theme::*;

/* ********************************************************************************************** *
 *                                           Constants                                            *
 * ********************************************************************************************** */

/* ********************************************************************************************** *
 *                                             Types                                              *
 * ********************************************************************************************** */

struct TemplateTheme<'a> {
    pub name: &'a str,
    pub variants: Vec<TemplateVariant<'a>>,
}

impl<'a> From<&'a Theme> for TemplateTheme<'a> {
    fn from(Theme { name, variants }: &'a Theme) -> Self {
        Self {
            name,
            variants: variants.iter().map(TemplateVariant::from).collect(),
        }
    }
}

struct TemplateVariant<'a> {
    pub background: TemplateBackground<'a>,
    pub secondary_backgrounds: Vec<TemplateBackground<'a>>,
    pub element_colors: Vec<&'a Color>,
    pub foreground: &'a Color,
    pub foreground_colors: Vec<&'a Color>,
    pub name: &'a str,
}

struct TemplateBackground<'a> {
    pub color: &'a Color,
    pub contrast: &'a HashMap<String, Contrast>,
}

impl<'a> From<&'a Variant> for TemplateVariant<'a> {
    fn from(
        Variant {
            colors,
            contrast_map,
            name,
            term_color_indices: _,
        }: &'a Variant,
    ) -> Self {
        let background_for = |color: &'a Color| TemplateBackground {
            color,
            contrast: contrast_map
                .get(&color.name)
                .expect("Background must have a contrast map"),
        };
        let mut background = None;
        let mut secondary_backgrounds = Vec::new();
        let mut element_colors: Vec<&'a Color> = Vec::new();
        let mut foreground_colors: Vec<&'a Color> = Vec::new();

        for color in colors {
            if color.flags & PRIMARY_BACKGROUND_FLAG != 0 {
                background.get_or_insert_with(|| background_for(color));
            } else if color.flags & SECONDARY_BACKGROUND_FLAG != 0 {
                secondary_backgrounds.push(background_for(color));
            }

            if is_element(color) {
                element_colors.push(color);
            }

            if is_foreground(color) {
                foreground_colors.push(color);
            }
        }

        let foreground = foreground_colors
            .iter()
            .find(|color| color.flags & PRIMARY_FOREGROUND_FLAG != 0)
            .expect("Variant must have a primary foreground");

        Self {
            background: background.expect("Variant must have a primary background"),
            secondary_backgrounds,
            element_colors,
            foreground,
            foreground_colors,
            name,
        }
    }
}

/* ********************************************************************************************** *
 *                                             Pages                                              *
 * ********************************************************************************************** */

#[derive(Template)]
#[template(path = "index.html")]
struct HomePage<'a> {
    pub theme: TemplateTheme<'a>,
}

/* ********************************************************************************************** *
 *                                        Public functions                                        *
 * ********************************************************************************************** */

pub async fn index_route() -> Result<Html<String>, StatusCode> {
    let theme = get_catppuccin();
    let page = HomePage {
        theme: (&theme).into(),
    };

    Ok(Html(
        page.render()
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    ))
}

fn get_catppuccin() -> Theme {
    Theme {
        name: String::from("Catppuccin"),
        variants: vec![
            Variant::from(
                "Latte",
                vec![
                    Color::from_rgb("Text", &[0x4c, 0x4f, 0x69], PRIMARY_FOREGROUND_FLAG),
                    Color::from_rgb("Subtext 1", &[0x5c, 0x5f, 0x77], SECONDARY_FOREGROUND_FLAG),
                    Color::from_rgb("Subtext 0", &[0x6c, 0x6f, 0x85], SECONDARY_FOREGROUND_FLAG),
                    Color::from_rgb("Overlay 2", &[0x7c, 0x7f, 0x93], OVERLAY_FLAG),
                    Color::from_rgb("Overlay 1", &[0x8c, 0x8f, 0xa1], OVERLAY_FLAG),
                    Color::from_rgb("Overlay 0", &[0x9c, 0xa0, 0xb0], OVERLAY_FLAG),
                    Color::from_rgb("Surface 2", &[0xac, 0xb0, 0xbe], SURFACE_FLAG),
                    Color::from_rgb("Surface 1", &[0xbc, 0xc0, 0xcc], SURFACE_FLAG),
                    Color::from_rgb("Surface 0", &[0xcc, 0xd0, 0xda], SURFACE_FLAG),
                    Color::from_rgb("Base", &[0xef, 0xf1, 0xf5], PRIMARY_BACKGROUND_FLAG),
                    Color::from_rgb("Mantle", &[0xe6, 0xe9, 0xef], SECONDARY_BACKGROUND_FLAG),
                    Color::from_rgb("Crust", &[0xdc, 0xe0, 0xe8], SECONDARY_BACKGROUND_FLAG),
                    Color::from_rgb("Rosewater", &[0xdc, 0x8a, 0x78], SECONDARY_FOREGROUND_FLAG),
                    Color::from_rgb("Flamingo", &[0xdd, 0x78, 0x78], SECONDARY_FOREGROUND_FLAG),
                    Color::from_rgb("Pink", &[0xea, 0x76, 0xcb], SECONDARY_FOREGROUND_FLAG),
                    Color::from_rgb("Mauve", &[0x88, 0x39, 0xef], SECONDARY_FOREGROUND_FLAG),
                    Color::from_rgb(
                        "Red",
                        &[0xd2, 0x0f, 0x39],
                        DANGER_BACKGROUND_FLAG
                            | DANGER_ELEMENT_FLAG
                            | DANGER_FOREGROUND_FLAG
                            | SECONDARY_FOREGROUND_FLAG,
                    ),
                    Color::from_rgb("Maroon", &[0xe6, 0x45, 0x53], SECONDARY_FOREGROUND_FLAG),
                    Color::from_rgb("Peach", &[0xfe, 0x64, 0x0b], SECONDARY_FOREGROUND_FLAG),
                    Color::from_rgb(
                        "Yellow",
                        &[0xdf, 0x8e, 0x1d],
                        WARNING_BACKGROUND_FLAG
                            | WARNING_ELEMENT_FLAG
                            | WARNING_FOREGROUND_FLAG
                            | SECONDARY_FOREGROUND_FLAG,
                    ),
                    Color::from_rgb(
                        "Green",
                        &[0x40, 0xa0, 0x2b],
                        SUCCESS_BACKGROUND_FLAG
                            | SUCCESS_ELEMENT_FLAG
                            | SUCCESS_FOREGROUND_FLAG
                            | SECONDARY_FOREGROUND_FLAG,
                    ),
                    Color::from_rgb("Teal", &[0x17, 0x92, 0x99], SECONDARY_FOREGROUND_FLAG),
                    Color::from_rgb("Sky", &[0x04, 0xa5, 0xe5], SECONDARY_FOREGROUND_FLAG),
                    Color::from_rgb("Sapphire", &[0x20, 0x9f, 0xb5], SECONDARY_FOREGROUND_FLAG),
                    Color::from_rgb(
                        "Blue",
                        &[0x1e, 0x66, 0xf5],
                        INFO_BACKGROUND_FLAG
                            | INFO_ELEMENT_FLAG
                            | INFO_FOREGROUND_FLAG
                            | SECONDARY_FOREGROUND_FLAG,
                    ),
                    Color::from_rgb(
                        "Lavender",
                        &[0x72, 0x87, 0xfd],
                        FOCUS_FLAG | SECONDARY_FOREGROUND_FLAG,
                    ),
                ],
            ),
            Variant::from(
                "Mocha",
                vec![
                    Color::from_rgb("Text", &[0xcd, 0xd6, 0xf4], PRIMARY_FOREGROUND_FLAG),
                    Color::from_rgb("Subtext 1", &[0xba, 0xc2, 0xde], SECONDARY_FOREGROUND_FLAG),
                    Color::from_rgb("Subtext 0", &[0xa6, 0xad, 0xc8], SECONDARY_FOREGROUND_FLAG),
                    Color::from_rgb("Overlay 2", &[0x93, 0x99, 0xb2], OVERLAY_FLAG),
                    Color::from_rgb("Overlay 1", &[0x7f, 0x84, 0x9c], OVERLAY_FLAG),
                    Color::from_rgb("Overlay 0", &[0x6c, 0x70, 0x86], OVERLAY_FLAG),
                    Color::from_rgb("Surface 2", &[0x58, 0x5b, 0x70], SURFACE_FLAG),
                    Color::from_rgb("Surface 1", &[0x45, 0x47, 0x5a], SURFACE_FLAG),
                    Color::from_rgb("Surface 0", &[0x31, 0x32, 0x44], SURFACE_FLAG),
                    Color::from_rgb("Base", &[0x1e, 0x1e, 0x2e], PRIMARY_BACKGROUND_FLAG),
                    Color::from_rgb("Mantle", &[0x18, 0x18, 0x25], SECONDARY_BACKGROUND_FLAG),
                    Color::from_rgb("Crust", &[0x11, 0x11, 0x1b], SECONDARY_BACKGROUND_FLAG),
                    Color::from_rgb("Rosewater", &[0xf5, 0xe0, 0xdc], SECONDARY_FOREGROUND_FLAG),
                    Color::from_rgb("Flamingo", &[0xf2, 0xcd, 0xcd], SECONDARY_FOREGROUND_FLAG),
                    Color::from_rgb("Pink", &[0xf5, 0xc2, 0xe7], SECONDARY_FOREGROUND_FLAG),
                    Color::from_rgb("Mauve", &[0xcb, 0xa6, 0xf7], SECONDARY_FOREGROUND_FLAG),
                    Color::from_rgb(
                        "Red",
                        &[0xf3, 0x8b, 0xa8],
                        DANGER_BACKGROUND_FLAG
                            | DANGER_ELEMENT_FLAG
                            | DANGER_FOREGROUND_FLAG
                            | SECONDARY_FOREGROUND_FLAG,
                    ),
                    Color::from_rgb("Maroon", &[0xeb, 0xa0, 0xac], SECONDARY_FOREGROUND_FLAG),
                    Color::from_rgb("Peach", &[0xfa, 0xb3, 0x87], SECONDARY_FOREGROUND_FLAG),
                    Color::from_rgb(
                        "Yellow",
                        &[0xf9, 0xe2, 0xaf],
                        WARNING_BACKGROUND_FLAG
                            | WARNING_ELEMENT_FLAG
                            | WARNING_FOREGROUND_FLAG
                            | SECONDARY_FOREGROUND_FLAG,
                    ),
                    Color::from_rgb(
                        "Green",
                        &[0xa6, 0xe3, 0xa1],
                        SUCCESS_BACKGROUND_FLAG
                            | SUCCESS_ELEMENT_FLAG
                            | SUCCESS_FOREGROUND_FLAG
                            | SECONDARY_FOREGROUND_FLAG,
                    ),
                    Color::from_rgb("Teal", &[0x94, 0xe2, 0xd5], SECONDARY_FOREGROUND_FLAG),
                    Color::from_rgb("Sky", &[0x89, 0xdc, 0xeb], SECONDARY_FOREGROUND_FLAG),
                    Color::from_rgb("Sapphire", &[0x74, 0xc7, 0xec], SECONDARY_FOREGROUND_FLAG),
                    Color::from_rgb(
                        "Blue",
                        &[0x89, 0xb4, 0xfa],
                        INFO_BACKGROUND_FLAG
                            | INFO_ELEMENT_FLAG
                            | INFO_FOREGROUND_FLAG
                            | SECONDARY_FOREGROUND_FLAG,
                    ),
                    Color::from_rgb(
                        "Lavender",
                        &[0xb4, 0xbe, 0xfe],
                        FOCUS_FLAG | SECONDARY_FOREGROUND_FLAG,
                    ),
                ],
            ),
        ],
    }
}

#[allow(non_snake_case)]
#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{SECONDARY_FOREGROUND_FLAG, SURFACE_FLAG};

    #[test]
    fn GIVEN_multiple_colors_WHEN_rendered_THEN_rows_show_color_values_and_unrounded_thresholds() {
        // White on this background measures 4.4977:1, which displays as 4.50:1.
        let base = [108, 122, 115];
        let mut variant = Variant::from(
            "Sample",
            vec![
                Color::from_rgb("base", &base, PRIMARY_BACKGROUND_FLAG),
                Color::from_rgb("text", &[255; 3], PRIMARY_FOREGROUND_FLAG),
                Color::from_rgb("muted", &base, SECONDARY_FOREGROUND_FLAG),
                Color::from_rgb("surface", &[160; 3], SURFACE_FLAG),
                Color::from_rgba("tint", &[0xcd, 0xd6, 0xf4, 0x80], SECONDARY_FOREGROUND_FLAG),
            ],
        );
        variant
            .contrast_map
            .get_mut("base")
            .expect("The base should have a contrast map")
            .remove("tint");
        let theme = Theme::from("Palette", vec![variant]);
        let html = HomePage {
            theme: (&theme).into(),
        }
        .render()
        .expect("The palette should render");

        let (before_table, table) = html
            .split_once("<table")
            .expect("The variant should have a foreground table");
        assert!(before_table.contains("Background: base"));
        assert!(before_table.contains("sRGB: <code>#6c7a73</code>"));
        assert!(before_table.contains("OKLCH: <code>oklch(0.5657 0.0197 164.1944)</code>"));

        assert!(table.contains("4.50:1"));
        assert!(table.contains("met 3:1"));
        assert!(table.contains("-76.71"));
        assert!(table.contains("band 75"));
        assert_eq!(table.matches("class=\"contrast-badge\"").count(), 4);

        let muted_row = table
            .split("<tr>")
            .find(|row| row.contains("<code>#6c7a73</code>"))
            .expect("The muted foreground should show its hex value");
        assert!(muted_row.contains("<code>oklch(0.5657 0.0197 164.1944)</code>"));
        assert!(muted_row.contains("below 3:1"));
        assert!(muted_row.contains("below Lc 15"));

        let tint_row = table
            .split("<tr>")
            .find(|row| row.contains("<code>#cdd6f480</code>"))
            .expect("The translucent foreground should show its hex value with alpha");
        assert!(tint_row.contains("<code>oklch(0.8787 0.0426 272.2767 / 50.20%)</code>"));
        assert!(tint_row.contains("Contrast unavailable"));
    }

    #[test]
    fn GIVEN_secondary_backgrounds_WHEN_rendered_THEN_each_table_uses_its_own_background() {
        let variant = Variant::from(
            "Sample",
            vec![
                Color::from_rgb("inset", &[0; 3], SECONDARY_BACKGROUND_FLAG),
                Color::from_rgb(
                    "base",
                    &[255; 3],
                    PRIMARY_BACKGROUND_FLAG | SECONDARY_BACKGROUND_FLAG,
                ),
                Color::from_rgb("text", &[255; 3], PRIMARY_FOREGROUND_FLAG),
                Color::from_rgb(
                    "alert",
                    &[255, 0, 0],
                    DANGER_BACKGROUND_FLAG | DANGER_FOREGROUND_FLAG,
                ),
                Color::from_rgb("alternate", &[108, 122, 115], SECONDARY_BACKGROUND_FLAG),
            ],
        );
        let theme = Theme::from("Palette", vec![variant]);
        let html = HomePage {
            theme: (&theme).into(),
        }
        .render()
        .expect("The palette should render");

        let mut tables = html.split("<table ").skip(1);
        for (background, wcag, apca) in [
            ("base", "1.00:1", "below Lc 15"),
            ("inset", "21.00:1", "-107.88"),
            ("alternate", "4.50:1", "-76.71"),
        ] {
            let table = tables.next().expect("Each pane should have a table");
            assert!(table.contains(&format!("aria-label=\"Sample colors on {background}\"")));
            assert_eq!(table.matches("scope=\"row\"").count(), 2);
            let (before_alert, _) = table
                .split_once("abbr=\"alert\"")
                .expect("The alert foreground should appear on every background");
            assert!(before_alert.contains("abbr=\"text\""));
            assert!(before_alert.contains(wcag));
            assert!(before_alert.contains(apca));
        }
        assert!(tables.next().is_none());
        assert_eq!(html.matches("WCAG threshold key").count(), 1);
    }
}
