//! Numeric coordinates stay fixed. Identical observations share a marker and a tooltip.
use super::{Kind, scale::Scale, series};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::Diagram;
use crate::svg::{Anchor, Canvas, MARGIN, num};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;
use std::collections::BTreeMap;

pub static KIND: Kind = Kind {
    name: "scatter",
    help: "Pairs of measurements on two numeric axes",
    page: include_str!("../../docs/kinds/scatter.md"),
    grammar: Grammar {
        aliases: &["scatterplot", "scatterchart"],
        options: &[SUBTITLE, LANGUAGE, THEME],
        keywords: &[&[
            own("axis", "axis distance \"Distance (km)\"", "Horizontal axis first, then vertical", &[], |b, s| {
                series::axis(b, s, "axis")
            }),
            Keyword {
                measures: Some("axis"),
                ..own(
                    "point",
                    "point city [capacity: 450, distance: 78]",
                    "An observation with two non-negative coordinates",
                    &[HIGHLIGHT],
                    |b, s| series::row(b, s, "point", false),
                )
            },
        ]],
        link: None,
        finish: |b| {
            let table = b.diagram.content.get_mut::<series::Table>();
            if table.axes.len() != 2 {
                return Err(
                    Diagnostic::at(b.header, "a scatter plot needs two axes").help("declare the horizontal axis first")
                );
            }
            if table.series.is_empty() {
                return Err(Diagnostic::at(b.header, "a scatter plot needs observations")
                    .help("write a `point` with a value on each axis"));
            }
            Ok(())
        },
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let series::Table { axes, series } = d.content.get();
    let scale = |i: usize| Scale::new(d, series.iter().map(|(_, v)| v[i]).max().unwrap());
    let (sx, sy) = (scale(0), scale(1));
    let xlabel = &d.nodes[axes[0]].title;
    let ylabel = &d.nodes[axes[1]].title;
    let tick = f.widest(&sx.ticks, LABEL);
    let gutter = (f.widest(&sy.ticks, LABEL) + 24.0).max(tick / 2.0);
    let mut points = BTreeMap::new();
    let mut focus = None;
    for (id, v) in series {
        let node = &d.nodes[*id];
        let xy = (v[0], v[1]);
        let separator = if d.language.words().decimal_point == ',' { " / " } else { ", " };
        let text = format!("{} ({}{separator}{})", node.title, d.written(v[0]), d.written(v[1]));
        points.entry(xy).or_insert_with(Vec::new).push(text.clone());
        if node.highlighted {
            focus = Some((xy, text));
        }
    }
    let focus_width = focus.as_ref().map_or(0.0, |(_, name)| f.width(name, NAME) + 52.0);
    let intervals = (sx.ticks.len() - 1) as f64;
    let plot = ((tick + 44.0) * intervals).max(936.0).max(f.width(xlabel, NAME));
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, (plot + gutter + tick / 2.0).max(f.width(ylabel, NAME) + focus_width));
    let area = Rect::new(MARGIN + gutter, top + 68.0, width - 2.0 * MARGIN - gutter - tick / 2.0, 460.0);
    c.text(ylabel, Point::new(MARGIN, top + 20.0), NAME, &t.ink, Anchor::Start);
    if let Some((_, name)) = &focus {
        let x = width - MARGIN;
        c.ellipse(Rect::centered(Point::new(x - f.width(name, NAME) - 20.0, top + 12.0), 18.0, 18.0), &t.accent);
        c.text(name, Point::new(x, top + 20.0), NAME, &t.accent, Anchor::End);
    }
    sy.grid(&mut c, area);
    for (i, label) in sx.ticks.iter().enumerate() {
        let x = area.x + i as f64 * area.width / intervals;
        c.gap(Point::new(x, area.y), Point::new(x, area.bottom()), if i == 0 { &t.outline } else { &t.frame }, 1.0);
        c.text(label, Point::new(x, area.bottom() + 36.0), LABEL, &t.secondary, Anchor::Middle);
    }
    c.text(xlabel, Point::new(area.center().x, area.bottom() + 86.0), NAME, &t.ink, Anchor::Middle);
    let position =
        |x, y| Point::new(area.x + sx.fraction(x) * area.width, area.bottom() - sy.fraction(y) * area.height);
    if let Some(((x, y), _)) = &focus {
        let p = position(*x, *y);
        let guide = format!("M{} {}H{}V{}", num(area.x), num(p.y), num(p.x), num(area.bottom()));
        c.dashes(&guide, &t.accent, 1.8, (6.0, 7.0));
    }
    // A chain of overlapping markers shares a tooltip. Remove each visited point from its
    // spatial bucket so a dense cloud does not require storing all pairwise edges.
    let marks: Vec<_> = points
        .into_iter()
        .map(|((x, y), names)| {
            let selected = focus.as_ref().is_some_and(|(pair, _)| *pair == (x, y));
            (position(x, y), selected, names)
        })
        .collect();
    const CLEARANCE: f64 = 26.0;
    let cell = |p: Point| ((p.x / CLEARANCE) as i32, (p.y / CLEARANCE) as i32);
    let mut cells = BTreeMap::<_, Vec<usize>>::new();
    for (i, (p, _, _)) in marks.iter().enumerate() {
        cells.entry(cell(*p)).or_default().push(i);
    }
    let mut visited = vec![false; marks.len()];
    for i in 0..marks.len() {
        if visited[i] {
            continue;
        }
        let mut pending = vec![i];
        visited[i] = true;
        let mut cluster = Vec::new();
        let mut names = Vec::new();
        while let Some(index) = pending.pop() {
            let (p, selected, labels) = &marks[index];
            cluster.push((*p, *selected));
            names.extend(labels.iter().map(String::as_str));
            let (col, row) = cell(*p);
            for x in col - 1..=col + 1 {
                for y in row - 1..=row + 1 {
                    if let Some(bucket) = cells.get_mut(&(x, y)) {
                        bucket.retain(|&j| {
                            let distance = if *selected || marks[j].1 { CLEARANCE } else { 18.0 };
                            if !visited[j] && marks[j].0.distance(*p) < distance {
                                visited[j] = true;
                                pending.push(j);
                            }
                            !visited[j]
                        });
                    }
                }
            }
        }
        cluster.sort_by_key(|(_, selected)| *selected);
        c.explained(Some(&names.join(" · ")), |c| {
            for (p, selected) in &cluster {
                let size = if cluster.len() > 1 { 6.0 } else { 18.0 };
                if *selected {
                    let ring = format!("M{} {}a15 15 0 1 1 30 0a15 15 0 1 1 -30 0", num(p.x - 15.0), num(p.y));
                    c.path(&ring, "none", Some((&t.accent, 2.0)));
                }
                c.ellipse(Rect::centered(*p, size, size), if *selected { &t.accent } else { &t.symbol });
            }
        });
    }
    Ok(c.finish(d, Size { width, height: area.bottom() + MARGIN + 88.0 }))
}
