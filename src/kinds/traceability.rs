//! A trace may skip stages. Draw a connector only between adjacent records.
use super::{Kind, boards};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::Diagram;
use crate::source::Choice;
use crate::svg::{Anchor, Canvas, MARGIN};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;
use std::collections::BTreeMap;

pub(super) const VIEW: Choice<'static> =
    Choice::one_of("view", &["requirements"], "Select a specialised view of this diagram");

pub static KIND: Kind = Kind {
    views: &[("requirements", &super::requirement_traceability::KIND)],
    name: "traceability",
    help: "Linked records across stages, with missing links shown explicitly",
    page: include_str!("../../docs/kinds/traceability.md"),
    grammar: Grammar {
        options: &[VIEW, SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[
            own("stage", "stage source { ... }", "One column of related records", &[], |b, s| {
                boards::column(b, s, "stage", &["item"], &[])
            }),
            own("item", "item feed", "An identifiable record in a stage", &[], |b, s| {
                boards::record(b, s, "item", &[])
            }),
            own("trace", "trace sales [items: feed, report]", "One path through the declared stages", TRACE, |b, s| {
                boards::record(b, s, "trace", &["items"])
            }),
        ]],
        link: None,
        finish: |b| {
            boards::validate(b, "stage", "item")?;
            paths(&b.diagram).map(|_| ()).map_err(|mut error| {
                error.span.get_or_insert(b.header);
                error
            })
        },
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

const TRACE: &[Choice] =
    &[HIGHLIGHT, Choice::names("items", "feed, report", "Records in stage order, omitting missing stages")];

struct Path {
    id: usize,
    cells: Vec<Option<usize>>,
}

fn paths(d: &Diagram) -> Result<Vec<Path>> {
    let stages = boards::named(d, "stage");
    if stages.len() < 2 {
        return Err(Diagnostic::new("traceability needs at least two stages").help("give each stage its own block"));
    }
    let mut items = BTreeMap::new();
    for (i, stage) in stages.iter().enumerate() {
        for item in boards::children(d, stage) {
            items.insert(d.nodes[item.id].name.as_str(), (i, item.id));
        }
    }
    let mut paths = Vec::new();
    let mut used = vec![false; d.nodes.len()];
    for trace in boards::named(d, "trace") {
        let mut cells = vec![None; stages.len()];
        let mut next = 0;
        for (name, span) in trace.options.names("items", TRACE) {
            let Some(&(i, id)) = items.get(name.as_str()) else {
                return Err(
                    Diagnostic::at(span, format!("unknown trace item `{name}`")).help("declare an item inside a stage")
                );
            };
            if i < next {
                return Err(Diagnostic::at(span, "expected one item per stage in stage order")
                    .help("omit a missing stage or use a separate trace for an alternative"));
            }
            next = i + 1;
            used[id] = true;
            cells[i] = Some(id);
        }
        paths.push(Path { id: trace.id, cells });
    }
    if paths.is_empty() {
        return Err(Diagnostic::new("there are no traces").help("write `trace sales [items: feed, report]`"));
    }
    if let Some(r) = boards::named(d, "item").into_iter().find(|r| !used[r.id]) {
        return Err(Diagnostic::at(d.nodes[r.id].span, "unreferenced trace item")
            .help("include the item in a trace or remove it"));
    }
    Ok(paths)
}

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let stages = boards::named(d, "stage");
    let paths = paths(d)?;
    let labels: Vec<_> = d.nodes.iter().map(|n| f.wrap(&n.title, NAME, 182.0)).collect();
    let gap = d.language.words().missing;
    let mut col = f.width(gap, LABEL).max(134.0);
    for r in &d.records {
        if r.word != "trace" {
            col = col.max(f.widest(&labels[r.id], NAME));
            if r.word == "item" {
                col = col.max(f.width(&d.nodes[r.id].name, LABEL));
            }
        }
    }
    col += 42.0;
    let gutter = paths.iter().map(|p| f.widest(&labels[p.id], NAME)).fold(112.0, f64::max) + 42.0;
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, gutter + (col + 48.0) * stages.len() as f64 - 48.0);
    let step = (width - 2.0 * MARGIN - gutter + 48.0) / stages.len() as f64;
    let left = |i: usize| MARGIN + gutter + i as f64 * step;
    let mut y = top + stages.iter().map(|r| labels[r.id].len()).max().unwrap() as f64 * NAME.line_height + 20.0;
    for (i, stage) in stages.iter().enumerate() {
        let l = &labels[stage.id];
        c.lines(
            l,
            Point::new(left(i), y - 20.0 - (l.len() - 1) as f64 * NAME.line_height),
            NAME,
            &t.secondary,
            Anchor::Start,
        );
    }
    for path in paths {
        let name = &labels[path.id];
        let h = path
            .cells
            .iter()
            .flatten()
            .map(|id| labels[*id].len() as f64 * NAME.line_height + 68.0)
            .fold(name.len() as f64 * NAME.line_height + 36.0, f64::max);
        let active = d.nodes[path.id].highlighted;
        let ink = if active { &t.accent } else { &t.ink };
        let mid = y + h / 2.0;
        c.lines(
            name,
            Point::new(MARGIN, mid + 8.0 - (name.len() - 1) as f64 * NAME.line_height / 2.0),
            NAME,
            ink,
            Anchor::Start,
        );
        for (i, cell) in path.cells.iter().enumerate() {
            let x = left(i);
            let area = Rect::new(x, y, step - 48.0, h);
            if let Some(id) = cell {
                if i > 0 && path.cells[i - 1].is_some() {
                    c.link_in(
                        &crate::svg::Link::angular(&[Point::new(x - 48.0, mid), Point::new(x, mid)], 0.0, false, false),
                        ink,
                        2.0,
                    );
                }
                c.rect(
                    area,
                    9.0,
                    if active { &t.shape } else { &t.surface },
                    Some((if active { ink } else { &t.frame }, 1.6)),
                );
                let node = &d.nodes[*id];
                let lines = &labels[*id];
                let show_id = !node.name.replace('-', " ").eq_ignore_ascii_case(&node.title)
                    && !node.name.eq_ignore_ascii_case(&node.title);
                let top = if show_id {
                    c.text(
                        &node.name,
                        Point::new(x + 19.0, y + 31.0),
                        LABEL,
                        if active { ink } else { &t.secondary },
                        Anchor::Start,
                    );
                    y + 64.0
                } else {
                    mid + 8.0 - (lines.len() - 1) as f64 * NAME.line_height / 2.0
                };
                c.lines(lines, Point::new(x + 19.0, top), NAME, &t.ink, Anchor::Start);
            } else {
                c.text(gap, Point::new(area.center().x, mid + 6.0), LABEL, &t.secondary, Anchor::Middle);
            }
        }
        y += h + 20.0;
    }
    Ok(c.finish(d, Size { width, height: y + MARGIN - 20.0 }))
}
