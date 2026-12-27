//! Alternate categories on either side of the spine. Each pair gets a separate column.
use super::{Kind, boards};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::Diagram;
use crate::svg::{Anchor, Canvas, Link, MARGIN};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

pub static KIND: Kind = Kind {
    name: "fishbone",
    help: "Possible causes of an observed effect, grouped by category",
    page: include_str!("../../docs/kinds/fishbone.md"),
    grammar: Grammar {
        aliases: &["ishikawa"],
        options: &[SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[
            own("effect", "effect late \"Late delivery\"", "The observed effect", &[], |b, s| {
                boards::record(b, s, "effect", &[])
            }),
            own("category", "category tools { ... }", "One group of possible causes", &[HIGHLIGHT], |b, s| {
                boards::column(b, s, "category", &["cause"], &[])
            }),
            own("cause", "cause printer \"Printer queue\"", "One possible cause", &[], |b, s| {
                boards::record(b, s, "cause", &[])
            }),
        ]],
        link: None,
        finish: |b| {
            boards::validate(b, "category", "cause")?;
            let d = &b.diagram;
            if boards::named(d, "effect").len() != 1 {
                return Err(
                    Diagnostic::at(b.header, "a fishbone needs exactly one effect").help("add a single `effect`")
                );
            }
            for category in boards::named(d, "category") {
                if boards::children(d, category).next().is_none() {
                    return Err(Diagnostic::at(d.nodes[category.id].span, "a category needs a cause")
                        .help("write a `cause` inside the braces"));
                }
            }
            Ok(())
        },
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let categories = boards::named(d, "category");
    let effect = &d.nodes[boards::named(d, "effect")[0].id];
    let outcome = f.wrap(&effect.title, NAME, 180.0);
    let box_w = f.widest(&outcome, NAME) + 52.0;
    let box_h = outcome.len() as f64 * NAME.line_height + 48.0;
    let title = |r: &boards::Record| &d.nodes[r.id].title;
    let tag = categories.iter().map(|r| f.width(title(r), NAME)).fold(116.0, f64::max) + 40.0;
    let mut inset = tag / 2.0;
    let mut reach = 136.0_f64;
    let mut groups = Vec::new();
    for category in &categories {
        let mut h = 12.0;
        let mut causes = Vec::new();
        for r in boards::children(d, category) {
            let lines = f.wrap(title(r), LABEL, 188.0);
            // Leave room for the sloping bone across the full height of the text.
            let clearance = 42.0 + (lines.len() - 1) as f64 * LABEL.line_height / (2.0 * 3.0_f64.sqrt());
            inset = inset.max(f.widest(&lines, LABEL) + clearance + 10.0);
            let block = lines.len() as f64 * LABEL.line_height + 24.0;
            causes.push((lines, h + block / 2.0, clearance));
            h += block;
        }
        reach = reach.max(h + 16.0);
        groups.push((causes, h + 16.0));
    }
    let run = reach / 3.0_f64.sqrt();
    let pitch = inset + run.max(tag / 2.0) + 26.0;
    let span = pitch * categories.len().div_ceil(2) as f64 + 26.0;
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, span + box_w);
    let left = (width - span - box_w) / 2.0;
    let y = top + (reach + 60.0).max(box_h / 2.0);
    let end = left + span;
    c.link(&Link::angular(&[Point::new(left, y), Point::new(end, y)], 0.0, false, false));
    for (i, (causes, h)) in groups.iter().enumerate() {
        let node = &d.nodes[categories[i].id];
        let sign = if i % 2 == 0 { -1.0 } else { 1.0 };
        let outer = left + pitch * (i / 2) as f64 + inset;
        let point = |u: f64| Point::new(outer + u * run, y + sign * (1.0 - u) * reach);
        let color = if node.highlighted { &t.accent } else { &t.link };
        c.gap(point(0.0), point(1.0), color, if node.highlighted { 4.0 } else { 2.5 });
        if node.highlighted || i % 2 == 0 {
            c.ellipse(Rect::centered(point(1.0), 11.0, 11.0), color);
        }
        let center = Point::new(outer, y + sign * (reach + 28.0));
        let (bg, fg) = if node.highlighted { (&t.accent, &t.on_accent) } else { (&t.shape, &t.ink) };
        c.rect(Rect::centered(center, tag, 56.0), 8.0, bg, None);
        c.text(&node.title, Point::new(outer, center.y + 8.0), NAME, fg, Anchor::Middle);
        for (lines, v, clearance) in causes {
            let at = point(v / h);
            c.gap(Point::new(at.x - clearance + 12.0, at.y), at, color, 1.8);
            c.lines(
                lines,
                Point::new(at.x - clearance, at.y + 6.0 - (lines.len() - 1) as f64 * LABEL.line_height / 2.0),
                LABEL,
                &t.ink,
                Anchor::End,
            );
        }
    }
    c.rect(Rect::new(end, y - box_h / 2.0, box_w, box_h), 12.0, &t.accent, None);
    c.lines(&outcome, Point::new(end + box_w / 2.0, y - box_h / 2.0 + 46.0), NAME, &t.on_accent, Anchor::Middle);
    let bottom = if categories.len() == 1 { box_h / 2.0 } else { (reach + 56.0).max(box_h / 2.0) };
    Ok(c.finish(d, Size { width, height: y + bottom + MARGIN }))
}
