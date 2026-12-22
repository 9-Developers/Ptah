//! Color scheme viewer.

mod theme_view;

use askama::Template;
use axum::{http::StatusCode, response::Html};

use ptah::colorscheme::ColorScheme;

use crate::viewer::theme_view::TemplateTheme;

/* ********************************************************************************************** *
 *                                             Types                                              *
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

/* ********************************************************************************************** *
 *                                       Private functions                                        *
 * ********************************************************************************************** */

fn get_catppuccin() -> ColorScheme {
    ColorScheme {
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
