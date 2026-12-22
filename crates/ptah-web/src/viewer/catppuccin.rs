//! Catppuccin color scheme, used as sample data.

use ptah::colorscheme::{
    ActionSurfaces, Color, ColorScheme, NamedPalette, Pairing, Palettes, StatusSurfaces, Surface,
    TextRole, TextSize, Themes, UiTheme, Usage,
};

/* ********************************************************************************************** *
 *                                           Constants                                            *
 * ********************************************************************************************** */

/// Name, Latte color, and Mocha color.
const COLORS: [(&str, [u8; 3], [u8; 3]); 26] = [
    ("Text", [0x4c, 0x4f, 0x69], [0xcd, 0xd6, 0xf4]),
    ("Subtext 1", [0x5c, 0x5f, 0x77], [0xba, 0xc2, 0xde]),
    ("Subtext 0", [0x6c, 0x6f, 0x85], [0xa6, 0xad, 0xc8]),
    ("Overlay 2", [0x7c, 0x7f, 0x93], [0x93, 0x99, 0xb2]),
    ("Overlay 1", [0x8c, 0x8f, 0xa1], [0x7f, 0x84, 0x9c]),
    ("Overlay 0", [0x9c, 0xa0, 0xb0], [0x6c, 0x70, 0x86]),
    ("Surface 2", [0xac, 0xb0, 0xbe], [0x58, 0x5b, 0x70]),
    ("Surface 1", [0xbc, 0xc0, 0xcc], [0x45, 0x47, 0x5a]),
    ("Surface 0", [0xcc, 0xd0, 0xda], [0x31, 0x32, 0x44]),
    ("Base", [0xef, 0xf1, 0xf5], [0x1e, 0x1e, 0x2e]),
    ("Mantle", [0xe6, 0xe9, 0xef], [0x18, 0x18, 0x25]),
    ("Crust", [0xdc, 0xe0, 0xe8], [0x11, 0x11, 0x1b]),
    ("Rosewater", [0xdc, 0x8a, 0x78], [0xf5, 0xe0, 0xdc]),
    ("Flamingo", [0xdd, 0x78, 0x78], [0xf2, 0xcd, 0xcd]),
    ("Pink", [0xea, 0x76, 0xcb], [0xf5, 0xc2, 0xe7]),
    ("Mauve", [0x88, 0x39, 0xef], [0xcb, 0xa6, 0xf7]),
    ("Red", [0xd2, 0x0f, 0x39], [0xf3, 0x8b, 0xa8]),
    ("Maroon", [0xe6, 0x45, 0x53], [0xeb, 0xa0, 0xac]),
    ("Peach", [0xfe, 0x64, 0x0b], [0xfa, 0xb3, 0x87]),
    ("Yellow", [0xdf, 0x8e, 0x1d], [0xf9, 0xe2, 0xaf]),
    ("Green", [0x40, 0xa0, 0x2b], [0xa6, 0xe3, 0xa1]),
    ("Teal", [0x17, 0x92, 0x99], [0x94, 0xe2, 0xd5]),
    ("Sky", [0x04, 0xa5, 0xe5], [0x89, 0xdc, 0xeb]),
    ("Sapphire", [0x20, 0x9f, 0xb5], [0x74, 0xc7, 0xec]),
    ("Blue", [0x1e, 0x66, 0xf5], [0x89, 0xb4, 0xfa]),
    ("Lavender", [0x72, 0x87, 0xfd], [0xb4, 0xbe, 0xfe]),
];

// Indices into `COLORS`.
const TEXT: usize = 0;
const SUBTEXT_1: usize = 1;
const SUBTEXT_0: usize = 2;
const BASE: usize = 9;
const MANTLE: usize = 10;
const CRUST: usize = 11;
/// The first accent color. Every color after it is also an accent.
const ROSEWATER: usize = 12;

/* ********************************************************************************************** *
 *                                        Public functions                                        *
 * ********************************************************************************************** */

/// The Latte and Mocha palettes, with text and every accent color on each background.
pub fn color_scheme() -> ColorScheme {
    ColorScheme {
        name: String::from("Catppuccin"),
        claim: None,
        palettes: Palettes::Multiple(vec![
            palette("Latte", |(name, latte, _)| Color::from_rgb(name, latte)),
            palette("Mocha", |(name, _, mocha)| Color::from_rgb(name, mocha)),
        ]),
        shared_themes: Themes {
            ui: Some(UiTheme {
                primary: surface("Background", BASE),
                secondary: vec![
                    surface("Secondary background", MANTLE),
                    surface("Tertiary background", CRUST),
                ],
                actions: ActionSurfaces::default(),
                statuses: StatusSurfaces::default(),
            }),
            ..Themes::default()
        },
    }
}

/* ********************************************************************************************** *
 *                                       Private functions                                        *
 * ********************************************************************************************** */

fn palette(name: &str, color: impl Fn(&(&str, [u8; 3], [u8; 3])) -> Color) -> NamedPalette {
    NamedPalette {
        name: name.to_string(),
        colors: COLORS.iter().map(color).collect(),
        themes: Themes::default(),
    }
}

fn surface(name: &str, background: usize) -> Surface {
    let text = [
        text(TEXT, Some(TextRole::Normal)),
        text(SUBTEXT_1, Some(TextRole::Muted)),
        text(SUBTEXT_0, Some(TextRole::Muted)),
    ];
    let accents = (ROSEWATER..COLORS.len()).map(|accent| self::text(accent, None));

    Surface {
        name: name.to_string(),
        background,
        foregrounds: text.into_iter().chain(accents).collect(),
        overlays: vec![],
    }
}

const fn text(foreground: usize, role: Option<TextRole>) -> Pairing {
    Pairing {
        foreground,
        usage: Usage::Text {
            size: TextSize::Normal,
            role,
        },
    }
}
