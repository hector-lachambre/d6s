//! Equal-area sets for qualitative intersections. Each bit selects one circle.
use super::{Kind, boards};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Size};
use crate::grammar::*;
use crate::model::Diagram;
use crate::source::Choice;
use crate::svg::{Anchor, Canvas, MARGIN, num};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

const SETS: &[Choice] = &[HIGHLIGHT, Choice::names("sets", "a, b", "Two or three sets that share the label")];
pub static KIND: Kind = Kind {
    name: "venn",
    help: "Intersections between two or three sets",
    page: include_str!("../../docs/kinds/venn.md"),
    grammar: Grammar {
        options: &[SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[
            own(
                "set",
                "set craft [only: \"Joinery\"]",
                "A set with an optional exclusive label",
                &[Choice::text("only", "Label for the part of this set outside all others")],
                |b, s| boards::record(b, s, "set", &[]),
            ),
            own("overlap", "overlap shared [sets: a, b]", "A named intersection", SETS, |b, s| {
                boards::record(b, s, "overlap", &["sets"])
            }),
        ]],
        link: None,
        finish: |b| {
            if !(2..=3).contains(&boards::named(&b.diagram, "set").len()) {
                return Err(
                    Diagnostic::at(b.header, "a Venn diagram needs two or three sets").help("declare each set once")
                );
            }
            regions(&b.diagram).map(|_| ())
        },
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

fn regions(d: &Diagram) -> Result<[(String, bool); 8]> {
    let sets = boards::named(d, "set");
    let mut labels = std::array::from_fn(|_| (String::new(), false));
    for (i, r) in sets.iter().enumerate() {
        labels[1 << i].0 = r.text("only");
    }
    for overlap in boards::named(d, "overlap") {
        let mut mask: usize = 0;
        for (name, span) in overlap.options.names("sets", SETS) {
            let i = sets
                .iter()
                .position(|r| d.nodes[r.id].name == name)
                .ok_or_else(|| Diagnostic::at(span, format!("unknown set `{name}`")).help("use a declared set"))?;
            if mask & (1 << i) != 0 {
                return Err(Diagnostic::at(span, "repeated set").help("name each set once"));
            }
            mask |= 1 << i;
        }
        let node = &d.nodes[overlap.id];
        if mask.count_ones() < 2 || !labels[mask].0.is_empty() {
            return Err(Diagnostic::at(node.span, "an overlap needs a unique combination of at least two sets")
                .help("give each intersection one label"));
        }
        labels[mask] = (node.title.clone(), node.highlighted);
    }
    Ok(labels)
}

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let sets = boards::named(d, "set");
    let three = sets.len() == 3;
    let labels = regions(d)?.map(|(s, focus)| (f.wrap(&s, LABEL, 134.0), focus));
    // The top centres are 1.2 radii apart. For three sets they form an equilateral triangle.
    let rise = if three { 0.6 * 3.0_f64.sqrt() } else { 0.0 };
    let mut radius = if three { 192.0_f64 } else { 222.0 };
    for r in &sets {
        radius = radius.max((f.width(&d.nodes[r.id].title, NAME) + 34.0) / 1.2);
    }
    for (i, (lines, focus)) in labels.iter().enumerate() {
        let room = if !three || [1, 2, 4].contains(&i) { 0.38 } else { 0.29 };
        let diagonal = f.widest(lines, LABEL).hypot(lines.len() as f64 * LABEL.line_height);
        radius = radius.max((diagonal / 2.0 + if *focus { 20.0 } else { 9.0 }) / room);
    }
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, 3.2 * radius);
    let point = |x: f64, y: f64| Point::new(width / 2.0 + radius * x, top + 46.0 + radius * (1.0 + y));
    for (i, r) in sets.iter().enumerate() {
        let center = [point(-0.6, 0.0), point(0.6, 0.0), point(0.0, rise)][i];
        let (x, y, rad, diameter) = (num(center.x - radius), num(center.y), num(radius), num(radius * 2.0));
        let circle = format!("M{x} {y}a{rad} {rad} 0 1 1 {diameter} 0a{rad} {rad} 0 1 1 -{diameter} 0Z");
        let color = [&t.accent, &t.symbol, &t.link][i];
        let title = &d.nodes[r.id].title;
        c.veil(&circle, (color, 0.055), None, title);
        c.path(&circle, "none", Some((color, 2.5)));
        let y = if i == 2 { center.y + radius + 40.0 } else { top + 22.0 };
        c.text(title, Point::new(center.x, y), NAME, &t.ink, Anchor::Middle);
    }
    let (side, dy) = if three { (0.94, -0.20) } else { (1.0, 0.0) };
    let positions = [
        point(0.0, 0.0),
        point(-side, dy),
        point(side, dy),
        point(0.0, if three { -0.28 } else { 0.0 }),
        point(0.0, 1.43),
        point(-0.54, 0.66),
        point(0.54, 0.66),
        point(0.0, rise / 3.0),
    ];
    for ((lines, focus), p) in labels.iter().zip(positions) {
        let y = p.y + 6.0 - (lines.len() as f64 - 1.0) * LABEL.line_height / 2.0;
        if *focus {
            c.rect(
                crate::geometry::Rect::centered(
                    p,
                    f.widest(lines, LABEL) + 28.0,
                    lines.len() as f64 * LABEL.line_height + 16.0,
                ),
                9.0,
                &t.accent,
                None,
            );
        }
        c.lines(lines, Point::new(p.x, y), LABEL, if *focus { &t.on_accent } else { &t.ink }, Anchor::Middle);
    }
    let bottom = point(0.0, rise + 1.0).y + if three { 48.0 } else { 0.0 };
    Ok(c.finish(d, Size { width, height: bottom + MARGIN }))
}
