//! A ring and a key in the same clockwise order, with an exact total in the middle.

use std::f64::consts::TAU;

use super::{Kind, chart};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::Grammar;
use crate::model::Diagram;
use crate::quantity::Quantity;
use crate::shapes::ceil8;
use crate::svg::{Anchor, Canvas, MARGIN, num};
use crate::text::{Fonts, NAME, TITLE};
use crate::theme::Theme;

pub static KIND: Kind = Kind {
    name: "donut",
    help: "Each quantity as a share of the total",
    page: include_str!("../../docs/kinds/donut.md"),
    grammar: Grammar {
        aliases: &["donutchart", "doughnut", "doughnutchart", "pie", "piechart"],
        check: |diagram| {
            if chart::values(diagram).iter().all(|value| value.is_zero()) {
                return Err(Diagnostic::at(diagram.nodes[0].span, "the total is zero")
                    .help("give at least one item a positive value, or use a `bar` chart"));
            }
            Ok(())
        },
        ..chart::GRAMMAR
    },
    render: Some(render),
    ..Kind::GRAPH
};

/// A sector in turns from twelve o'clock. Splitting each arc in two also works for a full circle.
struct Sector {
    start: f64,
    end: f64,
}

impl Sector {
    fn path(&self, center: Point, radius: f64, inner: f64) -> String {
        let point = |r: f64, turn: f64| {
            let (sin, cos) = (turn * TAU).sin_cos();
            format!("{} {}", num(center.x + r * sin), num(center.y - r * cos))
        };
        let middle = self.start.midpoint(self.end);
        let arc = |r: f64, direction: u8, end: f64| {
            let step = format!("A{0} {0} 0 0 {direction} ", num(r));
            format!("{step}{}{step}{}", point(r, middle), point(r, end))
        };
        format!(
            "M{}{}L{}{}Z",
            point(radius, self.start),
            arc(radius, 1, self.end),
            point(inner, self.end),
            arc(inner, 0, self.start)
        )
    }
}

const RING_WIDTH: f64 = 72.0;
const KEY_GAP: f64 = 72.0;
const MARK_SPACE: f64 = 52.0;
const COLUMN_GAP: f64 = 40.0;

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let words = diagram.language.words();
    let rows = chart::Row::all(diagram, fonts);
    let total: Quantity = chart::values(diagram).iter().copied().sum();
    let sum = total.write(words);
    let unit = diagram.unit.as_deref().unwrap_or(words.total);
    let labels: Vec<_> = rows.iter().map(|row| row.value.write(words)).collect();
    let shares: Vec<_> = rows.iter().map(|row| row.value.percentage(total, words)).collect();

    // Leave room for the corners of the text block inside the hole.
    let large = chart::FIGURE;
    let figure = if fonts.width(&sum, large) <= 184.0 { large } else { TITLE };
    let text_width = fonts.width(&sum, figure).max(fonts.width(unit, NAME));
    let inner = ceil8((text_width / 2.0).hypot(54.0) + 16.0).max(120.0);
    let radius = inner + RING_WIDTH;
    let names = rows.iter().map(|row| fonts.widest(&row.name, NAME)).fold(160.0, f64::max);
    let numbers = fonts.widest(&labels, NAME);
    let percent = fonts.widest(&shares, NAME);
    let key = MARK_SPACE + names + numbers + percent + 2.0 * COLUMN_GAP;
    let key_height = rows.iter().map(chart::Row::height).sum::<f64>();
    let height = key_height.max(2.0 * radius);
    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, 2.0 * radius + KEY_GAP + key);
    let center = Point::new(MARGIN + radius, top + height / 2.0);
    canvas.text(&sum, Point::new(center.x, center.y + 6.0), figure, &theme.ink, Anchor::Middle);
    canvas.text(unit, Point::new(center.x, center.y + 44.0), NAME, &theme.secondary, Anchor::Middle);

    let left = MARGIN + 2.0 * radius + KEY_GAP;
    let right = width - MARGIN;
    let mut palette = theme.shades().to_vec();
    palette.retain(|shade| !shade.eq_ignore_ascii_case(&theme.accent));
    let plain = rows.iter().filter(|row| !row.highlighted && !row.value.is_zero()).count();
    let mut rank = 0;
    let mut y = center.y - key_height / 2.0;
    let mut start = 0.0;
    for (i, row) in rows.iter().enumerate() {
        let middle = y + row.height() / 2.0;
        let mark = Point::new(left + 16.0, middle);
        let share = row.value.value() / total.value();
        let sector = Sector { start, end: start + share };
        let full = Sector { start: 0.0, end: 1.0 };
        canvas.path(&full.path(mark, 16.0, 8.0), &theme.shape, None);
        if !row.value.is_zero() {
            // Zeroes have no sector. When the palette repeats, the last sector must also differ from the first.
            let color = if row.highlighted {
                &theme.accent
            } else {
                let index = rank % palette.len();
                rank += 1;
                let wraps = rank == plain && plain > 1 && index == 0;
                &palette[if wraps { 1 } else { index }]
            };
            let title = format!("{}: {} ({})", diagram.nodes[i].title, labels[i], shares[i]);
            // Inset each side by at most two pixels. A wider neighbour must never paint over a thin sector.
            let inset = if row.value == total { 0.0 } else { (2.0 / (inner * TAU)).min(share / 8.0) };
            let visible = Sector { start: start + inset, end: sector.end - inset };
            canvas.explained(Some(&title), |canvas| {
                canvas.path(&visible.path(center, radius, inner), color, None);
            });
            canvas.path(&sector.path(mark, 16.0, 8.0), color, None);
        }
        row.label(&mut canvas, Point::new(left + MARK_SPACE, middle));
        let ink = if row.highlighted { &theme.accent } else { &theme.ink };
        canvas.text(
            &labels[i],
            Point::new(right - percent - COLUMN_GAP, middle + 8.0),
            NAME,
            &theme.secondary,
            Anchor::End,
        );
        canvas.text(&shares[i], Point::new(right, middle + 8.0), NAME, ink, Anchor::End);
        y += row.height();
        if i + 1 < rows.len() {
            canvas.rect(Rect::new(left, y, right - left, 1.0), 0.0, &theme.frame, None);
        }
        start = sector.end;
    }
    Ok(canvas.finish(diagram, Size { width, height: top + height + MARGIN }))
}
