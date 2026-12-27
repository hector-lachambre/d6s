//! A rectangular solid described by the centre of its top face and its model dimensions.
use crate::geometry::Point;
use crate::svg::{Canvas, num};
use crate::theme::Theme;

#[derive(Clone, Copy)]
pub struct Solid {
    pub center: Point,
    pub width: f64,
    pub depth: f64,
    pub thickness: f64,
}
impl Solid {
    /// Fractions along the two ground axes, then a vertical drop.
    pub fn at(self, x: f64, y: f64, down: f64) -> Point {
        let (x, y) = ((x - 0.5) * self.width, (y - 0.5) * self.depth);
        Point::new(self.center.x + x - y, self.center.y + (x + y) * 0.5 + down)
    }
    pub fn panel(self, x: f64, y: f64, w: f64, h: f64) -> String {
        polygon(&[self.at(x, y, 0.0), self.at(x + w, y, 0.0), self.at(x + w, y + h, 0.0), self.at(x, y + h, 0.0)])
    }
    pub fn draw(self, c: &mut Canvas, t: &Theme, focus: bool) {
        let near = self.at(1.0, 1.0, 0.0);
        let bottom = self.at(1.0, 1.0, self.thickness);
        let pen = if focus { &t.accent } else { &t.outline };
        for (x, y, fill) in [(0.0, 1.0, &t.shape), (1.0, 0.0, &t.frame)] {
            let face = polygon(&[self.at(x, y, 0.0), near, bottom, self.at(x, y, self.thickness)]);
            c.path(&face, fill, Some((pen, 1.6)));
            if focus {
                c.veil(&face, (&t.accent, 0.5), None, "");
            }
        }
        c.path(&self.panel(0.0, 0.0, 1.0, 1.0), if focus { &t.accent } else { &t.surface }, Some((pen, 1.8)));
    }
}

fn polygon(corners: &[Point]) -> String {
    let path = corners.iter().map(|p| format!("{} {}", num(p.x), num(p.y))).collect::<Vec<_>>().join("L");
    format!("M{path}Z")
}
