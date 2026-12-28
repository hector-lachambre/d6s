//! Group boundary connections by service, store or queue.
use super::{View, caption::Caption};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::model::{Diagram, Edge, Endpoint, NodeId, Role};
use crate::svg::{Anchor, Canvas, Link, MARGIN};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

pub static VIEW: View = View {
    aliases: &["dp-integration"],
    check: |d| rows(d).map(|_| ()),
    ..View::new("integration", include_str!("../../docs/views/integration.md"), render)
};

struct Row<'a> {
    center: NodeId,
    sides: [Vec<(NodeId, &'a Edge)>; 2],
}

fn rows(d: &Diagram) -> Result<Vec<Row<'_>>> {
    if let Some(g) = d.groups.first() {
        return Err(Diagnostic::at(g.span, "the integration view groups endpoints by interface")
            .help("omit the view to keep explicit groups"));
    }
    let inside = |id: NodeId| !matches!(d.nodes[id].role, Role::External | Role::Person);
    let mut rows: Vec<_> =
        (0..d.nodes.len()).filter(|&id| inside(id)).map(|center| Row { center, sides: Default::default() }).collect();
    let mut used = vec![false; d.nodes.len()];
    for edge in d.edges() {
        let (Endpoint::Node(a), Endpoint::Node(b)) = (edge.from, edge.to) else { unreachable!() };
        let (center, item, side) = match (inside(a), inside(b)) {
            (false, true) => (b, a, 0),
            (true, false) => (a, b, 1),
            _ => {
                return Err(Diagnostic::at(edge.span, "this link does not cross the system boundary")
                    .help("connect a person or external system to a service, store or queue, or omit the view"));
            }
        };
        used[a] = true;
        used[b] = true;
        rows.iter_mut().find(|r| r.center == center).unwrap().sides[side].push((item, edge));
    }
    if let Some(i) = used.iter().position(|&linked| !linked) {
        return Err(Diagnostic::at(d.nodes[i].span, "missing interface connection")
            .help("connect this endpoint or omit the view"));
    }
    Ok(rows)
}

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let rows = rows(d)?;
    let heads = d.language.words().integration;
    let labels: Vec<_> = d.nodes.iter().map(|n| Caption::new(n, f, 194.0)).collect();
    let mut side = f.width(heads[0], NAME).max(f.width(heads[2], NAME)).max(150.0);
    let mut core = f.width(heads[1], NAME);
    for row in &rows {
        core = core.max(labels[row.center].width);
        for &(id, _) in row.sides.iter().flatten() {
            side = side.max(labels[id].width);
        }
    }
    side += 44.0;
    core += 56.0;
    let protocol = |edge: &Edge| {
        let text = edge.label.as_deref().unwrap_or("");
        edge.number.map_or_else(|| text.to_owned(), |n| format!("{n} {text}"))
    };
    let wire = d.edges().map(|e| f.width(&protocol(e), LABEL)).fold(74.0, f64::max) + 50.0;
    let step = labels.iter().map(|l| l.height).fold(42.0, f64::max) + 60.0;
    let both = [0, 1].map(|i| rows.iter().any(|r| !r.sides[i].is_empty()));
    let content = core + (side + wire) * both.iter().filter(|&&b| b).count() as f64;
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, content);
    let left = (width - content) / 2.0 + if both[0] { side + wire } else { 0.0 };
    let center = left + core / 2.0;
    for (s, x) in heads.iter().zip([
        both[0].then_some(left - wire - side / 2.0),
        Some(center),
        both[1].then_some(left + core + wire + side / 2.0),
    ]) {
        if let Some(x) = x {
            c.text(s, Point::new(x, top + 22.0), NAME, &t.ink, Anchor::Middle);
        }
    }
    let height = |r: &Row| r.sides[0].len().max(r.sides[1].len()) as f64 * step;
    let body = rows.iter().map(|r| height(r) + 18.0).sum::<f64>() - 18.0;
    c.rect(Rect::new(left - 14.0, top + 40.0, core + 28.0, body + 28.0), 15.0, t.group(0), Some((&t.frame, 1.5)));
    let mut y = top + 54.0;
    for row in rows {
        let h = height(&row);
        let active = d.nodes[row.center].highlighted;
        let area = Rect::new(left, y, core, h);
        c.rect(area, 10.0, if active { &t.accent } else { &t.shape }, None);
        labels[row.center].draw(&mut c, area.center(), active);
        for (j, items) in row.sides.iter().enumerate() {
            let x = if j == 0 { left - wire - side } else { left + core + wire };
            let start = if j == 0 { x + side } else { left + core };
            for (i, &(id, e)) in items.iter().enumerate() {
                let at = y + h / 2.0 + (i as f64 + 0.5 - items.len() as f64 / 2.0) * step;
                let active = d.nodes[id].highlighted;
                let area = Rect::centered(Point::new(x + side / 2.0, at), side, step - 22.0);
                c.rect(area, 9.0, if active { &t.accent } else { &t.surface }, Some((&t.outline, 1.8)));
                labels[id].draw(&mut c, area.center(), active);
                let label = protocol(e);
                if !label.is_empty() {
                    c.text(&label, Point::new(start + wire / 2.0, at - 8.0), LABEL, &t.secondary, Anchor::Middle);
                }
                c.link(&Link::angular(
                    &[Point::new(start, at + 8.0), Point::new(start + wire, at + 8.0)],
                    0.0,
                    e.dashed,
                    e.both_ways,
                ));
            }
        }
        y += h + 18.0;
    }
    Ok(c.finish(d, Size { width, height: y - 4.0 + MARGIN }))
}
