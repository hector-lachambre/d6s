//! Free-form labels in a row by column matrix. Each directed link supplies one cell.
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
    Choice::one_of("view", &["access"], "Select a specialised view of this diagram");

pub static KIND: Kind = Kind {
    views: &[("access", &super::dp_security_matrix::KIND)],
    name: "matrix",
    help: "Relationships between rows and columns, including responsibilities and compatibility",
    page: include_str!("../../docs/kinds/matrix.md"),
    grammar: Grammar {
        options: &[VIEW, SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[
            own("column", "column release", "A column heading", &[HIGHLIGHT], |b, s| {
                boards::record(b, s, "column", &[])
            }),
            own("row", "row tests", "A row heading", &[], |b, s| boards::record(b, s, "row", &[])),
        ]],
        finish: |b| {
            for axis in ["row", "column"] {
                if boards::named(&b.diagram, axis).is_empty() {
                    return Err(Diagnostic::at(b.header, format!("a matrix needs a {axis}"))
                        .help("declare both axes before assigning cells"));
                }
            }
            Ok(())
        },
        check: |d| assignments(d).map(|_| ()),
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

fn assignments(d: &Diagram) -> Result<BTreeMap<(usize, usize), &str>> {
    let mut cells = BTreeMap::new();
    for a in boards::assignments(d)? {
        if a.from.word != "row" || a.to.word != "column" {
            return Err(
                Diagnostic::at(a.span, "a cell connects a row to a column").help("write `tests -> release \"Owner\"`")
            );
        }
        cells.insert((a.from.id, a.to.id), a.label);
    }
    Ok(cells)
}

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let rows = boards::named(d, "row");
    let cols = boards::named(d, "column");
    let cells = assignments(d)?;
    let heads: Vec<_> = cols.iter().map(|r| f.wrap(&d.nodes[r.id].title, NAME, 162.0)).collect();
    let names: Vec<_> = rows.iter().map(|r| f.wrap(&d.nodes[r.id].title, NAME, 218.0)).collect();
    let labels: BTreeMap<_, _> = cells.into_iter().map(|(key, value)| (key, f.wrap(value, LABEL, 168.0))).collect();
    let gutter = names.iter().map(|l| f.widest(l, NAME)).fold(140.0, f64::max) + 40.0;
    let col = heads
        .iter()
        .map(|l| f.widest(l, NAME))
        .chain(labels.values().map(|l| f.widest(l, LABEL)))
        .fold(124.0, f64::max)
        + 42.0;
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, gutter + col * cols.len() as f64);
    let step = (width - 2.0 * MARGIN - gutter) / cols.len() as f64;
    let x = |i: usize| MARGIN + gutter + step * (i as f64 + 0.5);
    let head_h = heads.iter().map(Vec::len).max().unwrap() as f64 * NAME.line_height + 34.0;
    let mut y = top + head_h;
    for (j, name) in heads.iter().enumerate() {
        let active = d.nodes[cols[j].id].highlighted;
        let ink = if active { &t.accent } else { &t.ink };
        c.lines(
            name,
            Point::new(x(j), y - 23.0 - (name.len() - 1) as f64 * NAME.line_height),
            NAME,
            ink,
            Anchor::Middle,
        );
        if active {
            c.gap(Point::new(x(j) - step / 2.0 + 4.0, y - 6.0), Point::new(x(j) + step / 2.0 - 4.0, y - 6.0), ink, 3.0);
        }
    }
    for (i, row) in rows.iter().enumerate() {
        let name = &names[i];
        let h = cols
            .iter()
            .filter_map(|col| labels.get(&(row.id, col.id)))
            .map(|l| l.len() as f64 * LABEL.line_height)
            .fold(name.len() as f64 * NAME.line_height, f64::max)
            + 38.0;
        let mid = y + h / 2.0;
        c.lines(
            name,
            Point::new(MARGIN, mid + 8.0 - (name.len() - 1) as f64 * NAME.line_height / 2.0),
            NAME,
            &t.ink,
            Anchor::Start,
        );
        for (j, col) in cols.iter().enumerate() {
            let area = Rect::new(x(j) - step / 2.0 + 4.0, y + 4.0, step - 8.0, h - 8.0);
            if let Some(lines) = labels.get(&(row.id, col.id)) {
                let (bg, ink) =
                    if d.nodes[col.id].highlighted { (&t.accent, &t.on_accent) } else { (&t.shape, &t.ink) };
                c.rect(area, 7.0, bg, None);
                c.lines(
                    lines,
                    Point::new(x(j), mid + 6.0 - (lines.len() - 1) as f64 * LABEL.line_height / 2.0),
                    LABEL,
                    ink,
                    Anchor::Middle,
                );
            } else {
                c.rect(area, 7.0, &t.canvas, Some((&t.frame, 1.4)));
                c.gap(Point::new(x(j) - 9.0, mid), Point::new(x(j) + 9.0, mid), &t.secondary, 2.0);
            }
        }
        y += h;
    }
    Ok(c.finish(d, Size { width, height: y + MARGIN }))
}
