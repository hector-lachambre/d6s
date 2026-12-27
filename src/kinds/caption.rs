//! Measured node text and optional icon, shared by fixed layouts.
use crate::geometry::Point;
use crate::model::Node;
use crate::svg::{Anchor, Canvas};
use crate::text::{Fonts, LABEL, NAME};

pub struct Caption<'a> {
    icon: Option<&'a str>,
    title: Vec<String>,
    details: Vec<String>,
    pub width: f64,
    pub height: f64,
}

impl<'a> Caption<'a> {
    pub fn new(node: &'a Node, f: &Fonts, limit: f64) -> Self {
        let title = f.wrap(&node.title, NAME, limit);
        let details = f.wrap(node.description.as_deref().unwrap_or(""), LABEL, limit);
        let icon = node.icon.as_deref();
        let width = f.widest(&title, NAME).max(f.widest(&details, LABEL)) + if icon.is_some() { 46.0 } else { 0.0 };
        let height = title.len() as f64 * NAME.line_height
            + details.len() as f64 * LABEL.line_height
            + if details.is_empty() { 0.0 } else { 6.0 };
        Self { icon, title, details, width, height: height.max(32.0) }
    }

    pub fn draw(&self, c: &mut Canvas, center: Point, active: bool) {
        let t = c.theme;
        let (ink, sub) = if active { (&t.on_accent, &t.on_accent_secondary) } else { (&t.ink, &t.secondary) };
        let (x, anchor) = if let Some(icon) = self.icon {
            let left = center.x - self.width / 2.0;
            c.icon(icon, Point::new(left + 16.0, center.y), 32.0, if active { ink } else { &t.symbol });
            (left + 46.0, Anchor::Start)
        } else {
            (center.x, Anchor::Middle)
        };
        let y = center.y - self.height / 2.0 + 22.0;
        let next = c.lines(&self.title, Point::new(x, y), NAME, ink, anchor);
        c.lines(&self.details, Point::new(x, next + 3.0), LABEL, sub, anchor);
    }
}
