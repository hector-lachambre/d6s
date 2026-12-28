//! Stations follow a circle. Clip each directed arc and write-back spoke to the station outlines.
use super::Kind;
use super::shared::boards::{self, Records};
use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, Link, MARGIN};
use crate::drawing::text::{Fonts, NAME};
use crate::drawing::theme::Theme;
use crate::language::grammar::*;
use crate::model::{Diagram, NodeId};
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
        finish: |b| boards::resolve(&mut b.diagram, Cycle::read),
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

struct Cycle {
    /// Clockwise, from the top.
    stations: Vec<NodeId>,
    hub: Option<NodeId>,
}

impl Cycle {
    fn read(diagram: &Diagram, records: &Records) -> Result<Self> {
        let (stations, hubs) = (records.ids("station"), records.ids("hub"));
        if hubs.len() > 1 || !(3..=8).contains(&stations.len()) {
            return Err(Diagnostic::new("a loop needs at most one hub and three to eight stations")
                .help("write stations in clockwise order"));
        }
        if !hubs.is_empty() && diagram.nodes.iter().any(|node| node.highlighted) {
            return Err(
                Diagnostic::new("the hub already has the highlight").help("omit the station highlight or the hub")
            );
        }
        Ok(Self { stations, hub: hubs.first().copied() })
    }
}

const TEXT_LIMIT: f64 = 162.0;
const NARROWEST_BOX: f64 = 116.0;
const CORNER: f64 = 12.0;
/// Room for the arrow between two boxes, alone or beside the ones of the hub.
const ARROW: f64 = 42.0;
const ARROW_WITH_HUB: f64 = 68.0;
/// Straight pieces that make an arc.
const PIECES: usize = 32;

/// The circle that the stations follow. Places on it are counted in stations.
struct Circle {
    center: Point,
    radius: f64,
    step: f64,
}

impl Circle {
    fn at(&self, station: f64) -> Point {
        let (sin, cos) = (station * self.step).sin_cos();
        Point::new(self.center.x + self.radius * sin, self.center.y - self.radius * cos)
    }

    /// The arrow from a station to the next one, between their boxes.
    fn arc(&self, station: usize, from: Rect, to: Rect) -> Link {
        let at = |share: f64| self.at(station as f64 + share);
        let start = way_out(from, at);
        let end = 1.0 - way_out(to, |share| at(1.0 - share));
        let points: Vec<_> = (0..=PIECES).map(|i| at(start + (end - start) * i as f64 / PIECES as f64)).collect();
        Link::curve(&points, false, false)
    }
}

/// The share of a path at which it leaves a box with round corners.
fn way_out(area: Rect, path: impl Fn(f64) -> Point) -> f64 {
    let (mut inside, mut outside) = (0.0, 1.0);
    for _ in 0..32 {
        let middle = (inside + outside) / 2.0;
        let (at, center) = (path(middle), area.center());
        let x = (at.x - center.x).abs() - area.width / 2.0 + CORNER;
        let y = (at.y - center.y).abs() - area.height / 2.0 + CORNER;
        if x.max(0.0).hypot(y.max(0.0)) <= CORNER {
            inside = middle;
        } else {
            outside = middle;
        }
    }
    inside
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let Cycle { stations, hub } = diagram.content.get();
    let wrapped = |&node: &NodeId| fonts.wrap(&diagram.nodes[node].title, NAME, TEXT_LIMIT);
    let labels: Vec<_> = stations.iter().chain(hub).map(wrapped).collect();
    let width = labels.iter().map(|lines| fonts.widest(lines, NAME)).fold(NARROWEST_BOX, f64::max) + 46.0;
    let lines = labels.iter().map(Vec::len).max().unwrap_or(1);
    let size = Size { width, height: lines as f64 * NAME.line_height + 42.0 };
    let step = TAU / stations.len() as f64;
    let radius = radius(size, step, hub.is_some());

    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, 2.0 * radius + size.width);
    let circle = Circle { center: Point::new(width / 2.0, top + size.height / 2.0 + radius), radius, step };
    let area = |center: Point| Rect::centered(center, size.width, size.height);
    let boxes: Vec<_> = (0..stations.len()).map(|station| area(circle.at(station as f64))).collect();
    for (station, &from) in boxes.iter().enumerate() {
        if hub.is_some() {
            draw_spoke(&mut canvas, from, area(circle.center));
        }
        let next = (station + 1) % boxes.len();
        let link = circle.arc(station, from, boxes[next]);
        if diagram.nodes[stations[next]].highlighted {
            canvas.link_in(&link, &theme.accent, 3.2);
        } else {
            canvas.link(&link);
        }
    }
    for ((&station, lines), &area) in stations.iter().zip(&labels).zip(&boxes) {
        draw_box(&mut canvas, lines, area, diagram.nodes[station].highlighted);
    }
    if hub.is_some() {
        draw_box(&mut canvas, &labels[stations.len()], area(circle.center), true);
    }
    let bottom = boxes.iter().map(|area| area.bottom()).fold(circle.center.y + radius, f64::max);
    Ok(canvas.finish(diagram, Size { width, height: bottom + MARGIN }))
}

/// The smallest one that leaves room for the arrows.
fn radius(size: Size, step: f64, has_hub: bool) -> f64 {
    let diagonal = size.width.hypot(size.height);
    // Between two neighbours, in radii.
    let chord = 2.0 * (step / 2.0).sin();
    if has_hub { (diagonal + ARROW_WITH_HUB) / chord.min(1.0) } else { (diagonal + ARROW) / chord }
}

/// The dashed link by which a station writes to the hub.
fn draw_spoke(canvas: &mut Canvas, station: Rect, hub: Rect) {
    let (from, to) = (station.center(), hub.center());
    let start = way_out(station, |share| from.lerp(to, share));
    let end = way_out(hub, |share| to.lerp(from, share));
    let link = Link::angular(&[from.lerp(to, start), to.lerp(from, end)], 0.0, true, false);
    canvas.link_in(&link, &canvas.theme.link, 2.0);
}

fn draw_box(canvas: &mut Canvas, lines: &[String], area: Rect, highlighted: bool) {
    let theme = canvas.theme;
    let (fill, ink, outline) = if highlighted {
        (&theme.accent, &theme.on_accent, None)
    } else {
        (&theme.surface, &theme.ink, Some((theme.outline.as_str(), 2.0)))
    };
    canvas.rect(area, CORNER, fill, outline);
    canvas.centered(lines, area.center(), NAME, ink, Anchor::Middle);
}
