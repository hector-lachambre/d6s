//! Packages are ranked by their dependencies. Route long edges outside intermediate rows.
use super::Kind;
use super::shared::boards::{self, Records};
use super::shared::ranks::Ranks;
use crate::diagnostic::Result;
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, Link, MARGIN};
use crate::drawing::text::{Fonts, LABEL, NAME};
use crate::drawing::theme::Theme;
use crate::language::grammar::*;
use crate::model::{Diagram, Endpoint::Node, NodeId};

pub static KIND: Kind = Kind {
    name: "dependency",
    help: "Dependencies by depth with incoming counts and an optional cycle",
    page: include_str!("../../docs/kinds/dependency.md"),
    grammar: Grammar {
        options: &[SUBTITLE, LANGUAGE, THEME],
        keywords: &[&[
            own("package", "package editor", "One internal package", &[TOOLTIP, HREF], |b, s| {
                boards::record(b, s, "package", &[])
            }),
            own("external", "external fonts", "A third-party dependency", &[TOOLTIP, HREF], |b, s| {
                boards::record(b, s, "external", &[])
            }),
        ]],
        check: |d| boards::resolve(d, Dependencies::read),
        ..Grammar::GRAPH
    },
    render: Some(|d, t, f| render(d, t, f, false)),
    interactive: Some(|d, t, f| render(d, t, f, true)),
    warnings: |_| Vec::new(),
    ..Kind::GRAPH
};

struct Dependencies {
    ranks: Ranks,
    /// Whether each element comes from someone else.
    is_external: Vec<bool>,
}

impl Dependencies {
    fn read(diagram: &Diagram, records: &Records) -> Result<Self> {
        let ranks = Ranks::new(diagram, true)?;
        let is_external = (0..diagram.nodes.len()).map(|node| records.get(node).word == "external").collect();
        Ok(Self { ranks, is_external })
    }
}

const BOX_HEIGHT: f64 = 86.0;
const BOX_GAP: f64 = 38.0;
const NARROWEST_NAME: f64 = 106.0;
/// Between two parallel links: across a gap between ranks, and beside the ranks.
const TRACK: f64 = 16.0;
const LANE: f64 = 22.0;
/// Straight run of a link at both of its ends.
const RUN: f64 = 34.0;
/// Two links closer than this at the end of one and the start of the other would look like a single one.
const CLOSEST_PORTS: f64 = 9.0;

/// The boxes on the page, and the links as they reach them.
struct Map {
    ranks: Ranks,
    boxes: Vec<Rect>,
    /// The left side of the widest rank, and its width.
    left: f64,
    core: f64,
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts, interactive: bool) -> Result<String> {
    let Dependencies { ranks, is_external } = diagram.content.get();
    let words = diagram.language.words();
    let counts: Vec<_> = (0..diagram.nodes.len()).map(|node| dependents(ranks, node)).collect();
    let badges: Vec<_> = counts.iter().map(|count| format!("{count} {}", words.incoming)).collect();
    let badge = fonts.widest(&badges, LABEL) + 22.0;
    let names = diagram.nodes.iter().map(|node| fonts.width(&node.title, NAME));
    let width = (names.fold(NARROWEST_NAME, f64::max) + badge + 64.0).max(ranks.ports() + 88.0);
    let columns = ranks.rows.iter().map(Vec::len).max().unwrap_or(1) as f64;
    let core = columns * (width + BOX_GAP) - BOX_GAP;
    let long = ranks.links().filter(|&link| ranks.is_long(link)).count();
    let outside = if long == 0 { 0.0 } else { RUN + LANE * long as f64 };
    let side = if ranks.back.is_some() { fonts.width(words.cycle, LABEL) + 84.0 } else { 0.0 };

    let mut canvas = Canvas::new(theme, fonts).interactive(interactive);
    let (page, top) = canvas.header(diagram, outside + core + side);
    let left = (page - outside - core - side) / 2.0 + outside;
    let map = Map::new(ranks.clone(), Rect::new(left, top, core, 0.0), width);
    let routes = map.routes();
    for (id, (from, to, points)) in routes.iter().enumerate() {
        canvas.edge(id, diagram, [(Node(*from), Node(*to))], |canvas| {
            canvas.link(&Link::angular(points, 12.0, false, false));
        });
    }
    if let Some((from, to)) = map.ranks.back {
        canvas.edge(routes.len(), diagram, [(Node(from), Node(to))], |canvas| {
            map.draw_cycle(canvas, (from, to), words.cycle);
        });
    }
    let most = counts.iter().max().copied().unwrap_or(0);
    for (node, area) in map.boxes.iter().enumerate() {
        let fill = if is_external[node] {
            theme.group(0)
        } else if ranks.outgoing[node].is_empty() && ranks.back.is_none_or(|(from, _)| from != node) {
            &theme.shape
        } else {
            &theme.surface
        };
        let outline = if is_external[node] { &theme.outline } else { &theme.link };
        canvas.node(node, &diagram.nodes[node], *area, |canvas| {
            canvas.rect(*area, 10.0, fill, Some((outline, 1.8)));
            let at = Point::new(area.x + 22.0, area.center().y + NAME.drop());
            canvas.text(&diagram.nodes[node].title, at, NAME, &theme.ink, Anchor::Start);
            let is_busiest = most >= 2 && counts[node] == most;
            let middle = Point::new(area.right() - badge / 2.0 - 16.0, area.center().y);
            draw_badge(canvas, &badges[node], middle, badge, is_busiest);
        });
    }
    Ok(canvas.finish(diagram, Size { width: page, height: map.bottom() + MARGIN }))
}

/// How many elements depend on this one, the one that closes a cycle included.
fn dependents(ranks: &Ranks, node: NodeId) -> usize {
    ranks.incoming[node].len() + usize::from(ranks.back.is_some_and(|(_, to)| to == node))
}

fn draw_badge(canvas: &mut Canvas, text: &str, middle: Point, width: f64, highlighted: bool) {
    let theme = canvas.theme;
    let (fill, ink) = if highlighted { (&theme.accent, &theme.on_accent) } else { (&theme.canvas, &theme.secondary) };
    canvas.rect(Rect::centered(middle, width, 36.0), 7.0, fill, None);
    canvas.text(text, Point::new(middle.x, middle.y + LABEL.drop()), LABEL, ink, Anchor::Middle);
}

impl Map {
    /// Stands the ranks under each other, `core` from its top down. Every link has a track of its own in each gap it
    /// crosses, both ends of a long one included.
    fn new(mut ranks: Ranks, core: Rect, width: f64) -> Self {
        let mut boxes = vec![Rect::default(); ranks.depth.len()];
        let mut y = core.y + if ranks.back.is_some_and(|(_, to)| ranks.depth[to] == 0) { 40.0 } else { 0.0 };
        for (depth, row) in ranks.rows.iter().enumerate() {
            let taken = row.len() as f64 * (width + BOX_GAP) - BOX_GAP;
            let left = core.x + (core.width - taken) / 2.0;
            for (column, &node) in row.iter().enumerate() {
                boxes[node] = Rect::new(left + column as f64 * (width + BOX_GAP), y, width, BOX_HEIGHT);
            }
            let exits = ranks.links().filter(|&(from, _)| ranks.depth[from] == depth).count();
            let arrivals =
                ranks.links().filter(|&link| ranks.is_long(link) && ranks.depth[link.1] == depth + 1).count();
            let cycle = ranks.back.map_or(0, |(from, to)| {
                usize::from(ranks.depth[from] == depth) + usize::from(ranks.depth[to] == depth + 1)
            });
            y += BOX_HEIGHT + 2.0 * RUN + TRACK * (exits + arrivals + cycle).max(1) as f64;
        }
        ranks.sort_links(|node| boxes[node].x);
        Self { ranks, boxes, left: core.x, core: core.width }
    }

    fn exit(&self, link: (NodeId, NodeId)) -> Point {
        let area = self.boxes[link.0];
        Point::new(area.center().x + self.ranks.exit(link), area.bottom())
    }

    /// Where a link arrives. Right under the start of another one, its last run would continue the first run of that one,
    /// and the crossing would look like a junction.
    fn entry(&self, link: (NodeId, NodeId)) -> Point {
        let area = self.boxes[link.1];
        let x = area.center().x + self.ranks.entry(link);
        let above = self.ranks.depth[link.1] - 1;
        let mut departures = self.ranks.links().filter(|&other| self.ranks.depth[other.0] == above && other != link);
        let close = departures.find_map(|other| {
            let departure = self.exit(other).x;
            ((x - departure).abs() < CLOSEST_PORTS).then_some(departure)
        });
        let shift = close.map_or(0.0, |departure| if x >= departure { CLOSEST_PORTS } else { -CLOSEST_PORTS });
        Point::new(x + shift, area.y)
    }

    fn routes(&self) -> Vec<(NodeId, NodeId, Vec<Point>)> {
        let Self { ranks, .. } = self;
        let mut routes = Vec::new();
        let mut lane = self.left - 46.0;
        // How many long links already arrive at each rank.
        let mut arrivals = vec![0; ranks.rows.len()];
        for (depth, row) in ranks.rows.iter().enumerate() {
            let first = usize::from(ranks.back.is_some_and(|(from, _)| ranks.depth[from] == depth));
            let links = row.iter().flat_map(|&from| ranks.outgoing[from].iter().map(move |&to| (from, to)));
            for (track, link) in (first..).zip(links) {
                let (from, to) = (self.exit(link), self.entry(link));
                let y = from.y + RUN + TRACK * track as f64;
                let points = if ranks.is_long(link) {
                    let target = ranks.depth[link.1];
                    let cycle = usize::from(ranks.back.is_some_and(|(_, to)| ranks.depth[to] == target));
                    let last = to.y - RUN - (arrivals[target] + cycle) as f64 * TRACK;
                    arrivals[target] += 1;
                    let x = lane;
                    lane -= LANE;
                    vec![from, Point::new(from.x, y), Point::new(x, y), Point::new(x, last), Point::new(to.x, last), to]
                } else if from.x == to.x {
                    vec![from, to]
                } else {
                    vec![from, Point::new(from.x, y), Point::new(to.x, y), to]
                };
                routes.push((link.0, link.1, points));
            }
        }
        routes
    }

    /// Draws the dashed link that closes the cycle, on the right of every rank.
    fn draw_cycle(&self, canvas: &mut Canvas, (from, to): (NodeId, NodeId), name: &str) {
        let accent = &canvas.theme.accent;
        let from = Point::new(self.boxes[from].right() - 28.0, self.boxes[from].bottom());
        let to = Point::new(self.boxes[to].right() - 28.0, self.boxes[to].y);
        let x = self.left + self.core + 42.0;
        let (first, last) = (from.y + RUN, to.y - RUN);
        let points =
            [from, Point::new(from.x, first), Point::new(x, first), Point::new(x, last), Point::new(to.x, last), to];
        canvas.link_in(&Link::angular(&points, 14.0, true, false), accent, 3.0);
        let at = Point::new(x + 16.0, (from.y + to.y) / 2.0 + LABEL.drop());
        canvas.text(name, at, LABEL, accent, Anchor::Start);
    }

    /// The lowest point of the boxes, and of a cycle that leaves from the last rank.
    fn bottom(&self) -> f64 {
        let last = self.ranks.rows.len() - 1;
        let under = if self.ranks.back.is_some_and(|(from, _)| self.ranks.depth[from] == last) { 40.0 } else { 0.0 };
        self.boxes[self.ranks.rows[last][0]].bottom() + under
    }
}
