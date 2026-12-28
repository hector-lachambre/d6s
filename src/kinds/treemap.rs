//! A squarified treemap. Label placement never changes the area assigned to a value.

use super::Kind;
use super::shared::chart;
use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, MARGIN};
use crate::drawing::text::{Fonts, LABEL, NAME, Style, TITLE};
use crate::drawing::theme::Theme;
use crate::language::grammar::Grammar;
use crate::model::{Diagram, Node};
use crate::quantity::Quantity;

pub static KIND: Kind = Kind {
    name: "treemap",
    help: "Parts of a total as rectangles with proportional areas",
    page: include_str!("../../docs/kinds/treemap.md"),
    grammar: Grammar {
        aliases: &["treemapchart"],
        check: |diagram| {
            if let Some(id) = chart::values(diagram).iter().position(|v| v.is_zero()) {
                return Err(Diagnostic::at(diagram.nodes[id].span, "a zero value has no area")
                    .help("remove the item, or use a `bar` chart to show zeroes"));
            }
            Ok(())
        },
        ..chart::GRAMMAR
    },
    render: Some(render),
    ..Kind::GRAPH
};

/// Weights are positive and in descending order. Grow a strip while the worst aspect ratio improves.
fn partition(weights: &[f64], mut room: Rect) -> Vec<Rect> {
    let mut remaining = vec![0.0; weights.len() + 1];
    for i in (0..weights.len()).rev() {
        remaining[i] = remaining[i + 1] + weights[i];
    }
    let mut result = Vec::with_capacity(weights.len());
    while result.len() < weights.len() {
        let start = result.len();
        let vertical = room.width >= room.height;
        let short = room.width.min(room.height);
        let long = room.width.max(room.height);
        if short <= 0.0 {
            result.resize(weights.len(), Rect::default());
            break;
        }
        let scale = long / remaining[start];
        let mut sum = 0.0;
        let mut worst = f64::INFINITY;
        let mut end = start;
        for &weight in &weights[start..] {
            let trial = sum + weight;
            let thickness = scale * trial;
            let ratio = (thickness * trial / (short * weight)).max(short * weights[start] / (trial * thickness));
            if ratio > worst {
                break;
            }
            sum = trial;
            worst = ratio;
            end += 1;
        }
        let thickness = (sum * scale).min(long);
        let mut at = 0.0;
        for &weight in &weights[start..end] {
            let length = short * weight / sum;
            result.push(if vertical {
                Rect::new(room.x, room.y + at, thickness, length)
            } else {
                Rect::new(room.x + at, room.y, length, thickness)
            });
            at += length;
        }
        if vertical {
            room.x += thickness;
            room.width -= thickness;
        } else {
            room.y += thickness;
            room.height -= thickness;
        }
    }
    result
}

const PLOT_HEIGHT: f64 = 520.0;
const NARROWEST_PLOT: f64 = 1024.0;
/// Between a cell and its texts.
const PADDING: f64 = 20.0;
/// Under it, a cell is not drawn.
const SMALLEST: f64 = 0.01;
const SEPARATOR: f64 = 4.0;

/// A quantity as it is written in its cell.
struct Item<'a> {
    node: &'a Node,
    /// From the largest one.
    rank: usize,
    amount: String,
    share: String,
}

impl Item<'_> {
    fn label(&self) -> String {
        format!("{} · {}", self.amount, self.share)
    }
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let mut items: Vec<_> = diagram.nodes.iter().zip(chart::values(diagram)).collect();
    items.sort_by_key(|&(_, value)| std::cmp::Reverse(value));
    let weights: Vec<_> = items.iter().map(|(_, value)| value.value()).collect();
    let total: Quantity = chart::values(diagram).iter().copied().sum();
    let items: Vec<_> = (items.into_iter().enumerate())
        .map(|(rank, (node, &value))| Item {
            node,
            rank,
            amount: diagram.written(value),
            share: value.percentage(total, diagram.language.words()),
        })
        .collect();
    let names = items.iter().map(|item| fonts.widest(&fonts.wrap(&item.node.title, NAME, 360.0), NAME));
    let labels = items.iter().map(|item| fonts.width(&item.label(), LABEL)).fold(0.0, f64::max);
    let content = (names.fold(0.0, f64::max) + labels + 144.0).max(NARROWEST_PLOT);

    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, content);
    let plot = Rect::new(MARGIN, top, width - 2.0 * MARGIN, PLOT_HEIGHT);
    let mut bottom = plot.bottom();
    for (item, cell) in items.iter().zip(partition(&weights, plot)) {
        if !item.draw(&mut canvas, cell) {
            bottom = item.draw_below(&mut canvas, plot, bottom);
        }
    }
    Ok(canvas.finish(diagram, Size { width, height: bottom + MARGIN }))
}

impl Item<'_> {
    /// Draws the cell, and whether its texts fit in it. A cell too small for them has its rank instead.
    fn draw(&self, canvas: &mut Canvas, cell: Rect) -> bool {
        let (theme, fonts) = (canvas.theme, canvas.fonts);
        let (fill, ink, detail) = if self.node.highlighted {
            (theme.accent.as_str(), &theme.on_accent, &theme.on_accent_secondary)
        } else {
            (theme.group(3_usize.saturating_sub(self.rank / 3)), &theme.ink, &theme.secondary)
        };
        if cell.width >= SMALLEST && cell.height >= SMALLEST {
            let separator = SEPARATOR.min(cell.width / 4.0).min(cell.height / 4.0);
            canvas.rect(cell, 0.0, fill, Some((&theme.canvas, separator)));
        }
        let has_width = |width: f64| width + 2.0 * PADDING <= cell.width;
        let name = fonts.wrap(&self.node.title, NAME, cell.width - 2.0 * PADDING);
        let space = cell.height - name.len() as f64 * NAME.line_height - 2.0 * PADDING;
        let figure = self.figure(cell, space, fonts);
        let label = self.label();
        let has_label = space >= LABEL.line_height && has_width(fonts.width(&label, LABEL));
        if !has_width(fonts.widest(&name, NAME)) || (figure.is_none() && !has_label) {
            let rank = (self.rank + 1).to_string();
            if cell.width >= fonts.width(&rank, LABEL) + 12.0 && cell.height >= 32.0 {
                let Point { x, y } = cell.center();
                canvas.text(&rank, Point::new(x, y + LABEL.drop()), LABEL, ink, Anchor::Middle);
            }
            return false;
        }
        let x = cell.x + PADDING;
        let next = canvas.lines(&name, Point::new(x, cell.y + 40.0), NAME, ink, Anchor::Start);
        let detail_at = Point::new(x, next + 2.0);
        if let Some(style) = figure {
            canvas.text(&self.amount, detail_at, LABEL, detail, Anchor::Start);
            canvas.text(&self.share, Point::new(x, cell.bottom() - 24.0), style, ink, Anchor::Start);
        } else {
            canvas.text(&label, detail_at, LABEL, detail, Anchor::Start);
        }
        true
    }

    /// The largest figures for the share, when there is room for it apart from the amount.
    fn figure(&self, cell: Rect, space: f64, fonts: &Fonts) -> Option<Style> {
        [chart::FIGURE, TITLE, NAME].into_iter().find(|&style| {
            let width = fonts.width(&self.share, style).max(fonts.width(&self.amount, LABEL));
            space >= LABEL.line_height + 2.0 * style.line_height
                && cell.width >= 4.5 * style.size
                && width + 2.0 * PADDING <= cell.width
        })
    }

    /// Draws the texts under the plot, after the previous ones, and returns their bottom.
    fn draw_below(&self, canvas: &mut Canvas, plot: Rect, bottom: f64) -> f64 {
        let (theme, fonts) = (canvas.theme, canvas.fonts);
        let ink = if self.node.highlighted { &theme.accent } else { &theme.ink };
        let label = self.label();
        let y = bottom + 42.0;
        canvas.text(&(self.rank + 1).to_string(), Point::new(plot.x, y), LABEL, ink, Anchor::Start);
        let name = fonts.wrap(&self.node.title, NAME, plot.width - 144.0 - fonts.width(&label, LABEL));
        let next = canvas.lines(&name, Point::new(plot.x + 80.0, y), NAME, ink, Anchor::Start);
        canvas.text(&label, Point::new(plot.right(), y), LABEL, &theme.secondary, Anchor::End);
        next - 12.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn areas_are_proportional_and_do_not_overlap() {
        for count in 1..=64 {
            let weights: Vec<_> = (1..=count).rev().map(|i| f64::from(i * i)).collect();
            let total: f64 = weights.iter().sum();
            let cells = partition(&weights, Rect::new(0.0, 0.0, 1000.0, 500.0));
            assert_eq!(cells.len(), count as usize);
            for (i, c) in cells.iter().enumerate() {
                assert!((c.width * c.height / 500000.0 - weights[i] / total).abs() < 1e-10);
                assert!(c.x >= 0.0 && c.y >= 0.0 && c.right() <= 1000.00001 && c.bottom() <= 500.00001);
                for other in &cells[..i] {
                    assert!(
                        c.x.max(other.x) + 1e-8 >= c.right().min(other.right())
                            || c.y.max(other.y) + 1e-8 >= c.bottom().min(other.bottom())
                    );
                }
            }
        }
    }
}
