//! Personnel actions and the corresponding state of one paper document.
use super::{Kind, boards};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::Diagram;
use crate::source::Choice;
use crate::svg::{Anchor, Canvas, Link, MARGIN, num};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

const SYMBOLS: &[&str] = &["origin", "operation", "inspection", "move", "delay", "file", "destroy"];

pub static KIND: Kind = Kind {
    name: "procedure-chart",
    help: "Document handling, inspections, delays and transfers between offices",
    page: include_str!("../../docs/kinds/procedure-chart.md"),
    grammar: Grammar {
        options: &[SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[
            own("document", "document claim", "The document followed throughout this chart", &[], |b, s| {
                boards::record(b, s, "document", &[])
            }),
            own("office", "office accounts", "An office that handles the document", &[], |b, s| {
                boards::record(b, s, "office", &[])
            }),
            own(
                "action",
                "action sign [office: accounts, kind: operation, state: \"Signed\"]",
                "Personnel action and document state",
                &[
                    Choice::name("office", "accounts", "Office responsible for the document"),
                    Choice::one_of("kind", SYMBOLS, "Activity symbol"),
                    Choice::text("state", "The new state of the document"),
                    HIGHLIGHT,
                ],
                |b, s| boards::record(b, s, "action", &["office", "kind", "state"]),
            ),
        ]],
        link: None,
        finish: |b| {
            let d = &b.diagram;
            let actions = boards::named(d, "action");
            if boards::named(d, "document").len() != 1 || actions.len() < 2 {
                return Err(Diagnostic::at(b.header, "a procedure needs one document and at least two actions")
                    .help("start with `origin` and finish with `file` or `destroy`"));
            }
            for (i, r) in actions.iter().enumerate() {
                boards::reference(d, r, "office", "office")?;
                let kind = r.text("kind");
                if (i == 0) != (kind == "origin")
                    || (i + 1 == actions.len()) != matches!(kind.as_str(), "file" | "destroy")
                {
                    return Err(Diagnostic::at(d.nodes[r.id].span, "unexpected document lifecycle action")
                        .help("use `origin` only at the start and `file` or `destroy` only at the end"));
                }
                if let Some(next) = actions.get(i + 1)
                    && (kind == "move") != (r.text("office") != next.text("office"))
                {
                    return Err(Diagnostic::at(d.nodes[r.id].span, "a change of office needs a move")
                        .help("use `move` immediately before changing offices"));
                }
            }
            Ok(())
        },
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

fn symbol(c: &mut Canvas, t: &Theme, p: Point, kind: &str, focus: bool) {
    let ink = if focus { &t.accent } else { &t.symbol };
    let (x, y) = (num(p.x), num(p.y));
    let path = match kind {
        "origin" => "m-12 -12h24v24h-24Z",
        "inspection" => "m0 -15l15 15-15 15-15 -15Z",
        "move" => "m-6 -13h12v13h8l-14 15-14 -15h8Z",
        "delay" => "m-11 -12h10a12 12 0 0 1 0 24h-10Z",
        "file" => "m-14 -10h28l-14 23Z",
        "destroy" => "m-11 -11l22 22m-22 0l22 -22",
        _ => "m-12 0a12 12 0 1 0 24 0a12 12 0 1 0 -24 0Z",
    };
    c.path(&format!("M{x} {y}{path}"), if focus { ink } else { &t.canvas }, Some((ink, 2.4)));
}
fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let doc = &d.nodes[boards::named(d, "document")[0].id];
    let offices = boards::named(d, "office");
    let actions = boards::named(d, "action");
    let personnel = d.language.words().personnel;
    let mut col = offices.iter().map(|r| f.width(&d.nodes[r.id].title, NAME) + 52.0).fold(194.0, f64::max);
    let index = f.width(&format!("{:02}", actions.len()), LABEL).max(28.0) + 28.0;
    let text_x = index + 44.0;
    let mut gutter = f.width(personnel, NAME) + text_x + 28.0;
    for pair in actions.windows(2) {
        if pair[0].text("kind") == "move" {
            col = col.max(f.width(&d.nodes[pair[0].id].name, LABEL) + 84.0);
        }
    }
    for r in &actions {
        col = col.max(f.width(&r.text("state"), LABEL) + 80.0);
        gutter = gutter.max(f.width(&d.nodes[r.id].title, LABEL) + text_x + 28.0);
    }
    let footer = if doc.name.eq_ignore_ascii_case(&doc.title) {
        doc.title.clone()
    } else {
        format!("{} · {}", doc.name, doc.title)
    };
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, (gutter + col * offices.len() as f64).max(f.width(&footer, NAME) + 24.0));
    let x = |i: usize| MARGIN + gutter + i as f64 * col + 34.0;
    let y = |j: usize| top + 112.0 + 94.0 * j as f64;
    c.rect(Rect::new(MARGIN, top, width - 2.0 * MARGIN, 60.0), 9.0, &t.shape, None);
    c.text(personnel, Point::new(MARGIN + text_x, top + 38.0), NAME, &t.ink, Anchor::Start);
    for (i, r) in offices.iter().enumerate() {
        c.text(&d.nodes[r.id].title, Point::new(x(i) - 10.0, top + 38.0), NAME, &t.ink, Anchor::Start);
        c.gap(Point::new(x(i) - 34.0, top + 60.0), Point::new(x(i) - 34.0, y(actions.len() - 1) + 44.0), &t.frame, 1.3);
    }
    let positions: Vec<_> = actions
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let j = offices.iter().position(|o| d.nodes[o.id].name == r.text("office")).unwrap();
            Point::new(x(j), y(i))
        })
        .collect();
    for (i, pair) in positions.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        if a.x == b.x {
            let end = if actions[i + 1].text("kind") == "destroy" { Point::new(b.x, b.y - 14.0) } else { b };
            c.gap(a, end, &t.link, 2.0);
        } else {
            let mid = (a.y + b.y) / 2.0;
            c.link(&Link::angular(
                &[a, Point::new(a.x, mid), Point::new(b.x, mid), Point::new(b.x, b.y - 16.0)],
                9.0,
                false,
                false,
            ));
            let id = &d.nodes[actions[i].id].name;
            let at = Point::new((a.x + b.x) / 2.0, mid);
            c.rect(Rect::centered(at, f.width(id, LABEL) + 20.0, 30.0), 5.0, &t.canvas, None);
            c.text(id, Point::new(at.x, at.y + 6.0), LABEL, &t.secondary, Anchor::Middle);
        }
    }
    for (i, r) in actions.iter().enumerate() {
        let n = &d.nodes[r.id];
        let p = positions[i];
        let ink = if n.highlighted { &t.accent } else { &t.ink };
        c.text(&format!("{:02}", i + 1), Point::new(MARGIN + 12.0, p.y + 6.0), LABEL, &t.secondary, Anchor::Start);
        let kind = r.text("kind");
        let glyph = match kind.as_str() {
            "inspection" | "move" => kind.as_str(),
            _ => "operation",
        };
        symbol(&mut c, t, Point::new(MARGIN + index + 12.0, p.y), glyph, n.highlighted);
        c.text(&n.title, Point::new(MARGIN + text_x, p.y + 6.0), LABEL, ink, Anchor::Start);
        symbol(&mut c, t, p, &r.text("kind"), n.highlighted);
        c.text(&r.text("state"), Point::new(p.x + 26.0, p.y + 6.0), LABEL, ink, Anchor::Start);
    }
    let bottom = y(actions.len() - 1) + 44.0;
    c.gap(Point::new(MARGIN, bottom), Point::new(width - MARGIN, bottom), &t.frame, 1.5);
    c.text(&footer, Point::new(MARGIN + 12.0, bottom + 44.0), NAME, &t.ink, Anchor::Start);
    let (mut x, mut y) = (MARGIN + 26.0, bottom + 90.0);
    for (&kind, title) in SYMBOLS.iter().zip(d.language.words().actions) {
        if kind != "operation" && !actions.iter().any(|r| r.text("kind") == kind) {
            continue;
        }
        let length = f.width(title, LABEL);
        if x + 26.0 + length > width - MARGIN {
            x = MARGIN + 26.0;
            y += 48.0;
        }
        symbol(&mut c, t, Point::new(x, y), kind, false);
        c.text(title, Point::new(x + 26.0, y + 6.0), LABEL, &t.secondary, Anchor::Start);
        x += length + 74.0;
    }
    Ok(c.finish(d, Size { width, height: y + MARGIN + 16.0 }))
}
