//! Color scheme builders shared by tests.

use crate::colorscheme::{
    ActionSurfaces, Color, NamedPalette, Pairing, Palette, Palettes, StatusSurfaces, Surface,
    TerminalTheme, TextSize, Themes, UiTheme, Usage,
};

pub fn colors(names: &[&str]) -> Vec<Color> {
    names
        .iter()
        .map(|name| Color::from_rgb(name, &[0; 3]))
        .collect()
}

pub fn palette(name: &str, names: &[&str]) -> NamedPalette {
    NamedPalette {
        name: name.to_string(),
        colors: colors(names),
        themes: Themes::default(),
    }
}

/// A single palette with three colors.
pub fn single() -> Palettes {
    Palettes::Single(Palette {
        colors: colors(&["Base", "Text", "Hover"]),
    })
}

pub const fn pairing(foreground: usize) -> Pairing {
    Pairing {
        foreground,
        usage: Usage::Text {
            size: TextSize::Normal,
            role: None,
        },
    }
}

pub fn surface(name: &str, background: usize, foreground: usize) -> Surface {
    Surface {
        name: name.to_string(),
        background,
        foregrounds: vec![pairing(foreground)],
        overlays: vec![],
    }
}

pub fn ui(primary: Surface, danger: Option<Surface>) -> Themes {
    Themes {
        ui: Some(UiTheme {
            primary,
            secondary: vec![],
            actions: ActionSurfaces {
                danger,
                ..ActionSurfaces::default()
            },
            statuses: StatusSurfaces::default(),
        }),
        ..Themes::default()
    }
}

/// Terminal theme whose last palette color and cursor can be set.
pub fn terminal(last: usize, cursor: Option<usize>) -> Themes {
    let mut palette = [0; 16];
    palette[15] = last;

    Themes {
        terminal: Some(TerminalTheme {
            background: 0,
            cursor_background: cursor,
            cursor_foreground: None,
            foreground: 1,
            palette,
            selection_background: None,
            selection_foreground: None,
        }),
        ..Themes::default()
    }
}
