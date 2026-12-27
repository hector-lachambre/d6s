//! Each column has a single owner and an output for the next step.
use super::{Kind, boards};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::Diagram;
use crate::source::Choice;
use crate::svg::{Anchor, Canvas, Link, MARGIN};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;
pub static KIND: Kind = Kind {
    name: "swimlane",
    help: "Ordered handoffs between teams with tools and outputs",
    page: include_str!("../../docs/views/process.md"),
    grammar: Grammar {
        options: &[super::swimlane::VIEW, SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[
            own("lane", "lane editor", "One team or role", &[], |b, s| boards::record(b, s, "lane", &[])),
            own(
                "step",
                "step revise [lane: editor, tool: \"Editor\", output: \"Draft\"]",
                "A task and its output",
                &[
                    Choice::name("lane", "editor", "The team responsible for the step"),
                    Choice::text("tool", "Tool used"),
                    Choice::text("output", "What this step produces"),
                    HIGHLIGHT,
                ],
                |b, s| boards::record(b, s, "step", &["lane", "tool", "output"]),
            ),
        ]],
        link: None,
        finish: |b| {
            let d = &b.diagram;
            let steps = boards::named(d, "step");
            if steps.len() < 2 {
                return Err(
                    Diagnostic::at(b.header, "a process needs at least two steps").help("write the steps in order")
                );
            }
            for step in steps {
                boards::reference(d, step, "lane", "lane")?;
            }
            Ok(())
        },
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};
fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let lanes = boards::named(d, "lane");
    let steps = boards::named(d, "step");
    let gutter = lanes.iter().map(|l| f.width(&d.nodes[l.id].title, NAME)).fold(108.0, f64::max) + 44.0;
    let mut card = 138.0_f64;
    for s in &steps {
        card = card
            .max(f.width(&d.nodes[s.id].title, NAME) + 32.0)
            .max(f.width(&s.text("output"), NAME) + 32.0)
            .max(f.width(&s.text("tool"), LABEL) + 32.0);
    }
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, gutter + (card + 58.0) * steps.len() as f64);
    let pitch = (width - 2.0 * MARGIN - gutter) / steps.len() as f64;
    let y = |j: usize| top + 164.0 + j as f64 * 138.0;
    for (i, lane) in lanes.iter().enumerate() {
        c.rect(Rect::new(MARGIN, y(i) - 65.0, width - 2.0 * MARGIN, 130.0), 8.0, t.group(i % 2), None);
        c.text(&d.nodes[lane.id].title, Point::new(MARGIN + 20.0, y(i) + 8.0), NAME, &t.ink, Anchor::Start);
    }
    let mut previous: Option<Point> = None;
    for (i, s) in steps.iter().enumerate() {
        let x = MARGIN + gutter + pitch * (i as f64 + 0.5);
        let row = lanes.iter().position(|l| d.nodes[l.id].name == s.text("lane")).unwrap();
        let p = Point::new(x, y(row));
        let n = &d.nodes[s.id];
        let (fill, ink, sub) = if n.highlighted {
            (&t.accent, &t.on_accent, &t.on_accent_secondary)
        } else {
            (&t.surface, &t.ink, &t.secondary)
        };
        if n.highlighted {
            c.rect(Rect::new(x - card / 2.0, top - 5.0, card, 75.0), 9.0, &t.shape, None);
        }
        c.text(
            &format!("{:02}", i + 1),
            Point::new(x, top + 20.0),
            LABEL,
            if n.highlighted { &t.accent } else { &t.secondary },
            Anchor::Middle,
        );
        c.text(&n.title, Point::new(x, top + 56.0), NAME, &t.ink, Anchor::Middle);
        c.rect(Rect::centered(p, card, 92.0), 9.0, fill, Some((&t.outline, 1.5)));
        c.text(&s.text("output"), Point::new(x, p.y - 5.0), NAME, ink, Anchor::Middle);
        c.text(&s.text("tool"), Point::new(x, p.y + 23.0), LABEL, sub, Anchor::Middle);
        if let Some(a) = previous {
            let end = Point::new(x - card / 2.0, p.y);
            let mid = (end.x + a.x) / 2.0;
            let route =
                if a.y == end.y { vec![a, end] } else { vec![a, Point::new(mid, a.y), Point::new(mid, end.y), end] };
            c.link(&Link::angular(&route, 12.0, false, false));
        }
        previous = Some(Point::new(x + card / 2.0, p.y));
    }
    Ok(c.finish(d, Size { width, height: y(lanes.len() - 1) + 65.0 + MARGIN }))
}
