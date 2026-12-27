//! Clockwise observations, with length proportional to the quantity.
use super::{Kind, chart};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::Grammar;
use crate::model::Diagram;
use crate::svg::{Anchor, Canvas, MARGIN, num};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;
use std::f64::consts::TAU;

pub static KIND: Kind = Kind {
    name: "polar",
    help: "A repeating cycle with a spoke for each observation",
    page: include_str!("../../docs/kinds/polar.md"),
    grammar: Grammar {
        aliases: &["polarchart", "radiallollipop"],
        check: |d| {
            if !(4..=8).contains(&d.nodes.len()) {
                return Err(Diagnostic::at(d.nodes[0].span, "a polar chart needs 4 to 8 items")
                    .help("write the items in clockwise order"));
            }
            if d.values.iter().all(|v| v.is_zero()) {
                return Err(Diagnostic::at(d.nodes[0].span, "all the spokes have zero length")
                    .help("give at least one item a positive value"));
            }
            for (i, n) in d.nodes.iter().enumerate() {
                if d.nodes[..i].iter().any(|p| p.title.trim() == n.title.trim()) {
                    return Err(Diagnostic::at(n.span, "two spokes have the same title")
                        .help("give each position its own label"));
                }
            }
            Ok(())
        },
        ..chart::GRAMMAR
    },
    render: Some(render),
    ..Kind::GRAPH
};

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let rows = chart::Row::all(d, f);
    let maximum = d.values.iter().max().unwrap().value();
    let labels: Vec<_> = rows.iter().map(|r| d.written(r.value)).collect();
    let label_width = rows.iter().map(|r| f.widest(&r.name, NAME)).fold(f.widest(&labels, LABEL), f64::max);
    let label_height = rows.iter().map(|r| r.height()).fold(0.0, f64::max);
    let r = (label_height * 1.6).max(224.0);
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, (r + label_width + 44.0) * 2.0);
    let center = Point::new(width / 2.0, top + r + label_height + 24.0);
    for level in 1..=4 {
        let radius = r * level as f64 / 4.0;
        let (x, y, rad, diameter) = (num(center.x - radius), num(center.y), num(radius), num(2.0 * radius));
        let ring = format!("M{x} {y}a{rad} {rad} 0 1 1 {diameter} 0a{rad} {rad} 0 1 1 -{diameter} 0");
        c.path(&ring, "none", Some((if level == 4 { &t.outline } else { &t.frame }, 1.5)));
    }
    for i in 0..rows.len() {
        let (dx, cos) = (TAU * i as f64 / rows.len() as f64).sin_cos();
        c.gap(center, Point::new(center.x + dx * r, center.y - cos * r), &t.frame, 1.5);
    }
    for (i, row) in rows.iter().enumerate() {
        let (dx, cos) = (TAU * i as f64 / rows.len() as f64).sin_cos();
        let pos = |len: f64| Point::new(center.x + dx * len, center.y - cos * len);
        let tip = pos(r);

        let ink = if row.highlighted { &t.accent } else { &t.symbol };
        let end = pos(r * row.value.value() / maximum);
        if !row.value.is_zero() {
            c.gap(center, end, ink, if row.highlighted { 8.0 } else { 5.0 });
            let size = (end.distance(center) * 0.7).min(22.0);
            c.ellipse(Rect::centered(end, size, size), ink);
        }
        // Place the complete label outside the rim, including its corner nearest the equator.
        let clearance = (r * cos.abs() - row.height() / 2.0).max(0.0);
        let edge = (r * r - clearance * clearance).sqrt();
        let (anchor, x, y) = if dx.abs() < 0.01 {
            (Anchor::Middle, tip.x, tip.y + if cos > 0.0 { -24.0 - row.height() } else { 24.0 })
        } else {
            (
                if dx < 0.0 { Anchor::End } else { Anchor::Start },
                center.x + dx.signum() * (edge + 24.0),
                tip.y - row.height() / 2.0,
            )
        };
        let next =
            c.lines(&row.name, Point::new(x, y + 24.0), NAME, if row.highlighted { &t.accent } else { &t.ink }, anchor);
        c.text(&labels[i], Point::new(x, next), LABEL, &t.secondary, anchor);
    }
    Ok(c.finish(d, Size { width, height: 2.0 * center.y - top + MARGIN }))
}
