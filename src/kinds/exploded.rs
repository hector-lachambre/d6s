//! Separate centred parts along the vertical axis and place callouts beyond the widest face.
use super::{Kind, boards, projection::Solid};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::Diagram;
use crate::source::Choice;
use crate::svg::{Anchor, Canvas, MARGIN, num};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

const DIMENSIONS: [&str; 3] = ["width", "depth", "thickness"];
pub static KIND: Kind = Kind {
    name: "exploded",
    help: "Parts separated vertically in a dimetric projection",
    page: include_str!("../../docs/kinds/exploded.md"),
    grammar: Grammar {
        options: &[SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[own(
            "part",
            "part shell [width: 18, depth: 10, thickness: 2]",
            "One part, starting at the bottom",
            &[
                Choice::number("width", "18", "Size on the right axis"),
                Choice::number("depth", "10", "Size on the left axis"),
                Choice::number("thickness", "2", "Vertical size"),
                Choice::one_of("surface", &["plain", "vent", "chips", "glass", "controls"], "Optional top face detail"),
                DESCRIPTION,
                HIGHLIGHT,
            ],
            |b, s| {
                for key in DIMENSIONS {
                    if let Some((text, span)) = s.options.value(key)
                        && !text.parse::<u32>().is_ok_and(|n| (1..=100).contains(&n))
                    {
                        return Err(Diagnostic::at(span, format!("{key} must be a whole number from 1 to 100"))
                            .help("use the same unit for each dimension"));
                    }
                }
                boards::record(b, s, "part", &DIMENSIONS)
            },
        )]],
        link: None,
        finish: |b| {
            if !(2..=5).contains(&b.diagram.records.len()) {
                return Err(Diagnostic::at(b.header, "an exploded view needs two to five parts")
                    .help("write one part per level"));
            }
            Ok(())
        },
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let mut labels = 252.0_f64;
    let mut largest = 0.0_f64;
    let mut parts = Vec::new();
    for r in d.records.iter().rev() {
        let node = &d.nodes[r.id];
        let lines = f.wrap(node.description.as_deref().unwrap_or(""), LABEL, 292.0);
        labels = labels.max(f.width(&node.title, NAME)).max(f.widest(&lines, LABEL));
        let [w, depth, h] = DIMENSIONS.map(|key| r.options.number(key).unwrap().0);
        largest = largest.max(w + depth).max(h * 2.0);
        parts.push((r, node, lines, w, depth, h));
    }
    let unit = 408.0 / largest;
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, 538.0 + labels);
    let x = (width - labels - 538.0) / 2.0 + 204.0;
    let mut y = top;
    let mut previous = None;
    for (r, node, lines, w, depth, h) in parts {
        let w = w * unit;
        let depth = depth * unit;
        let h = h * unit;
        let above = (w + depth) / 4.0;
        let text = 34.0 + lines.len() as f64 * LABEL.line_height;
        let drop = (w - depth) / 4.0;
        let center = Point::new(x, y + above.max(text / 2.0 - drop));
        let part = Solid { center, width: w, depth, thickness: h };
        if let Some(start) = previous {
            c.dashes(
                &format!("M{} {}V{}", num(x), num(start), num(center.y - w.min(depth) / 2.0)),
                &t.outline,
                2.0,
                (5.0, 6.0),
            );
        }
        part.draw(&mut c, t, node.highlighted);
        let ink = if node.highlighted { &t.on_accent } else { &t.symbol };
        let panel = |c: &mut Canvas, x, y, w, h| c.path(&part.panel(x, y, w, h), ink, None);
        match r.text("surface").as_str() {
            "glass" => {
                panel(&mut c, 0.04, 0.06, 0.92, 0.88);
                for (u, width) in [(0.23, 0.07), (0.34, 0.024)] {
                    c.veil(&part.panel(u, 0.06, width, 0.88), (&t.surface, 0.3), None, "");
                }
            }
            "controls" => {
                panel(&mut c, 0.23, 0.10, 0.54, 0.80);
                panel(&mut c, 0.055, 0.46, 0.13, 0.08);
                panel(&mut c, 0.10, 0.38, 0.04, 0.24);
                for (u, v) in [(0.85, 0.58), (0.92, 0.42)] {
                    let p = part.at(u, v, 0.0);
                    let diameter = w.min(depth) * 0.12;
                    c.ellipse(Rect::centered(p, diameter, diameter * 0.5), ink);
                }
            }
            "vent" => {
                for i in 0..10 {
                    panel(&mut c, 0.22 + 0.06 * i as f64, 0.25, 0.024, 0.5);
                }
            }
            "chips" => {
                for i in 0..5 {
                    let u = i as f64;
                    panel(&mut c, 0.25, 0.32 + u * 0.08, 0.58, 0.014);
                    panel(&mut c, 0.12 + u * 0.04, 0.16, 0.008, 0.66);
                }
                for i in 0..8 {
                    panel(&mut c, 0.69, 0.14 + i as f64 * 0.09, 0.038, 0.048);
                }
                for (x, y, w, h) in
                    [(0.1, 0.3, 0.25, 0.42), (0.45, 0.1, 0.18, 0.3), (0.45, 0.56, 0.18, 0.3), (0.78, 0.17, 0.12, 0.66)]
                {
                    panel(&mut c, x, y, w, h);
                }
            }
            _ => {}
        }
        let start = part.at(1.0, 0.0, 0.0);
        let label = x + 334.0;
        c.gap(start, Point::new(label - 20.0, start.y), &t.link, 1.8);
        c.ellipse(Rect::centered(start, 8.0, 8.0), &t.symbol);
        let baseline = start.y - text / 2.0 + 22.0;
        c.text(&node.title, Point::new(label, baseline), NAME, &t.ink, Anchor::Start);
        c.lines(&lines, Point::new(label, baseline + 30.0), LABEL, &t.secondary, Anchor::Start);
        // The vertical centreline crosses the nearer pair of edges first.
        previous = Some(center.y + w.min(depth) / 2.0 + h);
        y = center.y + (above + h).max(text / 2.0 + drop) + 38.0;
    }
    Ok(c.finish(d, Size { width, height: y - 38.0 + MARGIN }))
}
