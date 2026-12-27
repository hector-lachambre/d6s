//! Each step occupies one column in the lane of its owner.
use super::{View, caption::Caption, steps::sequence};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::model::Diagram;
use crate::svg::{Anchor, Canvas, Link, MARGIN};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

pub static VIEW: View = View {
    check: |d| {
        if !d.phases.is_empty() {
            return Err(
                Diagnostic::new("the process view has no phase boundaries").help("omit the view to keep the phases")
            );
        }
        sequence(d).map(|_| ())
    },
    ..View::new("process", include_str!("../../docs/views/process.md"), render)
};

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let steps = sequence(d)?;
    let labels: Vec<_> = steps.iter().map(|s| Caption::new(s.node, f, 168.0)).collect();
    let gutter = d.groups.iter().map(|l| f.width(&l.title, NAME)).fold(108.0, f64::max) + 52.0;
    let card = labels.iter().map(|l| l.width).fold(100.0, f64::max) + 36.0;
    let h = labels.iter().map(|l| l.height).fold(38.0, f64::max) + 36.0;
    let arrow_label = |edge: &crate::model::Edge| edge.label.as_deref().map_or(0.0, |s| f.width(s, LABEL) + 38.0);
    let gap = d.edges().map(arrow_label).fold(58.0, f64::max);
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, gutter + (card + gap) * steps.len() as f64);
    let pitch = (width - 2.0 * MARGIN - gutter) / steps.len() as f64;
    let x = |i: usize| MARGIN + gutter + pitch * (i as f64 + 0.5);
    let stripe = h + 54.0;
    let y = |j: usize| top + 54.0 + (j as f64 + 0.5) * stripe;
    for (i, lane) in d.groups.iter().enumerate() {
        c.rect(Rect::new(MARGIN, y(i) - stripe / 2.0, width - 2.0 * MARGIN, stripe - 8.0), 8.0, t.group(i % 2), None);
        let center = MARGIN + gutter / 2.0;
        if let Some(icon) = &lane.icon {
            c.icon(icon, Point::new(center, y(i) - 26.0), 32.0, &t.symbol);
        }
        c.text(
            &lane.title,
            Point::new(center, y(i) + if lane.icon.is_some() { 20.0 } else { 7.0 }),
            NAME,
            &t.ink,
            Anchor::Middle,
        );
    }
    for (i, s) in steps.iter().enumerate() {
        let p = Point::new(x(i), y(s.node.parent.unwrap()));
        let active = s.node.highlighted;
        let ink = if active { &t.accent } else { &t.secondary };
        c.text(&format!("{:02}", i + 1), Point::new(p.x, top + 26.0), NAME, ink, Anchor::Middle);
        c.rect(Rect::centered(p, card, h), 9.0, if active { &t.accent } else { &t.surface }, Some((&t.outline, 1.5)));
        labels[i].draw(&mut c, p, active);
        if let Some(edge) = s.next {
            let a = Point::new(p.x + card / 2.0, p.y);
            let b = Point::new(x(i + 1) - card / 2.0, y(steps[i + 1].node.parent.unwrap()));
            let mid = (a.x + b.x) / 2.0;
            let route = if a.y == b.y { vec![a, b] } else { vec![a, Point::new(mid, a.y), Point::new(mid, b.y), b] };
            c.link(&Link::angular(&route, 12.0, edge.dashed, false));
            if let Some(label) = &edge.label {
                c.text(label, Point::new(mid, a.y.min(b.y) - 14.0), LABEL, &t.ink, Anchor::Middle);
            }
        }
    }
    Ok(c.finish(d, Size { width, height: top + 54.0 + d.groups.len() as f64 * stripe + MARGIN - 8.0 }))
}
