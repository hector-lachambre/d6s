//! Effective grants, indexed by component and role. Absent pairs have no access.
use super::{Kind, boards};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::Diagram;
use crate::svg::{Anchor, Canvas, MARGIN};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;
use std::collections::BTreeMap;

pub static KIND: Kind = Kind {
    name: "dp-security-matrix",
    help: "Access levels by role and platform component",
    page: include_str!("../../docs/kinds/dp-security-matrix.md"),
    grammar: Grammar {
        aliases: &["accessmatrix"],
        options: &[SUBTITLE, LANGUAGE, THEME],
        keywords: &[&[
            own("role", "role analysts", "One role per column", &[], |b, s| boards::record(b, s, "role", &[])),
            own("component", "component catalogue", "A protected component", &[], |b, s| {
                boards::record(b, s, "component", &[])
            }),
        ]],
        check: |d| grants(d).map(|_| ()),
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};
fn grants(d: &Diagram) -> Result<BTreeMap<(usize, usize), usize>> {
    if boards::named(d, "role").is_empty() || boards::named(d, "component").is_empty() {
        return Err(
            Diagnostic::new("an access matrix needs roles and components").help("declare a role and a component")
        );
    }
    let mut cells = BTreeMap::new();
    for boards::Assignment { from: a, to: b, label: value, span } in boards::assignments(d)? {
        let level = ["none", "read", "write", "full"].iter().position(|&s| s == value);
        if a.word != "role" || b.word != "component" || level.is_none() {
            return Err(Diagnostic::at(span, "expected a grant from a role to a component")
                .help("label the arrow with \"none\", \"read\", \"write\" or \"full\""));
        }
        cells.insert((b.id, a.id), level.unwrap());
    }
    Ok(cells)
}
fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let cells = grants(d)?;
    let roles = boards::named(d, "role");
    let resources = boards::named(d, "component");
    let words = d.language.words().access;
    let labels: Vec<_> = roles.iter().map(|r| f.wrap(&d.nodes[r.id].title, NAME, 178.0)).collect();
    let h = labels.iter().map(Vec::len).max().unwrap() as f64 * NAME.line_height + 38.0;
    let gutter = resources.iter().map(|r| f.width(&d.nodes[r.id].title, NAME)).fold(120.0, f64::max) + 32.0;
    let cell =
        labels.iter().map(|l| f.widest(l, NAME)).chain(words.iter().map(|s| f.width(s, LABEL))).fold(142.0, f64::max)
            + 80.0;
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, gutter + cell * roles.len() as f64);
    let step = (width - 2.0 * MARGIN - gutter) / roles.len() as f64;
    let x = |i: usize| MARGIN + gutter + step * (i as f64 + 0.5);
    for (i, l) in labels.iter().enumerate() {
        c.lines(
            l,
            Point::new(x(i), top + h - 20.0 - (l.len() - 1) as f64 * NAME.line_height),
            NAME,
            &t.ink,
            Anchor::Middle,
        );
    }
    let mut y = top + h;
    for resource in resources {
        c.text(&d.nodes[resource.id].title, Point::new(MARGIN, y + 42.0), NAME, &t.ink, Anchor::Start);
        for (i, role) in roles.iter().enumerate() {
            let level = cells.get(&(resource.id, role.id)).copied().unwrap_or(0);
            let area = Rect::new(x(i) - step / 2.0 + 4.0, y, step - 8.0, 68.0);
            let (fill, ink): (&str, &str) = match level {
                0 => (&t.canvas, &t.secondary),
                1 => (t.group(0), &t.ink),
                2 => (&t.shape, &t.ink),
                _ => (&t.accent, &t.on_accent),
            };
            c.rect(area, 7.0, fill, if level == 0 { Some((&t.frame, 1.4)) } else { None });
            let start = x(i) - (f.width(words[level], LABEL) + 36.0) / 2.0;
            if level == 0 {
                c.gap(Point::new(start, y + 34.0), Point::new(start + 20.0, y + 34.0), ink, 2.0);
            } else {
                for k in 0..3 {
                    let h = 8.0 + 5.0 * k as f64;
                    c.rect(
                        Rect::new(start + 8.0 * k as f64, y + 43.0 - h, 4.0, h),
                        1.0,
                        if k < level { ink } else { &t.frame },
                        None,
                    );
                }
            }
            c.text(words[level], Point::new(start + 36.0, y + 40.0), LABEL, ink, Anchor::Start);
        }
        y += 76.0;
    }
    Ok(c.finish(d, Size { width, height: y + MARGIN - 8.0 }))
}
