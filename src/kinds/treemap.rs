//! A squarified treemap. Label placement never changes the area assigned to a value.

use super::{Kind, chart};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::Grammar;
use crate::model::Diagram;
use crate::quantity::Quantity;
use crate::svg::{Anchor, Canvas, MARGIN};
use crate::text::{Fonts, LABEL, NAME, TITLE};
use crate::theme::Theme;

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

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let mut order: Vec<_> = (0..diagram.nodes.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(chart::values(diagram)[i]));
    let weights: Vec<_> = order.iter().map(|&i| chart::values(diagram)[i].value()).collect();
    let total: Quantity = chart::values(diagram).iter().copied().sum();
    let labels: Vec<_> = order
        .iter()
        .map(|&i| {
            let value = chart::values(diagram)[i];
            format!("{} · {}", diagram.written(value), value.percentage(total, diagram.language.words()))
        })
        .collect();
    let longest =
        diagram.nodes.iter().map(|node| fonts.widest(&fonts.wrap(&node.title, NAME, 360.0), NAME)).fold(0.0, f64::max);
    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, (longest + fonts.widest(&labels, LABEL) + 144.0).max(1024.0));
    let plot = Rect::new(MARGIN, top, width - 2.0 * MARGIN, 520.0);
    let mut bottom = plot.bottom();
    for (rank, cell) in partition(&weights, plot).into_iter().enumerate() {
        let node = &diagram.nodes[order[rank]];
        let name = fonts.wrap(&node.title, NAME, cell.width - 40.0);
        let value = chart::values(diagram)[order[rank]];
        let amount = diagram.written(value);
        let share = value.percentage(total, diagram.language.words());
        let label = &labels[rank];
        let (fill, ink, detail) = if node.highlighted {
            (theme.accent.as_str(), &theme.on_accent, &theme.on_accent_secondary)
        } else {
            (theme.group(3usize.saturating_sub(rank / 3)), &theme.ink, &theme.secondary)
        };
        let space = cell.height - name.len() as f64 * NAME.line_height - 40.0;
        // Keep the percentage separate from the quantity when there is room for both.
        let figure = [chart::FIGURE, TITLE, NAME].into_iter().find(|style| {
            space >= LABEL.line_height + 2.0 * style.line_height
                && cell.width >= 4.5 * style.size
                && fonts.width(&share, *style).max(fonts.width(&amount, LABEL)) + 40.0 <= cell.width
        });
        let fits = fonts.widest(&name, NAME) + 40.0 <= cell.width
            && (figure.is_some() || (space >= LABEL.line_height && fonts.width(label, LABEL) + 40.0 <= cell.width));
        if cell.width >= 0.01 && cell.height >= 0.01 {
            let separator = 4.0_f64.min(cell.width / 4.0).min(cell.height / 4.0);
            canvas.rect(cell, 0.0, fill, Some((&theme.canvas, separator)));
        }
        if fits {
            let x = cell.x + 20.0;
            let next = canvas.lines(&name, Point::new(x, cell.y + 40.0), NAME, ink, Anchor::Start);
            if let Some(style) = figure {
                canvas.text(&amount, Point::new(x, next + 2.0), LABEL, detail, Anchor::Start);
                canvas.text(&share, Point::new(x, cell.bottom() - 24.0), style, ink, Anchor::Start);
            } else {
                canvas.text(label, Point::new(x, next + 2.0), LABEL, detail, Anchor::Start);
            }
        } else {
            let number = (rank + 1).to_string();
            if cell.width >= fonts.width(&number, LABEL) + 12.0 && cell.height >= 32.0 {
                canvas.text(&number, Point::new(cell.center().x, cell.center().y + 6.0), LABEL, ink, Anchor::Middle);
            }
            let color = if node.highlighted { &theme.accent } else { &theme.ink };
            let y = bottom + 42.0;
            canvas.text(&number, Point::new(MARGIN, y), LABEL, color, Anchor::Start);
            let name = fonts.wrap(&node.title, NAME, plot.width - 144.0 - fonts.width(label, LABEL));
            bottom = canvas.lines(&name, Point::new(MARGIN + 80.0, y), NAME, color, Anchor::Start) - 12.0;
            canvas.text(label, Point::new(plot.right(), y), LABEL, &theme.secondary, Anchor::End);
        }
    }
    Ok(canvas.finish(diagram, Size { width, height: bottom + MARGIN }))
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
