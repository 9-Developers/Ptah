//! Color scheme viewer.

mod catppuccin;
mod theme_view;

use askama::Template;
use axum::{http::StatusCode, response::Html};
use ptah::{
    colorscheme::ColorScheme,
    contrast::{ApcaContrastClass, WcagContrastClass},
};

use crate::viewer::theme_view::SchemeView;

/* ********************************************************************************************** *
 *                                             Types                                              *
 * ********************************************************************************************** */

#[derive(Template)]
#[template(path = "index.html")]
struct HomePage<'a> {
    pub scheme: SchemeView<'a>,
}

/* ********************************************************************************************** *
 *                                        Public functions                                        *
 * ********************************************************************************************** */

pub async fn index_route() -> Result<Html<String>, StatusCode> {
    render(&catppuccin::color_scheme())
        .map(Html)
        .map_err(|error| {
            eprintln!("could not render the color scheme: {error}");
            StatusCode::INTERNAL_SERVER_ERROR
        })
}

/* ********************************************************************************************** *
 *                                       Private functions                                        *
 * ********************************************************************************************** */

fn render(scheme: &ColorScheme) -> Result<String, Box<dyn std::error::Error>> {
    let report = scheme.validate().map_err(ptah::Error::from)?;
    let page = HomePage {
        scheme: SchemeView::new(&scheme.name, &report),
    };

    Ok(page.render()?)
}

/* ********************************************************************************************** *
 *                                             Tests                                              *
 * ********************************************************************************************** */

#[allow(non_snake_case)]
#[cfg(test)]
mod tests {
    use ptah::colorscheme::{
        ActionSurfaces, Color, Overlay, Pairing, Palette, Palettes, StatusSurfaces, Surface,
        TerminalTheme, TextSize, Themes, UiTheme, Usage,
    };

    use super::*;

    const TEXT: Usage = Usage::Text {
        size: TextSize::Normal,
        role: None,
    };

    fn scheme(colors: Vec<Color>, shared_themes: Themes) -> ColorScheme {
        ColorScheme {
            name: String::from("Sample"),
            claim: None,
            palettes: Palettes::Single(Palette { colors }),
            shared_themes,
        }
    }

    fn surface(name: &str, background: usize, foregrounds: &[usize]) -> Surface {
        Surface {
            name: name.to_string(),
            background,
            foregrounds: foregrounds
                .iter()
                .map(|foreground| Pairing {
                    foreground: *foreground,
                    usage: TEXT,
                })
                .collect(),
            overlays: vec![],
        }
    }

    fn ui(primary: Surface, secondary: Vec<Surface>) -> Themes {
        Themes {
            ui: Some(UiTheme {
                primary,
                secondary,
                actions: ActionSurfaces::default(),
                statuses: StatusSurfaces::default(),
            }),
            ..Themes::default()
        }
    }

    /// The HTML of each panel, in order.
    fn panels(scheme: &ColorScheme) -> Vec<String> {
        render(scheme)
            .expect("The color scheme should render")
            .split("<section")
            .skip(1)
            .map(String::from)
            .collect()
    }

    fn row<'a>(panel: &'a str, color: &str) -> &'a str {
        panel
            .split("<tr>")
            .find(|row| row.contains(&format!("abbr=\"{color}\"")))
            .expect("The panel should have a row for the color")
    }

    #[test]
    fn GIVEN_multiple_colors_WHEN_rendered_THEN_rows_show_color_values_and_unrounded_thresholds() {
        // White on this background measures 4.4977:1, which displays as 4.50:1.
        let base = [108, 122, 115];
        let scheme = scheme(
            vec![
                Color::from_rgb("base", &base),
                Color::from_rgb("text", &[255; 3]),
                Color::from_rgb("muted", &base),
                Color::from_rgba("tint", &[0xcd, 0xd6, 0xf4, 0x80]),
            ],
            ui(surface("Main", 0, &[1, 2, 3]), vec![]),
        );

        let panels = panels(&scheme);

        assert_eq!(panels.len(), 1);
        let (summary, table) = panels[0]
            .split_once("<table")
            .expect("The panel should have a table");
        assert!(summary.contains("Main: base"));
        assert!(summary.contains("sRGB: <code>#6c7a73</code>"));
        assert!(summary.contains("OKLCH: <code>oklch(0.5657 0.0197 164.1944)</code>"));

        let text = row(table, "text");
        assert!(text.contains("Normal text"));
        assert!(text.contains("4.50:1"));
        assert!(text.contains("met 3:1"));
        assert!(text.contains("-76.71"));
        assert!(text.contains("band 75"));

        let muted = row(table, "muted");
        assert!(muted.contains("below 3:1"));
        assert!(muted.contains("below Lc 15"));

        let tint = row(table, "tint");
        assert!(tint.contains("<code>#cdd6f480</code>"));
        assert!(tint.contains("<code>oklch(0.8787 0.0426 272.2767 / 50.20%)</code>"));
    }

    #[test]
    fn GIVEN_secondary_surface_WHEN_rendered_THEN_each_table_uses_its_own_background() {
        let scheme = scheme(
            vec![
                Color::from_rgb("white", &[255; 3]),
                Color::from_rgb("black", &[0; 3]),
            ],
            ui(
                surface("Main", 0, &[1, 0]),
                vec![surface("Inset", 1, &[0, 1])],
            ),
        );

        let panels = panels(&scheme);

        assert_eq!(panels.len(), 2);
        assert!(panels[0].contains("Main: white"));
        assert!(row(&panels[0], "black").contains("21.00:1"));
        assert!(row(&panels[0], "white").contains("1.00:1"));
        assert!(panels[1].contains("Inset: black"));
        assert!(row(&panels[1], "black").contains("1.00:1"));
        assert!(row(&panels[1], "white").contains("21.00:1"));
        // Each panel's own text uses its first foreground.
        assert!(panels[0].contains("background-color: #ffffff; color: #000000;"));
        assert!(panels[1].contains("background-color: #000000; color: #ffffff;"));
    }

    #[test]
    fn GIVEN_overlays_WHEN_rendered_THEN_background_overlay_has_a_blended_panel() {
        let mut main = surface("Main", 0, &[1]);
        // The UI overlay is measured on the surface, but after the hover color.
        main.overlays = vec![
            Overlay::Background {
                color: 2,
                foregrounds: None,
                overlays: vec![],
            },
            Overlay::Ui { color: 3 },
        ];
        let scheme = scheme(
            vec![
                Color::from_rgb("base", &[0; 3]),
                Color::from_rgb("text", &[255; 3]),
                Color::from_rgba("hover", &[255, 255, 255, 0x33]),
                Color::from_rgb("focus", &[0, 0, 255]),
            ],
            ui(main, vec![]),
        );

        let panels = panels(&scheme);

        assert_eq!(panels.len(), 2);
        assert!(panels[0].contains("Main: base"));
        assert!(row(&panels[0], "focus").contains("UI element"));
        assert!(panels[1].contains("Main: base + hover"));
        assert!(panels[1].contains("sRGB: <code>#333333</code>"));
        assert!(!panels[1].contains("abbr=\"focus\""));
    }

    #[test]
    fn GIVEN_terminal_WHEN_rendered_THEN_palette_is_with_default_text() {
        let scheme = scheme(
            vec![
                Color::from_rgb("base", &[0; 3]),
                Color::from_rgb("text", &[255; 3]),
                Color::from_rgb("red", &[255, 0, 0]),
            ],
            Themes {
                terminal: Some(TerminalTheme {
                    background: 0,
                    cursor_background: Some(1),
                    cursor_foreground: Some(0),
                    foreground: 1,
                    palette: [2; 16],
                    selection_background: Some(2),
                    selection_foreground: None,
                }),
                ..Themes::default()
            },
        );

        let panels = panels(&scheme);

        assert_eq!(panels.len(), 3);
        assert!(panels[0].contains("Terminal: base"));
        assert_eq!(panels[0].matches("abbr=\"red\"").count(), 16);
        assert!(panels[0].contains("Palette color 15"));
        assert!(panels[1].contains("Terminal selection: base + red"));
        assert!(panels[2].contains("Terminal cursor: base + text"));
    }

    #[test]
    fn GIVEN_sample_WHEN_rendered_THEN_shows_every_background_of_every_variant() {
        let html = render(&catppuccin::color_scheme()).expect("Catppuccin should render");

        assert!(html.contains("<h2>Latte</h2>"));
        assert!(html.contains("<h2>Mocha</h2>"));
        for title in [
            "Background: Base",
            "Secondary background: Mantle",
            "Tertiary background: Crust",
        ] {
            assert_eq!(html.matches(&format!("<h3>{title}</h3>")).count(), 2);
        }
    }

    #[test]
    fn GIVEN_malformed_scheme_WHEN_rendered_THEN_returns_the_problems() {
        let error = render(&scheme(vec![], Themes::default()))
            .expect_err("A color scheme without themes is malformed");

        assert_eq!(
            error.to_string(),
            ptah::colorscheme::ColorSchemeError::NoThemes.to_string()
        );
    }
}
