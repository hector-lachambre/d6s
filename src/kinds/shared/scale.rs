//! Linear scales shared by the Cartesian charts.
use crate::drawing::geometry::{Point, Rect};
use crate::drawing::svg::{Anchor, Canvas};
use crate::drawing::text::LABEL;
use crate::model::Diagram;
use crate::quantity::Quantity;

pub struct Scale {
    pub ticks: Vec<String>,
    maximum: f64,
}

impl Scale {
    pub fn new(diagram: &Diagram, maximum: Quantity) -> Self {
        let steps = maximum.ticks();
        let ticks = steps.iter().map(|&v| diagram.written(v)).collect();
        Self { ticks, maximum: steps.last().unwrap().value() }
    }

    pub fn fraction(&self, value: Quantity) -> f64 {
        value.value() / self.maximum
    }

    pub fn grid(&self, canvas: &mut Canvas, area: Rect) {
        let theme = canvas.theme;
        for (i, label) in self.ticks.iter().enumerate() {
            let y = area.bottom() - area.height * i as f64 / (self.ticks.len() - 1) as f64;
            canvas.text(label, Point::new(area.x - 22.0, y + 6.0), LABEL, &theme.secondary, Anchor::End);
            canvas.gap(
                Point::new(area.x, y),
                Point::new(area.right(), y),
                if i == 0 { &theme.outline } else { &theme.frame },
                1.5,
            );
        }
    }
}
