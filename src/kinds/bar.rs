//! Horizontal bars on a common scale, starting at zero.

use super::Kind;
use super::shared::chart;
use crate::diagnostic::Result;
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, MARGIN};
use crate::drawing::text::{Fonts, NAME};
use crate::drawing::theme::Theme;
use crate::language::grammar::Grammar;
use crate::model::Diagram;

pub static KIND: Kind = Kind {
    name: "bar",
    help: "Quantities compared on a common scale",
    page: include_str!("../../docs/kinds/bar.md"),
    grammar: Grammar { aliases: &["barchart", "bars"], ..chart::GRAMMAR },
    render: Some(render),
    ..Kind::GRAPH
};

const GAP: f64 = 32.0;
const HEIGHT: f64 = 24.0;

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let rows = chart::Row::all(diagram, fonts);
    let maximum = rows.iter().map(|row| row.value.value()).fold(0.0, f64::max);
    let labels: Vec<_> = rows.iter().map(|row| diagram.written(row.value)).collect();
    let names = rows.iter().map(|row| fonts.widest(&row.name, NAME)).fold(0.0, f64::max);
    let numbers = fonts.widest(&labels, NAME);
    let reserved = names + numbers + 2.0 * GAP;
    let mut canvas = Canvas::new(theme, fonts);
    let (width, mut top) = canvas.header(diagram, (reserved + 480.0).max(880.0));
    let start = MARGIN + names + GAP;
    let length = width - 2.0 * MARGIN - reserved;
    for (row, label) in rows.iter().zip(labels) {
        let height = row.height() - 8.0;
        let y = top + height / 2.0;
        row.label(&mut canvas, Point::new(MARGIN, y));
        let bar = |w: f64, h: f64| Rect::new(start, y - h / 2.0, w, h);
        canvas.rect(bar(length, 6.0), 3.0, &theme.shape, None);
        if !row.value.is_zero() {
            let fill = if row.highlighted { &theme.accent } else { &theme.symbol };
            canvas.rect(bar(length * row.value.value() / maximum, HEIGHT), 4.0, fill, None);
        }
        let color = if row.highlighted { &theme.accent } else { &theme.ink };
        canvas.text(&label, Point::new(width - MARGIN, y + 8.0), NAME, color, Anchor::End);
        top += height;
    }
    Ok(canvas.finish(diagram, Size { width, height: top + MARGIN }))
}
