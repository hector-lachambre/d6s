//! Measured node text and optional icon, shared by fixed layouts.
use crate::drawing::geometry::Point;
use crate::drawing::svg::{Anchor, Canvas};
use crate::drawing::text::{Fonts, LABEL, NAME};
use crate::model::{Diagram, Node};

pub struct Caption<'a> {
    icon: Option<&'a str>,
    title: Vec<String>,
    details: Vec<String>,
    pub width: f64,
    pub height: f64,
}

const ICON_SIZE: f64 = 32.0;
/// Between the left of an icon and the text.
const ICON_SPACE: f64 = 46.0;

impl<'a> Caption<'a> {
    /// Measures the texts of every element of a diagram.
    pub fn all(diagram: &'a Diagram, fonts: &Fonts, limit: f64) -> Vec<Self> {
        diagram.nodes.iter().map(|node| Self::new(node, fonts, limit)).collect()
    }

    pub fn new(node: &'a Node, fonts: &Fonts, limit: f64) -> Self {
        let title = fonts.wrap(&node.title, NAME, limit);
        let details = fonts.wrap(node.description.as_deref().unwrap_or(""), LABEL, limit);
        let icon = node.icon.as_deref();
        let text = fonts.widest(&title, NAME).max(fonts.widest(&details, LABEL));
        let width = text + if icon.is_some() { ICON_SPACE } else { 0.0 };
        let height = title.len() as f64 * NAME.line_height
            + details.len() as f64 * LABEL.line_height
            + if details.is_empty() { 0.0 } else { 6.0 };
        Self { icon, title, details, width, height: height.max(ICON_SIZE) }
    }

    pub fn draw(&self, canvas: &mut Canvas, center: Point, highlighted: bool) {
        let theme = canvas.theme;
        let (ink, secondary, symbol) = if highlighted {
            (&theme.on_accent, &theme.on_accent_secondary, &theme.on_accent)
        } else {
            (&theme.ink, &theme.secondary, &theme.symbol)
        };
        let (x, anchor) = if let Some(icon) = self.icon {
            let left = center.x - self.width / 2.0;
            canvas.icon(icon, Point::new(left + ICON_SIZE / 2.0, center.y), ICON_SIZE, symbol);
            (left + ICON_SPACE, Anchor::Start)
        } else {
            (center.x, Anchor::Middle)
        };
        let y = center.y - self.height / 2.0 + 22.0;
        let next = canvas.lines(&self.title, Point::new(x, y), NAME, ink, anchor);
        canvas.lines(&self.details, Point::new(x, next + 3.0), LABEL, secondary, anchor);
    }
}
