//! Group boundary connections by platform interface, with protocol labels above each wire.
use super::{
    Kind,
    boards::{self, Record},
};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::Diagram;
use crate::svg::{Anchor, Canvas, Link, MARGIN};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

pub static KIND: Kind = Kind {
    name: "architecture",
    help: "Sources and consumers connected to platform interfaces by protocol",
    page: include_str!("../../docs/views/integration.md"),
    grammar: Grammar {
        options: &[super::architecture::VIEW, SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[
            own("source", "source scanner", "An input system", &[], |b, s| boards::record(b, s, "source", &[])),
            own("interface", "interface storage", "A platform interface", &[DESCRIPTION, HIGHLIGHT], |b, s| {
                boards::record(b, s, "interface", &[])
            }),
            own("consumer", "consumer reader", "An output application", &[], |b, s| {
                boards::record(b, s, "consumer", &[])
            }),
        ]],
        check: |d| rows(d).map(|_| ()),
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};
struct Row<'a> {
    interface: &'a Record,
    sides: [Vec<(&'a Record, &'a str)>; 2],
}
fn rows(d: &Diagram) -> Result<Vec<Row<'_>>> {
    let mut rows: Vec<_> = boards::named(d, "interface")
        .into_iter()
        .map(|interface| Row { interface, sides: Default::default() })
        .collect();
    if rows.is_empty() {
        return Err(Diagnostic::new("the platform needs an interface").help("declare an `interface`"));
    }
    let mut used = vec![false; d.nodes.len()];
    for boards::Assignment { from, to, label, span } in boards::assignments(d)? {
        let (center, item, side) = match (from.word, to.word) {
            ("source", "interface") => (to, from, 0),
            ("interface", "consumer") => (from, to, 1),
            _ => {
                return Err(Diagnostic::at(span, "expected an interface connection")
                    .help("link source to interface, or interface to consumer"));
            }
        };
        used[from.id] = true;
        used[to.id] = true;
        rows.iter_mut().find(|r| r.interface.id == center.id).unwrap().sides[side].push((item, label));
    }
    if let Some(i) = used.iter().position(|&u| !u) {
        return Err(Diagnostic::at(d.nodes[i].span, "missing protocol connection")
            .help("connect this endpoint with a labelled arrow"));
    }
    Ok(rows)
}
fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let rows = rows(d)?;
    let headers = d.language.words().integration;
    let mut side = f.width(headers[0], NAME).max(f.width(headers[2], NAME)).max(150.0);
    let mut core = f.width(headers[1], NAME);
    let mut wire = 92.0_f64;
    for r in &d.records {
        let n = &d.nodes[r.id];
        if r.word == "interface" {
            core = core.max(f.width(&n.title, NAME)).max(f.width(n.description.as_deref().unwrap_or(""), LABEL));
        } else {
            side = side.max(f.width(&n.title, NAME));
        }
    }
    for e in d.edges() {
        wire = wire.max(f.width(e.label.as_deref().unwrap(), LABEL));
    }
    side += 46.0;
    core += 56.0;
    wire += 60.0;
    let mut c = Canvas::new(t, f);
    let inputs = rows.iter().any(|r| !r.sides[0].is_empty());
    let outputs = rows.iter().any(|r| !r.sides[1].is_empty());
    let content = core + (side + wire) * f64::from(u8::from(inputs) + u8::from(outputs));
    let (width, top) = c.header(d, content);
    let left = (width - content) / 2.0 + if inputs { side + wire } else { 0.0 };
    let center = left + core / 2.0;
    for (s, x) in headers.iter().zip([
        inputs.then_some(left - wire - side / 2.0),
        Some(center),
        outputs.then_some(left + core + wire + side / 2.0),
    ]) {
        if let Some(x) = x {
            c.text(s, Point::new(x, top + 22.0), NAME, &t.ink, Anchor::Middle);
        }
    }
    let body = rows.iter().map(|r| r.sides[0].len().max(r.sides[1].len()) as f64 * 100.0 + 18.0).sum::<f64>() - 18.0;
    c.rect(Rect::new(left - 14.0, top + 40.0, core + 28.0, body + 28.0), 15.0, t.group(0), Some((&t.frame, 1.5)));
    let mut y = top + 54.0;
    for row in rows {
        let n = &d.nodes[row.interface.id];
        let h = row.sides[0].len().max(row.sides[1].len()) as f64 * 100.0;
        let (fill, ink, sub) = if n.highlighted {
            (&t.accent, &t.on_accent, &t.on_accent_secondary)
        } else {
            (&t.shape, &t.ink, &t.secondary)
        };
        c.rect(Rect::new(left, y, core, h), 10.0, fill, None);
        let mid = y + h / 2.0;
        let baseline = if n.description.is_some() { mid - 6.0 } else { mid + 8.0 };
        c.text(&n.title, Point::new(center, baseline), NAME, ink, Anchor::Middle);
        if let Some(text) = &n.description {
            c.text(text, Point::new(center, mid + 23.0), LABEL, sub, Anchor::Middle);
        }
        for (j, items) in row.sides.iter().enumerate() {
            let x = if j == 0 { left - wire - side } else { left + core + wire };
            let start = if j == 0 { x + side } else { left + core };
            for (i, (r, protocol)) in items.iter().enumerate() {
                let at = mid + (i as f64 + 0.5 - items.len() as f64 / 2.0) * 100.0;
                c.rect(Rect::new(x, at - 38.0, side, 76.0), 9.0, &t.surface, Some((&t.outline, 1.8)));
                c.text(&d.nodes[r.id].title, Point::new(x + side / 2.0, at + 8.0), NAME, &t.ink, Anchor::Middle);
                c.text(protocol, Point::new(start + wire / 2.0, at - 8.0), LABEL, &t.secondary, Anchor::Middle);
                c.link(&Link::angular(
                    &[Point::new(start, at + 8.0), Point::new(start + wire, at + 8.0)],
                    0.0,
                    false,
                    false,
                ));
            }
        }
        y += h + 18.0;
    }
    Ok(c.finish(d, Size { width, height: y - 4.0 + MARGIN }))
}
