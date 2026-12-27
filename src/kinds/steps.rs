//! Numbered steps at equal intervals, with optional built-in icon and caption.
use super::{Kind, boards};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::Diagram;
use crate::svg::{Anchor, Canvas, MARGIN};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

pub static KIND: Kind = Kind {
    name: "flowchart",
    help: "A numbered sequence of steps with optional icons and descriptions",
    page: include_str!("../../docs/views/steps.md"),
    grammar: Grammar {
        options: &[super::flowchart::VIEW, SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[own(
            "step",
            "step edit [icon: file]",
            "A step in the sequence",
            &[HIGHLIGHT, DESCRIPTION, ICON],
            |b, s| boards::record(b, s, "step", &[]),
        )]],
        link: None,
        finish: |b| {
            if (3..=7).contains(&b.diagram.nodes.len()) {
                Ok(())
            } else {
                Err(Diagnostic::at(b.header, "a sequence needs three to seven steps").help("write one step per line"))
            }
        },
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};
fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let mut col = 164.0_f64;
    let mut c = Canvas::new(t, f);
    let lines: Vec<_> = d
        .nodes
        .iter()
        .map(|n| {
            let lines = f.wrap(n.description.as_deref().unwrap_or(""), LABEL, 188.0);
            col = col.max(f.widest(&lines, LABEL)).max(f.width(&n.title, NAME));
            lines
        })
        .collect();
    let count = d.nodes.len();
    let icons = d.nodes.iter().any(|n| n.icon.is_some());
    let (width, top) = c.header(d, (col + 42.0) * count as f64);
    let x = |i: usize| MARGIN + (i as f64 + 0.5) * (width - 2.0 * MARGIN) / count as f64;
    let y = top + if icons { 116.0 } else { 38.0 };
    c.gap(Point::new(x(0), y), Point::new(x(count - 1), y), &t.outline, 2.4);
    let mut bottom = y;
    for (i, n) in d.nodes.iter().enumerate() {
        let (bg, fg) = if n.highlighted { (&t.accent, &t.on_accent) } else { (&t.shape, &t.ink) };
        if let Some(icon) = &n.icon {
            c.icon(icon, Point::new(x(i), top + 30.0), 52.0, if n.highlighted { &t.accent } else { &t.symbol });
        }
        let center = Point::new(x(i), y);
        c.ellipse(Rect::centered(center, 78.0, 78.0), &t.canvas);
        let diameter = if n.highlighted { 68.0 } else { 58.0 };
        c.ellipse(Rect::centered(center, diameter, diameter), bg);
        c.text(&format!("{:02}", i + 1), Point::new(x(i), y + 8.0), NAME, fg, Anchor::Middle);
        c.text(&n.title, Point::new(x(i), y + 79.0), NAME, &t.ink, Anchor::Middle);
        bottom = bottom.max(c.lines(&lines[i], Point::new(x(i), y + 114.0), LABEL, &t.secondary, Anchor::Middle));
    }
    Ok(c.finish(d, Size { width, height: bottom + MARGIN - 14.0 }))
}
