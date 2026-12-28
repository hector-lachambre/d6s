//! A ring and a key in the same clockwise order, with an exact total in the middle.

use std::f64::consts::TAU;

use super::Kind;
use super::shared::chart;
use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::geometry::{Point, Rect, Size, ceil8};
use crate::drawing::svg::{Anchor, Canvas, MARGIN, num};
use crate::drawing::text::{Fonts, NAME, TITLE};
use crate::drawing::theme::Theme;
use crate::language::grammar::Grammar;
use crate::model::Diagram;
use crate::quantity::Quantity;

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
#[derive(Clone, Copy)]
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
const SMALLEST_HOLE: f64 = 120.0;
/// The widest total in the largest figures.
const WIDEST_FIGURE: f64 = 184.0;
const KEY_GAP: f64 = 72.0;
const NARROWEST_NAME: f64 = 160.0;
/// Room for the small ring beside a name.
const MARK_SPACE: f64 = 52.0;
const COLUMN_GAP: f64 = 40.0;

struct Ring {
    center: Point,
    radius: f64,
    inner: f64,
}

/// The names of the sectors, with their quantities and their shares.
struct Key {
    values: Vec<String>,
    shares: Vec<String>,
    /// Widths of the shares and of the whole key.
    share: f64,
    width: f64,
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let words = diagram.language.words();
    let rows = chart::Row::all(diagram, fonts);
    let total: Quantity = chart::values(diagram).iter().copied().sum();
    let sum = total.write(words);
    let unit = diagram.unit.as_deref().unwrap_or(words.total);
    let figure = if fonts.width(&sum, chart::FIGURE) <= WIDEST_FIGURE { chart::FIGURE } else { TITLE };
    // The corners of the total and of its unit stay inside the hole.
    let text = fonts.width(&sum, figure).max(fonts.width(unit, NAME));
    let inner = ceil8((text / 2.0).hypot(54.0) + 16.0).max(SMALLEST_HOLE);
    let radius = inner + RING_WIDTH;
    let key = Key::new(diagram, &rows, total, fonts);
    let key_height = rows.iter().map(chart::Row::height).sum::<f64>();
    let height = key_height.max(2.0 * radius);

    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, 2.0 * radius + KEY_GAP + key.width);
    let ring = Ring { center: Point::new(MARGIN + radius, top + height / 2.0), radius, inner };
    let Point { x, y } = ring.center;
    canvas.text(&sum, Point::new(x, y + 6.0), figure, &theme.ink, Anchor::Middle);
    canvas.text(unit, Point::new(x, y + 44.0), NAME, &theme.secondary, Anchor::Middle);

    let left = MARGIN + 2.0 * radius + KEY_GAP;
    let colors = colors(&rows, theme);
    let mut y = y - key_height / 2.0;
    let mut start = 0.0;
    for (i, row) in rows.iter().enumerate() {
        let middle = y + row.height() / 2.0;
        let sector = Sector { start, end: start + row.value.value() / total.value() };
        let mark = Ring { center: Point::new(left + 16.0, middle), radius: 16.0, inner: 8.0 };
        mark.draw(&mut canvas, &Sector { start: 0.0, end: 1.0 }, &theme.shape);
        // A zero has no sector.
        if !row.value.is_zero() {
            let title = format!("{}: {} ({})", diagram.nodes[i].title, key.values[i], key.shares[i]);
            let visible = if row.value == total { sector } else { ring.inset(&sector) };
            canvas.explained(Some(&title), |canvas| ring.draw(canvas, &visible, &colors[i]));
            mark.draw(&mut canvas, &sector, &colors[i]);
        }
        key.draw(&mut canvas, i, row, Rect::new(left, y, width - MARGIN - left, row.height()));
        y += row.height();
        if i + 1 < rows.len() {
            canvas.rect(Rect::new(left, y, width - MARGIN - left, 1.0), 0.0, &theme.frame, None);
        }
        start = sector.end;
    }
    Ok(canvas.finish(diagram, Size { width, height: top + height + MARGIN }))
}

/// The color of each sector: the accent for the highlighted ones, then the shades of the theme in turn.
fn colors(rows: &[chart::Row], theme: &Theme) -> Vec<String> {
    let mut shades = theme.shades().to_vec();
    shades.retain(|shade| !shade.eq_ignore_ascii_case(&theme.accent));
    let is_plain = |row: &&chart::Row| !row.highlighted && !row.value.is_zero();
    let count = rows.iter().filter(is_plain).count();
    let mut rank = 0;
    let color = |row: &chart::Row| {
        if !is_plain(&row) {
            return theme.accent.clone();
        }
        let shade = rank % shades.len();
        rank += 1;
        // When the shades start again, the last sector must also differ from the first one, its neighbour.
        let meets_first = rank == count && count > 1 && shade == 0;
        shades[if meets_first { 1 } else { shade }].clone()
    };
    rows.iter().map(color).collect()
}

impl Ring {
    fn draw(&self, canvas: &mut Canvas, sector: &Sector, color: &str) {
        canvas.path(&sector.path(self.center, self.radius, self.inner), color, None);
    }

    /// The sector with a gap of at most two pixels on each side. It stays on a thin one, which a neighbour would cover
    /// otherwise.
    fn inset(&self, sector: &Sector) -> Sector {
        let inset = (2.0 / (self.inner * TAU)).min((sector.end - sector.start) / 8.0);
        Sector { start: sector.start + inset, end: sector.end - inset }
    }
}

impl Key {
    fn new(diagram: &Diagram, rows: &[chart::Row], total: Quantity, fonts: &Fonts) -> Self {
        let words = diagram.language.words();
        let values: Vec<_> = rows.iter().map(|row| row.value.write(words)).collect();
        let shares: Vec<_> = rows.iter().map(|row| row.value.percentage(total, words)).collect();
        let names = rows.iter().map(|row| fonts.widest(&row.name, NAME)).fold(NARROWEST_NAME, f64::max);
        let share = fonts.widest(&shares, NAME);
        let width = MARK_SPACE + names + fonts.widest(&values, NAME) + share + 2.0 * COLUMN_GAP;
        Self { values, shares, share, width }
    }

    fn draw(&self, canvas: &mut Canvas, i: usize, row: &chart::Row, area: Rect) {
        let theme = canvas.theme;
        let (right, middle) = (area.right(), area.center().y);
        row.label(canvas, Point::new(area.x + MARK_SPACE, middle));
        let value = Point::new(right - self.share - COLUMN_GAP, middle + NAME.drop());
        canvas.text(&self.values[i], value, NAME, &theme.secondary, Anchor::End);
        let ink = if row.highlighted { &theme.accent } else { &theme.ink };
        canvas.text(&self.shares[i], Point::new(right, middle + NAME.drop()), NAME, ink, Anchor::End);
    }
}
