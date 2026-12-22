//! Color scheme theme definitions.

// TODO: Text usage (heading, link, muted, normal, etc.)
// TODO: UI elements (what does it mean?)

/* ********************************************************************************************** *
 *                                             Types                                              *
 * ********************************************************************************************** */

/// What a foreground is used for.
/// This sets the contrast it needs.
/// Ordered weakest to strictest.
#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Usage {
    UI,        // WCAG 1.4.11: 3:1 at AA and AAA
    LargeText, // WCAG 3:1 AA/ 4.5:1 AAA
    Text,      // WCAG 4.5:1 AA / 7:1 AAA
}

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Overlay {
    /// Drawn under content (hover, selection).
    /// Blended over the parent background, the result becomes the background for its own pairings.
    Background {
        /// Background color index.
        color: usize,
        /// None means use the parent's foregrounds.
        foregrounds: Option<Vec<Pairing>>,
        /// E.g., an active indicator on a hovered row
        overlays: Vec<Overlay>,
    },
    /// Drawn on the background (active indicator, focus ring).
    /// Measured against the parent background with `Usage::Ui`.
    Ui {
        /// Color index.
        color: usize,
    },
}

/// Foreground to background usage pairing.
#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Pairing {
    /// Foreground color index.
    pub foreground: usize,
    /// Foreground color usage.
    pub usage: Usage,
}

/// A background and everything drawn on it.
#[derive(Debug, PartialEq)]
pub struct Surface {
    /// Background color index.
    pub background: usize,
    /// Foreground pairings.
    pub foregrounds: Vec<Pairing>,
    /// Overlays.
    pub overlays: Vec<Overlay>,
}
/// Color scheme theme.
#[derive(Debug, PartialEq)]
pub enum Themes {
    /// Code editor theme only.
    Code(CodeTheme),
    /// Terminal theme only.
    Terminal(TerminalTheme),
    /// UI theme only.
    UI(UITheme),
    /// Code editor and terminal themes.
    CodeTerminal(CodeTheme, TerminalTheme),
    /// Code editor and UI themes.
    CodeUI(CodeTheme, UITheme),
    /// Terminal and UI themes.
    TerminalUI(TerminalTheme, UITheme),
    /// Code editor, terminal, and UI themes.
    All(CodeTheme, TerminalTheme, UITheme),
}

/// Code editor theme.
#[derive(Debug, PartialEq)]
pub struct CodeTheme {}

/// Terminal theme.
#[derive(Debug, PartialEq)]
pub struct TerminalTheme {
    /// Terminal background color.
    pub background: usize,
    /// Cursor color.
    pub cursor_background: Option<usize>,
    /// Cursor text color.
    pub cursor_foreground: Option<usize>,
    /// Default foreground color.
    pub foreground: usize,
    /// 16 color palette.
    pub palette: [usize; 16],
    /// Selected text background color.
    pub selection_background: Option<usize>,
    /// Selected text foreground color.
    pub selection_foreground: Option<usize>,
}

/// UI theme background to foreground map.
#[derive(Debug, PartialEq)]
pub struct UIThemeElement {
    /// Background color index.
    pub background: usize,
    /// Foreground color indices that are valid against this background.
    pub foregrounds: Vec<usize>,
    /// Overlays that are valid against this background.
    pub overlays: Vec<usize>,
}

/// Theme/colorscheme definition.
#[derive(Debug, PartialEq)]
pub struct UITheme {
    /// Primary background and elements.
    pub primary: UIThemeElement,
    pub secondary: Vec<UIThemeElement>,

    pub action: Option<UIThemeElement>,
    pub danger: Option<UIThemeElement>,
    pub error: Option<UIThemeElement>,
    pub focus: Option<UIThemeElement>,
    pub info: Option<UIThemeElement>,
    pub success: Option<UIThemeElement>,
    pub warning: Option<UIThemeElement>,
}
