//! Theme view.

/* ********************************************************************************************** *
 *                                             Types                                              *
 * ********************************************************************************************** */

pub struct TemplateTheme<'a> {
    pub name: &'a str,
    pub variants: Vec<TemplateVariant<'a>>,
}

impl<'a> From<&'a UITheme> for TemplateTheme<'a> {
    fn from(UITheme { name, variants }: &'a UITheme) -> Self {
        Self {
            name,
            variants: variants.iter().map(TemplateVariant::from).collect(),
        }
    }
}

pub struct TemplateVariant<'a> {
    pub background: TemplateBackground<'a>,
    pub secondary_backgrounds: Vec<TemplateBackground<'a>>,
    pub element_colors: Vec<&'a Color>,
    pub foreground: &'a Color,
    pub foreground_colors: Vec<&'a Color>,
    pub name: &'a str,
}

pub struct TemplateBackground<'a> {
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
