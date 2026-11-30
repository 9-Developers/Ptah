//! Page handlers

use std::collections::HashMap;

use askama::Template;
use axum::{http::StatusCode, response::Html};

use crate::theme::{
    Color, Contrast, PRIMARY_BACKGROUND_FLAG, PRIMARY_FOREGROUND_FLAG, Theme, Variant,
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
    pub contrast_map: HashMap<&'a String, &'a HashMap<String, Contrast>>,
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
        let mut contrast_map: HashMap<&'a String, &'a HashMap<String, Contrast>> =
            contrast_map.iter().collect();

        let index = colors
            .iter()
            .position(|color| color.flags & PRIMARY_BACKGROUND_FLAG != 0)
            .expect("Variant must have a primary background");
        let background = colors.remove(index);
        let background_contrast = contrast_map
            .remove(&background.name)
            .expect("Primary background must have a contrast map");

        let index = colors
            .iter()
            .position(|color| color.flags & PRIMARY_FOREGROUND_FLAG != 0)
            .expect("Variant must have a primary foreground");
        let foreground = colors.remove(index);

        Self {
            background,
            background_contrast,
            colors,
            contrast_map,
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
