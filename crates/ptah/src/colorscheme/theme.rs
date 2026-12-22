//! Color scheme theme definitions.

/* ********************************************************************************************** *
 *                                             Types                                              *
 * ********************************************************************************************** */

/// What a foreground is used for.
/// This sets the contrast it needs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Usage {
    /// Has no contrast requirement: disabled controls, decoration, and logos.
    /// Reported, but never falls short of an accessibility claim.
    Exempt,
    /// Non-text visuals needed to identify a control or its state, or to understand
    /// content: icons, input borders, focus rings.
    /// WCAG 1.4.11: 3:1 at AA and AAA.
    Ui,
    /// Text.
    Text {
        /// Text size.
        size: TextSize,
        /// What the text means, or `None` for text without a specific role.
        role: Option<TextRole>,
    },
}

/// Text size, which sets the contrast that text needs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TextSize {
    /// At least 24px, or at least 18.66px and bold.
    /// WCAG: 3:1 AA / 4.5:1 AAA.
    Large,
    /// Any other size.
    /// WCAG: 4.5:1 AA / 7:1 AAA.
    Normal,
}

/// What a text foreground means.
/// This does not affect the contrast it needs, see [`TextSize`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TextRole {
    /// Headings and titles.
    Heading,
    /// Hyperlinks.
    Link,
    /// De-emphasized text, such as captions and placeholders.
    Muted,
    /// Body text.
    Normal,
}

/// Color drawn over a background, usually translucent.
#[derive(Debug, Eq, PartialEq)]
pub enum Overlay {
    /// Drawn under content (hover, selection).
    /// Blended over the parent background, the result becomes the background for its own pairings.
    Background {
        /// Background color index.
        color: usize,
        /// None means use the parent's foregrounds.
        foregrounds: Option<Vec<Pairing>>,
        /// E.g., an active indicator on a hovered row
        overlays: Vec<Self>,
    },
    /// Drawn on the background (active indicator, focus ring).
    /// Measured against the parent background with [`Usage::Ui`].
    Ui {
        /// Color index.
        color: usize,
    },
}

/// Foreground to background usage pairing.
#[derive(Debug, Eq, PartialEq)]
pub struct Pairing {
    /// Foreground color index.
    pub foreground: usize,
    /// Foreground color usage.
    pub usage: Usage,
}

/// A background and everything drawn on it.
#[derive(Debug, Eq, PartialEq)]
pub struct Surface {
    /// Surface name (sidebar, card, etc.).
    pub name: String,
    /// Background color index. The color must be opaque.
    pub background: usize,
    /// Foreground pairings.
    pub foregrounds: Vec<Pairing>,
    /// Overlays.
    pub overlays: Vec<Overlay>,
}

/// Color scheme themes, by what they style.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct Themes {
    /// Code editor theme.
    pub code: Option<CodeTheme>,
    /// Terminal theme.
    pub terminal: Option<TerminalTheme>,
    /// UI theme.
    pub ui: Option<UiTheme>,
}

/// Code editor theme.
// TODO: Define code editor colors.
#[derive(Debug, Eq, PartialEq)]
pub struct CodeTheme {}

/// Terminal theme.
///
/// The default, selected, and cursor text count as normal-size text. The 16 color palette is
/// reported, but never falls short of an accessibility claim.
#[derive(Debug, Eq, PartialEq)]
pub struct TerminalTheme {
    /// Terminal background color. The color must be opaque.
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

/// UI theme.
#[derive(Debug, Eq, PartialEq)]
pub struct UiTheme {
    /// Primary surface.
    pub primary: Surface,
    /// Secondary surfaces, such as sidebars and cards.
    pub secondary: Vec<Surface>,
    /// Surfaces for controls that do something.
    pub actions: ActionSurfaces,
    /// Surfaces for messages that report something.
    pub statuses: StatusSurfaces,
}

/// Surfaces for controls that the user activates, such as buttons.
///
/// Focus rings and other state indicators are not surfaces, see [`Overlay::Ui`].
#[derive(Debug, Default, Eq, PartialEq)]
pub struct ActionSurfaces {
    /// Main action, such as a save button.
    pub primary: Option<Surface>,
    /// Destructive action, such as a delete button.
    ///
    /// For a message about something that failed, see [`StatusSurfaces::error`].
    pub danger: Option<Surface>,
}

/// Surfaces that tell the user about a state or result, such as alerts and badges.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct StatusSurfaces {
    /// Something failed, such as a failed request message.
    ///
    /// For a control that does something destructive, see [`ActionSurfaces::danger`].
    pub error: Option<Surface>,
    /// Neutral information.
    pub info: Option<Surface>,
    /// Something succeeded.
    pub success: Option<Surface>,
    /// Something may need attention, but has not failed.
    pub warning: Option<Surface>,
}

/* ********************************************************************************************** *
 *                                        Implementations                                         *
 * ********************************************************************************************** */

impl Overlay {
    fn color_indices(&self, indices: &mut Vec<usize>) {
        match self {
            Self::Background {
                color,
                foregrounds,
                overlays,
            } => {
                indices.push(*color);
                indices.extend(
                    foregrounds
                        .iter()
                        .flatten()
                        .map(|pairing| pairing.foreground),
                );
                for overlay in overlays {
                    overlay.color_indices(indices);
                }
            }
            Self::Ui { color } => indices.push(*color),
        }
    }
}

impl Surface {
    fn color_indices(&self, indices: &mut Vec<usize>) {
        indices.push(self.background);
        indices.extend(self.foregrounds.iter().map(|pairing| pairing.foreground));
        for overlay in &self.overlays {
            overlay.color_indices(indices);
        }
    }
}

impl Themes {
    /// Whether there are no themes of any kind.
    pub(super) const fn is_empty(&self) -> bool {
        self.code.is_none() && self.terminal.is_none() && self.ui.is_none()
    }

    /// Every color index the themes refer to, including duplicates.
    pub(super) fn color_indices(&self) -> Vec<usize> {
        let mut indices = Vec::new();

        if let Some(terminal) = &self.terminal {
            terminal.color_indices(&mut indices);
        }
        for surface in self.surfaces() {
            surface.color_indices(&mut indices);
        }

        indices
    }

    /// Every UI surface.
    pub(super) fn surfaces(&self) -> Vec<&Surface> {
        self.ui.as_ref().map_or_default(UiTheme::surfaces)
    }
}

// Destructured without `..` so that a new field cannot be left out of validation.
impl TerminalTheme {
    fn color_indices(&self, indices: &mut Vec<usize>) {
        let Self {
            background,
            cursor_background,
            cursor_foreground,
            foreground,
            palette,
            selection_background,
            selection_foreground,
        } = self;

        indices.extend([*background, *foreground]);
        indices.extend(palette);
        indices.extend(
            [
                cursor_background,
                cursor_foreground,
                selection_background,
                selection_foreground,
            ]
            .into_iter()
            .flatten(),
        );
    }
}

// Destructured without `..` so that a new surface cannot be left out of validation.
impl UiTheme {
    /// Every surface.
    pub(super) fn surfaces(&self) -> Vec<&Surface> {
        let Self {
            primary,
            secondary,
            actions:
                ActionSurfaces {
                    primary: primary_action,
                    danger,
                },
            statuses:
                StatusSurfaces {
                    error,
                    info,
                    success,
                    warning,
                },
        } = self;

        let optional = [primary_action, danger, error, info, success, warning];
        std::iter::once(primary)
            .chain(secondary)
            .chain(optional.into_iter().flatten())
            .collect()
    }
}
