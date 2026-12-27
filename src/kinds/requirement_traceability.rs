//! Keep IDs visible and leave gaps in coverage explicit.
use super::{
    Kind,
    boards::{self, Record},
};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::Diagram;
use crate::source::Choice;
use crate::svg::{Anchor, Canvas, MARGIN};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

pub static KIND: Kind = Kind {
    name: "traceability",
    help: "Requirements, their sources, design elements and verification evidence",
    page: include_str!("../../docs/views/requirements.md"),
    grammar: Grammar {
        options: &[super::traceability::VIEW, SUBTITLE, LANGUAGE, THEME],
        keywords: &[&[
            own("source", "source policy", "A cited document or stakeholder", &[], |b, s| {
                boards::record(b, s, "source", &[])
            }),
            own("design", "design seat", "An element satisfying a requirement", &[], |b, s| {
                boards::record(b, s, "design", &[])
            }),
            own("test", "test retry", "Verification evidence", &[], |b, s| boards::record(b, s, "test", &[])),
            own(
                "requirement",
                "requirement r01 [source: policy]",
                "A requirement and its trace links",
                &[
                    Choice::name("source", "policy", "A declared source"),
                    Choice::name("design", "seat", "A design element"),
                    Choice::name("test", "retry", "A verification test"),
                ],
                |b, s| boards::record(b, s, "requirement", &["source"]),
            ),
        ]],
        link: None,
        check: |d| rows(d).map(|_| ()),
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};
fn rows(d: &Diagram) -> Result<Vec<[Option<&Record>; 4]>> {
    let mut rows = Vec::new();
    for r in boards::named(d, "requirement") {
        let get = |key| boards::reference(d, r, key, key);
        rows.push([get("source")?, Some(r), get("design")?, get("test")?]);
    }
    if rows.is_empty() {
        return Err(Diagnostic::new("there are no requirements").help("add a requirement with a source"));
    }
    let mut used = vec![false; d.nodes.len()];
    for entry in rows.iter().flatten().flatten() {
        used[entry.id] = true;
    }
    if let Some(i) = used.iter().position(|&used| !used) {
        return Err(Diagnostic::at(d.nodes[i].span, "unreferenced trace item")
            .help("link this item to a requirement or remove it"));
    }
    Ok(rows)
}
fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let captions = d.language.words().trace;
    let rows = rows(d)?;
    let mut widths = [196.0, 282.0, 202.0, 202.0];
    let mut data = Vec::new();
    for row in rows {
        let mut cells = Vec::new();
        for (i, r) in row.iter().enumerate() {
            let (id, lines) = if let Some(r) = r {
                let node = &d.nodes[r.id];
                (node.name.as_str(), f.wrap(&node.title, LABEL, if i == 1 { 282.0 } else { 196.0 }))
            } else {
                ("", vec![captions[i + 2].to_owned()])
            };
            widths[i] = f.width(captions[i], NAME).max(widths[i]).max(f.width(id, NAME)).max(f.widest(&lines, LABEL));
            cells.push((id, lines));
        }
        data.push(cells);
    }
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, widths.iter().sum::<f64>() + 176.0);
    let x = |i: usize| MARGIN + 22.0 + widths[..i].iter().sum::<f64>() + 44.0 * i as f64;
    c.rect(Rect::new(MARGIN, top, width - 2.0 * MARGIN, 66.0), 9.0, &t.shape, None);
    for (i, title) in captions[..4].iter().enumerate() {
        c.text(title, Point::new(x(i), top + 41.0), NAME, &t.ink, Anchor::Start);
    }
    let mut y = top + 66.0;
    for (j, row) in data.iter().enumerate() {
        if j > 0 {
            c.gap(Point::new(MARGIN, y), Point::new(width - MARGIN, y), &t.frame, 1.5);
        }
        let h = row.iter().map(|(_, l)| l.len()).max().unwrap() as f64 * LABEL.line_height + 78.0;
        for (i, (id, lines)) in row.iter().enumerate() {
            if id.is_empty() {
                c.rect(
                    Rect::new(x(i) - 10.0, y + h / 2.0 - 20.0, f.width(&lines[0], LABEL) + 20.0, 40.0),
                    7.0,
                    t.group(0),
                    Some((&t.frame, 1.5)),
                );
                c.text(&lines[0], Point::new(x(i), y + h / 2.0 + 6.0), LABEL, &t.secondary, Anchor::Start);
            } else {
                c.text(id, Point::new(x(i), y + 39.0), NAME, if i == 1 { &t.accent } else { &t.ink }, Anchor::Start);
                c.lines(lines, Point::new(x(i), y + 69.0), LABEL, &t.secondary, Anchor::Start);
            }
        }
        y += h;
    }
    Ok(c.finish(d, Size { width, height: y + MARGIN - 12.0 }))
}
