//! Numeric coordinates stay fixed. Identical observations share a marker and a tooltip.
use std::collections::BTreeMap;

use super::Kind;
use super::shared::scale::Scale;
use super::shared::series;
use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, MARGIN, num};
use crate::drawing::text::{Fonts, LABEL, NAME};
use crate::drawing::theme::Theme;
use crate::language::grammar::*;
use crate::model::{Diagram, NodeId};
use crate::quantity::Quantity;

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

const PLOT_HEIGHT: f64 = 460.0;
const NARROWEST_PLOT: f64 = 936.0;
/// From the top of the content to the plot: the name of the vertical axis, and the highlighted observation.
const ABOVE_PLOT: f64 = 68.0;
const UNDER_PLOT: f64 = 88.0;
const MARK: f64 = 18.0;
/// The dot of an observation that touches others.
const SMALL_MARK: f64 = 6.0;
/// Two marks closer than this touch, the ring of the highlighted one included.
const CLEARANCE: f64 = 26.0;

/// The observations at one place of the plot.
struct Mark {
    at: Point,
    is_highlighted: bool,
    names: Vec<String>,
}

/// The highlighted observation, and what the page says about it.
struct Focus {
    pair: (Quantity, Quantity),
    text: String,
}

struct Plot {
    area: Rect,
    across: Scale,
    up: Scale,
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let series::Table { axes, series } = diagram.content.get();
    let scale = |axis: usize| {
        let largest = series.iter().map(|(_, values)| values[axis]).max().expect("a scatter plot has observations");
        Scale::new(diagram, largest)
    };
    let (across, up) = (scale(0), scale(1));
    let [horizontal, vertical] = [0, 1].map(|axis| &diagram.nodes[axes[axis]].title);
    let focus = series
        .iter()
        .rev()
        .find(|(id, _)| diagram.nodes[*id].highlighted)
        .map(|(id, values)| Focus { pair: (values[0], values[1]), text: written(diagram, *id, values) });
    let tick = fonts.widest(&across.ticks, LABEL);
    let gutter = (fonts.widest(&up.ticks, LABEL) + 24.0).max(tick / 2.0);
    let intervals = (across.ticks.len() - 1) as f64;
    let plot = ((tick + 44.0) * intervals).max(NARROWEST_PLOT).max(fonts.width(horizontal, NAME));
    let heading =
        fonts.width(vertical, NAME) + focus.as_ref().map_or(0.0, |focus| fonts.width(&focus.text, NAME) + 52.0);

    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, (plot + gutter + tick / 2.0).max(heading));
    let left = MARGIN + gutter;
    let area = Rect::new(left, top + ABOVE_PLOT, width - 2.0 * MARGIN - gutter - tick / 2.0, PLOT_HEIGHT);
    let plot = Plot { area, across, up };
    canvas.text(vertical, Point::new(MARGIN, top + 20.0), NAME, &theme.ink, Anchor::Start);
    if let Some(focus) = &focus {
        let x = width - MARGIN;
        let dot = Point::new(x - fonts.width(&focus.text, NAME) - 20.0, top + 12.0);
        canvas.ellipse(Rect::centered(dot, MARK, MARK), &theme.accent);
        canvas.text(&focus.text, Point::new(x, top + 20.0), NAME, &theme.accent, Anchor::End);
    }
    plot.draw_axes(&mut canvas, horizontal);
    if let Some(focus) = &focus {
        let at = plot.at(focus.pair);
        let guide = format!("M{} {}H{}V{}", num(area.x), num(at.y), num(at.x), num(area.bottom()));
        canvas.dashes(&guide, &theme.accent, 1.8, (6.0, 7.0));
    }
    let mut observations = BTreeMap::<_, Vec<_>>::new();
    for (id, values) in series {
        observations.entry((values[0], values[1])).or_default().push(written(diagram, *id, values));
    }
    let marks: Vec<_> = (observations.into_iter())
        .map(|(pair, names)| {
            let is_highlighted = focus.as_ref().is_some_and(|focus| focus.pair == pair);
            Mark { at: plot.at(pair), is_highlighted, names }
        })
        .collect();
    for cluster in clusters(&marks) {
        draw_cluster(&mut canvas, cluster);
    }
    Ok(canvas.finish(diagram, Size { width, height: area.bottom() + MARGIN + UNDER_PLOT }))
}

/// The name of an observation and its coordinates.
fn written(diagram: &Diagram, id: NodeId, values: &[Quantity]) -> String {
    let separator = if diagram.language.words().decimal_point == ',' { " / " } else { ", " };
    let [x, y] = [0, 1].map(|axis| diagram.written(values[axis]));
    format!("{} ({x}{separator}{y})", diagram.nodes[id].title)
}

impl Plot {
    fn at(&self, (x, y): (Quantity, Quantity)) -> Point {
        let Self { area, across, up } = self;
        Point::new(area.x + across.fraction(x) * area.width, area.bottom() - up.fraction(y) * area.height)
    }

    fn draw_axes(&self, canvas: &mut Canvas, name: &str) {
        let theme = canvas.theme;
        let Self { area, across, up } = self;
        up.grid(canvas, *area);
        let intervals = (across.ticks.len() - 1) as f64;
        for (i, label) in across.ticks.iter().enumerate() {
            let x = area.x + i as f64 * area.width / intervals;
            let ink = if i == 0 { &theme.outline } else { &theme.frame };
            canvas.gap(Point::new(x, area.y), Point::new(x, area.bottom()), ink, 1.0);
            canvas.text(label, Point::new(x, area.bottom() + 36.0), LABEL, &theme.secondary, Anchor::Middle);
        }
        let at = Point::new(area.center().x, area.bottom() + 86.0);
        canvas.text(name, at, NAME, &theme.ink, Anchor::Middle);
    }
}

/// The marks that touch each other, directly or through others. They share a tooltip, since the pointer cannot tell them
/// apart.
fn clusters(marks: &[Mark]) -> Vec<Vec<&Mark>> {
    // Every mark that touches another one is in the same cell of this grid or in the next one. A mark leaves its cell once
    // it has a cluster, so that a dense cloud is not compared with itself again and again.
    let cell = |mark: &Mark| ((mark.at.x / CLEARANCE) as i32, (mark.at.y / CLEARANCE) as i32);
    let mut cells = BTreeMap::<_, Vec<usize>>::new();
    for (i, mark) in marks.iter().enumerate() {
        cells.entry(cell(mark)).or_default().push(i);
    }
    let touches =
        |a: &Mark, b: &Mark| a.at.distance(b.at) < if a.is_highlighted || b.is_highlighted { CLEARANCE } else { MARK };
    let mut is_known = vec![false; marks.len()];
    let mut clusters = Vec::new();
    for first in 0..marks.len() {
        if std::mem::replace(&mut is_known[first], true) {
            continue;
        }
        let mut cluster = Vec::new();
        let mut pending = vec![first];
        while let Some(i) = pending.pop() {
            let mark = &marks[i];
            cluster.push(mark);
            let (column, row) = cell(mark);
            for near in (column - 1..=column + 1).flat_map(|x| (row - 1..=row + 1).map(move |y| (x, y))) {
                let Some(others) = cells.get_mut(&near) else { continue };
                others.retain(|&other| {
                    if !is_known[other] && touches(mark, &marks[other]) {
                        is_known[other] = true;
                        pending.push(other);
                    }
                    !is_known[other]
                });
            }
        }
        clusters.push(cluster);
    }
    clusters
}

fn draw_cluster(canvas: &mut Canvas, mut cluster: Vec<&Mark>) {
    let theme = canvas.theme;
    let names: Vec<_> = cluster.iter().flat_map(|mark| &mark.names).map(String::as_str).collect();
    let size = if cluster.len() > 1 { SMALL_MARK } else { MARK };
    // The highlighted mark covers the others.
    cluster.sort_by_key(|mark| mark.is_highlighted);
    canvas.explained(Some(&names.join(" · ")), |canvas| {
        for Mark { at, is_highlighted, .. } in cluster {
            if *is_highlighted {
                let ring = format!("M{} {}a15 15 0 1 1 30 0a15 15 0 1 1 -30 0", num(at.x - 15.0), num(at.y));
                canvas.path(&ring, "none", Some((&theme.accent, 2.0)));
            }
            let ink = if *is_highlighted { &theme.accent } else { &theme.symbol };
            canvas.ellipse(Rect::centered(*at, size, size), ink);
        }
    });
}
