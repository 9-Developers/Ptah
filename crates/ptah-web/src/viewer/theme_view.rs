//! View of a contrast report, grouped by what the foregrounds are drawn on.

use ptah::{
    colorscheme::{
        Color, Location, Measurement, Oklch, Report, Rgb, TerminalPart, TextSize, Usage,
        VariantReport,
    },
    contrast::Contrast,
};

/* ********************************************************************************************** *
 *                                             Types                                              *
 * ********************************************************************************************** */

/// Color scheme.
pub struct SchemeView<'a> {
    pub name: &'a str,
    pub variants: Vec<VariantView<'a>>,
}

/// One palette of a color scheme.
pub struct VariantView<'a> {
    pub name: Option<&'a str>,
    /// One panel for each backdrop, in report order, so the primary surface is first.
    pub panels: Vec<PanelView<'a>>,
}

/// A backdrop and everything measured against it.
pub struct PanelView<'a> {
    /// Where the backdrop is used, and the colors it is made of.
    pub title: String,
    /// Backdrop color, after blending overlays.
    pub rgb: &'a Rgb,
    pub oklch: Oklch,
    /// Color for the panel's own text: the first foreground measured on it.
    pub text: &'a Rgb,
    pub rows: Vec<RowView<'a>>,
}

/// One foreground on a backdrop.
pub struct RowView<'a> {
    pub name: &'a str,
    pub usage: String,
    pub rgb: &'a Rgb,
    pub oklch: &'a Oklch,
    pub contrast: &'a Contrast,
}

/* ********************************************************************************************** *
 *                                        Implementations                                         *
 * ********************************************************************************************** */

impl<'a> SchemeView<'a> {
    pub fn new(name: &'a str, report: &'a Report<'a>) -> Self {
        Self {
            name,
            variants: report.variants.iter().map(VariantView::from).collect(),
        }
    }
}

impl<'a> From<&'a VariantReport<'a>> for VariantView<'a> {
    fn from(VariantReport { name, measurements }: &'a VariantReport<'a>) -> Self {
        let mut groups: Vec<(&Measurement<'_>, Vec<&Measurement<'_>>)> = Vec::new();

        // Measurements on the same backdrop are not always next to each other: a UI overlay can
        // come after a background overlay, and the terminal palette comes after the cursor.
        for measurement in measurements {
            match groups
                .iter_mut()
                .find(|(first, _)| same_backdrop(first, measurement))
            {
                Some((_, group)) => group.push(measurement),
                None => groups.push((measurement, vec![measurement])),
            }
        }

        Self {
            name: *name,
            panels: groups
                .into_iter()
                .map(|(first, group)| PanelView::new(first, &group))
                .collect(),
        }
    }
}

impl<'a> PanelView<'a> {
    fn new(first: &'a Measurement<'a>, measurements: &[&'a Measurement<'a>]) -> Self {
        Self {
            title: title(first),
            rgb: &first.backdrop,
            oklch: Oklch::from(&first.backdrop),
            text: first.foreground.rgb(),
            rows: measurements
                .iter()
                .map(|measurement| RowView::from(*measurement))
                .collect(),
        }
    }
}

impl<'a> From<&'a Measurement<'a>> for RowView<'a> {
    fn from(measurement: &'a Measurement<'a>) -> Self {
        Self {
            name: measurement.foreground.name(),
            usage: usage(measurement),
            rgb: measurement.foreground.rgb(),
            oklch: measurement.foreground.oklch(),
            contrast: &measurement.contrast,
        }
    }
}

/* ********************************************************************************************** *
 *                                       Private functions                                        *
 * ********************************************************************************************** */

fn same_backdrop(a: &Measurement<'_>, b: &Measurement<'_>) -> bool {
    panel_location(a.location) == panel_location(b.location)
        && a.background == b.background
        && a.overlays == b.overlays
}

/// The terminal palette is drawn on the same background as the default text.
const fn panel_location(location: Location<'_>) -> Location<'_> {
    match location {
        Location::Terminal(TerminalPart::Palette(_)) => Location::Terminal(TerminalPart::Text),
        location => location,
    }
}

/// For example, "Sidebar: Mantle + Hover".
fn title(measurement: &Measurement<'_>) -> String {
    let location = match measurement.location {
        Location::Surface(name) => name,
        Location::Terminal(TerminalPart::Text | TerminalPart::Palette(_)) => "Terminal",
        Location::Terminal(TerminalPart::Selection) => "Terminal selection",
        Location::Terminal(TerminalPart::Cursor) => "Terminal cursor",
    };
    let colors = std::iter::once(measurement.background)
        .chain(measurement.overlays.iter().copied())
        .map(Color::name)
        .collect::<Vec<_>>()
        .join(" + ");

    format!("{location}: {colors}")
}

fn usage(measurement: &Measurement<'_>) -> String {
    if let Location::Terminal(TerminalPart::Palette(index)) = measurement.location {
        return format!("Palette color {index}");
    }

    String::from(match measurement.usage {
        Usage::Exempt => "No contrast requirement",
        Usage::Ui => "UI element",
        Usage::Text {
            size: TextSize::Large,
            ..
        } => "Large text",
        Usage::Text {
            size: TextSize::Normal,
            ..
        } => "Normal text",
    })
}
