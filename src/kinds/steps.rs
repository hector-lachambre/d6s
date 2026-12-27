//! A linear workflow in link order, independent of declaration order.
use super::View;
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::model::{Diagram, Edge, Endpoint, Node, Role};
use crate::svg::{Anchor, Canvas, Link, MARGIN};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

pub static VIEW: View = View {
    check: |d| {
        if let Some(g) = d.groups.first() {
            return Err(Diagnostic::at(g.span, "the steps view has no groups").help("omit the view to keep the groups"));
        }
        sequence(d).map(|_| ())
    },
    ..View::new("steps", include_str!("../../docs/views/steps.md"), render)
};

pub(super) struct Step<'a> {
    pub node: &'a Node,
    pub next: Option<&'a Edge>,
}

pub(super) fn sequence(d: &Diagram) -> Result<Vec<Step<'_>>> {
    let error = || {
        Diagnostic::new("this view needs one continuous sequence")
            .help("connect the steps with one-way arrows or omit the view to keep branches and cycles")
    };
    if let Some(node) = d.nodes.iter().find(|n| !matches!(n.role, Role::Step | Role::Event)) {
        return Err(
            Diagnostic::at(node.span, "this view follows steps and events").help("omit the view to keep other shapes")
        );
    }
    let mut next = vec![None; d.nodes.len()];
    let mut incoming = vec![false; d.nodes.len()];
    for edge in d.edges() {
        let (Endpoint::Node(a), Endpoint::Node(b)) = (edge.from, edge.to) else { return Err(error()) };
        if edge.both_ways || incoming[b] || next[a].is_some() {
            return Err(Diagnostic { span: Some(edge.span), ..error() });
        }
        incoming[b] = true;
        next[a] = Some((b, edge));
    }
    let mut current = incoming.iter().position(|&linked| !linked).ok_or_else(error)?;
    let mut steps = Vec::new();
    // With at most one incoming edge, the path from a root can never revisit a node.
    loop {
        steps.push(Step { node: &d.nodes[current], next: next[current].map(|(_, edge)| edge) });
        let Some((id, _)) = next[current] else {
            break;
        };
        current = id;
    }
    if steps.len() != d.nodes.len() {
        return Err(error());
    }
    Ok(steps)
}

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let steps = sequence(d)?;
    let mut col = 164.0_f64;
    let mut c = Canvas::new(t, f);
    let lines: Vec<_> = steps
        .iter()
        .map(|s| {
            let n = s.node;
            let title = f.wrap(&n.title, NAME, 208.0);
            let details = f.wrap(n.description.as_deref().unwrap_or(""), LABEL, 188.0);
            col = col.max(f.widest(&title, NAME)).max(f.widest(&details, LABEL));
            if let Some(label) = s.next.and_then(|e| e.label.as_deref()) {
                col = col.max(f.width(label, LABEL) + 64.0);
            }
            (title, details)
        })
        .collect();
    let count = steps.len();
    let icons = steps.iter().any(|s| s.node.icon.is_some());
    let (width, top) = c.header(d, (col + 42.0) * count as f64);
    let x = |i: usize| MARGIN + (i as f64 + 0.5) * (width - 2.0 * MARGIN) / count as f64;
    let diameter = |i: usize| {
        let minimum = if steps[i].node.highlighted { 68.0_f64 } else { 58.0_f64 };
        minimum.max(f.width(&format!("{:02}", i + 1), NAME) + 22.0)
    };
    let y = top + if icons { 116.0 } else { 38.0 };
    let mut bottom = y;
    for (i, step) in steps.iter().enumerate() {
        let n = step.node;
        let (bg, fg) = if n.highlighted { (&t.accent, &t.on_accent) } else { (&t.shape, &t.ink) };
        if let Some(icon) = &n.icon {
            c.icon(icon, Point::new(x(i), top + 30.0), 52.0, if n.highlighted { &t.accent } else { &t.symbol });
        }
        if let Some(edge) = step.next {
            c.link(&Link::angular(
                &[Point::new(x(i) + diameter(i) / 2.0, y), Point::new(x(i + 1) - diameter(i + 1) / 2.0, y)],
                0.0,
                edge.dashed,
                false,
            ));
            if let Some(text) = &edge.label {
                c.text(text, Point::new((x(i) + x(i + 1)) / 2.0, y - 12.0), LABEL, &t.secondary, Anchor::Middle);
            }
        }
        let diameter = diameter(i);
        c.ellipse(Rect::centered(Point::new(x(i), y), diameter, diameter), bg);
        c.text(&format!("{:02}", i + 1), Point::new(x(i), y + 8.0), NAME, fg, Anchor::Middle);
        let baseline = c.lines(&lines[i].0, Point::new(x(i), y + 79.0), NAME, &t.ink, Anchor::Middle);
        bottom =
            bottom.max(c.lines(&lines[i].1, Point::new(x(i), baseline + 7.0), LABEL, &t.secondary, Anchor::Middle));
    }
    Ok(c.finish(d, Size { width, height: bottom + MARGIN - 14.0 }))
}
