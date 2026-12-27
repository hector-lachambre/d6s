//! Stations follow a circle. Clip each directed arc and write-back spoke to the station outlines.
use super::{Kind, boards};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::Diagram;
use crate::svg::{Anchor, Canvas, Link, MARGIN};
use crate::text::{Fonts, NAME};
use crate::theme::Theme;
use std::f64::consts::TAU;

pub static KIND: Kind = Kind {
    name: "loop",
    help: "A repeating sequence with an optional shared record",
    page: include_str!("../../docs/kinds/loop.md"),
    grammar: Grammar {
        options: &[SUBTITLE, LANGUAGE, THEME],
        keywords: &[&[
            own("hub", "hub record", "An optional shared record", &[], |b, s| boards::record(b, s, "hub", &[])),
            own("station", "station review", "One step in the cycle", &[HIGHLIGHT], |b, s| {
                boards::record(b, s, "station", &[])
            }),
        ]],
        link: None,
        finish: |b| {
            let d = &b.diagram;
            if boards::named(d, "hub").len() > 1 || !(3..=8).contains(&boards::named(d, "station").len()) {
                return Err(Diagnostic::at(b.header, "a loop needs at most one hub and three to eight stations")
                    .help("write stations in clockwise order"));
            }
            if d.nodes.iter().any(|n| n.highlighted) && !boards::named(d, "hub").is_empty() {
                return Err(Diagnostic::at(b.header, "the hub already has the highlight")
                    .help("omit the station highlight or the hub"));
            }
            Ok(())
        },
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

fn boundary(area: Rect, point: impl Fn(f64) -> Point) -> f64 {
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..32 {
        let t = (lo + hi) / 2.0;
        let p = point(t);
        let x = (p.x - area.center().x).abs() - area.width / 2.0 + 12.0;
        let y = (p.y - area.center().y).abs() - area.height / 2.0 + 12.0;
        if x.max(0.0).hypot(y.max(0.0)) <= 12.0 {
            lo = t;
        } else {
            hi = t;
        }
    }
    lo
}

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let mut records = boards::named(d, "station");
    let n = records.len();
    records.extend(boards::named(d, "hub"));
    let hub = records.len() > n;
    let labels: Vec<_> = records.iter().map(|r| f.wrap(&d.nodes[r.id].title, NAME, 162.0)).collect();
    let w = labels.iter().map(|l| f.widest(l, NAME)).fold(116.0, f64::max) + 46.0;
    let h = labels.iter().map(Vec::len).max().unwrap() as f64 * NAME.line_height + 42.0;
    let step = TAU / n as f64;
    let chord = 2.0 * (step / 2.0).sin();
    let radius = if hub { (w.hypot(h) + 68.0) / chord.min(1.0) } else { (w.hypot(h) + 42.0) / chord };
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, 2.0 * radius + w);
    let origin = Point::new(width / 2.0, top + h / 2.0 + radius);
    let point = |u: f64| Point::new(origin.x + radius * (u * step).sin(), origin.y - radius * (u * step).cos());
    let mut boxes: Vec<_> = (0..n).map(|i| Rect::centered(point(i as f64), w, h)).collect();
    if hub {
        boxes.push(Rect::centered(origin, w, h));
    }
    for i in 0..n {
        if hub {
            let start = boxes[i].center();
            let a = boundary(boxes[i], |u| start.lerp(origin, u));
            let b = boundary(boxes[n], |u| origin.lerp(start, u));
            c.link_in(&Link::angular(&[start.lerp(origin, a), origin.lerp(start, b)], 0.0, true, false), &t.link, 2.0);
        }
        let arc = |u| point(i as f64 + u);
        let lo = boundary(boxes[i], arc);
        let hi = 1.0 - boundary(boxes[(i + 1) % n], |u| arc(1.0 - u));
        let points: Vec<_> = (0..=32).map(|j| arc(lo + (hi - lo) * j as f64 / 32.0)).collect();
        let link = Link::curve(&points, false, false);
        if d.nodes[records[(i + 1) % n].id].highlighted {
            c.link_in(&link, &t.accent, 3.2);
        } else {
            c.link(&link);
        }
    }
    for (i, (area, lines)) in boxes.iter().zip(&labels).enumerate() {
        let (bg, fg, stroke) = if i == n || (!hub && d.nodes[records[i].id].highlighted) {
            (&t.accent, &t.on_accent, None)
        } else {
            (&t.surface, &t.ink, Some((t.outline.as_str(), 2.0)))
        };
        c.rect(*area, 12.0, bg, stroke);
        let p = area.center();
        c.lines(
            lines,
            Point::new(p.x, p.y + 8.0 - (lines.len() - 1) as f64 * NAME.line_height / 2.0),
            NAME,
            fg,
            Anchor::Middle,
        );
    }
    let bottom = boxes.iter().map(|area| area.bottom()).fold(origin.y + radius, f64::max);
    Ok(c.finish(d, Size { width, height: bottom + MARGIN }))
}
