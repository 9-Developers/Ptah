//! Page handlers

use std::collections::HashMap;

use askama::Template;
use axum::{http::StatusCode, response::Html};

use crate::theme::{
    ApcaContrastClass, Color, Contrast, PRIMARY_BACKGROUND_FLAG, PRIMARY_FOREGROUND_FLAG, Theme,
    Variant, WcagContrastClass,
};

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
    pub background: &'a Color,
    pub background_contrast: &'a HashMap<String, Contrast>,
    pub colors: Vec<&'a Color>,
    pub foreground: &'a Color,
    pub name: &'a str,
}

impl<'a> From<&'a Variant> for TemplateVariant<'a> {
    fn from(
        Variant {
            colors,
            contrast_map,
            name,
        }: &'a Variant,
    ) -> Self {
        let mut colors: Vec<&'a Color> = colors.iter().collect();
        let index = colors
            .iter()
            .position(|color| color.flags & PRIMARY_BACKGROUND_FLAG != 0)
            .expect("Variant must have a primary background");
        let background = colors.remove(index);
        let background_contrast = contrast_map
            .get(&background.name)
            .expect("Primary background must have a contrast map");

        let foreground = colors
            .iter()
            .copied()
            .find(|color| color.flags & PRIMARY_FOREGROUND_FLAG != 0)
            .expect("Variant must have a primary foreground");

        Self {
            background,
            background_contrast,
            colors,
            foreground,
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
                    Color::from_rgb("base", &[0xef, 0xf1, 0xf5], PRIMARY_BACKGROUND_FLAG),
                    Color::from_rgb("text", &[0x4c, 0x4f, 0x69], PRIMARY_FOREGROUND_FLAG),
                ],
            ),
            Variant::from(
                "Mocha",
                vec![
                    Color::from_rgb("base", &[0x1e, 0x1e, 0x2e], PRIMARY_BACKGROUND_FLAG),
                    Color::from_rgb("text", &[0xcd, 0xd6, 0xf4], PRIMARY_FOREGROUND_FLAG),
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
    fn GIVEN_multiple_colors_WHEN_rendered_THEN_badges_show_the_highest_unrounded_thresholds() {
        // White on this background measures 4.4977:1, which displays as 4.50:1.
        let base = [108, 122, 115];
        let variant = Variant::from(
            "Sample",
            vec![
                Color::from_rgb("base", &base, PRIMARY_BACKGROUND_FLAG),
                Color::from_rgb("text", &[255; 3], PRIMARY_FOREGROUND_FLAG),
                Color::from_rgb("muted", &base, SECONDARY_FOREGROUND_FLAG),
                Color::from_rgb("surface", &[160; 3], SURFACE_FLAG),
            ],
        );
        let theme = Theme::from("Palette", vec![variant]);
        let html = HomePage {
            theme: (&theme).into(),
        }
        .render()
        .expect("The palette should render");

        assert!(html.contains("4.50:1"));
        assert!(html.contains("met 3:1"));
        assert!(html.contains("-76.71"));
        assert!(html.contains("band 75"));
        assert!(html.contains("below 3:1"));
        assert!(html.contains("below Lc 15"));
        assert_eq!(html.matches("class=\"contrast-badge\"").count(), 4);
        assert!(html.contains("Contrast unavailable"));
    }
}
