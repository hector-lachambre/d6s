//! Each task occupies one cell of a stage-by-owner grid. Links carry a declared format.
use super::{Kind, boards};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::{Diagram, Endpoint};
use crate::source::Choice;
use crate::svg::{Anchor, Canvas, Link, MARGIN};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;
use std::collections::BTreeMap;

pub static KIND: Kind = Kind {
    name: "data-flow",
    help: "Data transformations by owner and stage, with named input and output formats",
    page: include_str!("../../docs/kinds/data-flow.md"),
    grammar: Grammar {
        options: &[SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[
            own("lane", "lane analyst", "Owner of a row", &[], |b, s| boards::record(b, s, "lane", &[])),
            own("stage", "stage ingest { ... }", "One column of work", &[], |b, s| {
                boards::column(b, s, "stage", &["task"], &[])
            }),
            own(
                "task",
                "task clean [lane: analyst, tool: \"SQL\", output: \"Table\"]",
                "A transformation in a stage",
                &[
                    Choice::name("lane", "analyst", "Lane containing this task"),
                    Choice::text("tool", "Tool or service"),
                    Choice::text("input", "Input format"),
                    Choice::text("output", "Output format"),
                    HIGHLIGHT,
                ],
                |b, s| boards::record(b, s, "task", &["lane", "tool"]),
            ),
        ]],
        finish: |b| boards::validate(b, "stage", "task"),
        check: |d| grid(d).map(|_| ()),
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

fn grid(d: &Diagram) -> Result<BTreeMap<usize, (usize, usize)>> {
    let lanes = boards::named(d, "lane");
    let mut tasks = BTreeMap::new();
    for (col, stage) in boards::named(d, "stage").iter().enumerate() {
        let mut occupied = vec![false; lanes.len()];
        for task in boards::children(d, stage) {
            let owner = boards::reference(d, task, "lane", "lane")?.unwrap();
            let row = lanes.iter().position(|r| r.id == owner.id).unwrap();
            let span = d.nodes[task.id].span;
            if occupied[row] {
                return Err(Diagnostic::at(span, "two tasks occupy the same cell").help("choose another lane or stage"));
            }
            occupied[row] = true;
            if task.text("input").trim().is_empty() && task.text("output").trim().is_empty() {
                return Err(Diagnostic::at(span, "a task needs an input or output").help("declare the data format"));
            }
            tasks.insert(task.id, (col, row));
        }
        if !occupied.iter().any(|&v| v) {
            return Err(
                Diagnostic::at(d.nodes[stage.id].span, "a stage needs a task").help("add a task in a named lane")
            );
        }
    }
    let mut seen = std::collections::BTreeSet::new();
    for edge in d.edges() {
        let (Endpoint::Node(a), Endpoint::Node(b)) = (edge.from, edge.to) else { unreachable!() };
        let Some((&(x, y), &(u, v))) = tasks.get(&a).zip(tasks.get(&b)) else {
            return Err(Diagnostic::at(edge.span, "link tasks directly").help("replace each endpoint with a task"));
        };
        if edge.both_ways
            || edge.dashed
            || edge.label.is_some()
            || u < x
            || x.abs_diff(u) + y.abs_diff(v) != 1
            || !seen.insert((a.min(b), a.max(b)))
        {
            return Err(Diagnostic::at(edge.span, "use one forward or vertical transfer between neighbouring cells")
                .help("link adjacent tasks with `a -> b`"));
        }
        let output = d.records[a].text("output");
        if output.trim().is_empty() || output.trim() != d.records[b].text("input").trim() {
            return Err(Diagnostic::at(edge.span, "the output and input formats must match")
                .help("use the same label for the two ends of the transfer"));
        }
    }
    Ok(tasks)
}
fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let cells = grid(d)?;
    let lanes = boards::named(d, "lane");
    let stages = boards::named(d, "stage");
    let mut card = 190.0_f64;
    let mut details = BTreeMap::new();
    for &id in cells.keys() {
        let r = &d.records[id];
        let input = r.text("input");
        let output = r.text("output");
        let formats = match (input.trim(), output.trim()) {
            ("", out) => format!("→ {out}"),
            (src, "") => format!("{src} →"),
            (src, out) => format!("{src} → {out}"),
        };
        card = card
            .max(f.width(&d.nodes[id].title, NAME) + 38.0)
            .max(f.width(&r.text("tool"), LABEL) + 38.0)
            .max(f.width(&formats, LABEL) + 46.0);
        details.insert(id, formats);
    }
    for stage in &stages {
        card = card.max(f.width(&d.nodes[stage.id].title, NAME) + 38.0);
    }
    let gutter = lanes.iter().map(|l| f.width(&d.nodes[l.id].title, NAME)).fold(94.0, f64::max) + 40.0;
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, gutter + (card + 62.0) * stages.len() as f64);
    let pitch = (width - 2.0 * MARGIN - gutter) / stages.len() as f64;
    let x = |i: usize| MARGIN + gutter + pitch * (i as f64 + 0.5);
    let y = |j: usize| top + 154.0 + j as f64 * 184.0;
    for (i, s) in stages.iter().enumerate() {
        c.text(&d.nodes[s.id].title, Point::new(x(i), top + 38.0), NAME, &t.ink, Anchor::Middle);
    }
    for (i, lane) in lanes.iter().enumerate() {
        c.rect(Rect::new(MARGIN, y(i) - 87.0, width - 2.0 * MARGIN, 174.0), 9.0, t.group(i % 2), None);
        c.text(&d.nodes[lane.id].title, Point::new(MARGIN + 20.0, y(i) + 8.0), NAME, &t.ink, Anchor::Start);
    }
    let center = |id| {
        let (col, row) = cells[&id];
        Point::new(x(col), y(row))
    };
    for (&id, formats) in &details {
        let r = &d.records[id];
        let n = &d.nodes[id];
        let p = center(id);
        let (bg, ink, sub) = if n.highlighted {
            (&t.accent, &t.on_accent, &t.on_accent_secondary)
        } else {
            (&t.surface, &t.ink, &t.secondary)
        };
        c.rect(Rect::centered(p, card, 128.0), 10.0, bg, Some((&t.outline, 1.5)));
        c.text(&n.title, Point::new(p.x, p.y - 27.0), NAME, ink, Anchor::Middle);
        c.text(&r.text("tool"), Point::new(p.x, p.y + 2.0), LABEL, sub, Anchor::Middle);
        let tag = Rect::centered(Point::new(p.x, p.y + 36.0), f.width(formats, LABEL) + 28.0, 34.0);
        c.rect(tag, 6.0, if n.highlighted { &t.on_accent } else { &t.shape }, None);
        c.text(
            formats,
            Point::new(p.x, p.y + 42.0),
            LABEL,
            if n.highlighted { &t.accent } else { ink },
            Anchor::Middle,
        );
    }
    for e in d.edges() {
        let (Endpoint::Node(i), Endpoint::Node(j)) = (e.from, e.to) else { unreachable!() };
        let (a, b) = (center(i), center(j));
        let dx = if b.x > a.x { card / 2.0 } else { 0.0 };
        let dy = if a.y == b.y { 0.0 } else { 64.0 * (b.y - a.y).signum() };
        c.link(&Link::angular(&[Point::new(a.x + dx, a.y + dy), Point::new(b.x - dx, b.y - dy)], 0.0, false, false));
    }
    Ok(c.finish(d, Size { width, height: y(lanes.len() - 1) + 87.0 + MARGIN }))
}
