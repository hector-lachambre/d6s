//! Evolution uses four discrete bands. Depth in the value chain determines visibility.
use super::Kind;
use super::shared::boards::{self, Records};
use super::shared::ranks::Ranks;
use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, Link, MARGIN, num};
use crate::drawing::text::{Fonts, LABEL, NAME};
use crate::drawing::theme::Theme;
use crate::language::grammar::*;
use crate::language::source::Choice;
use crate::model::{Diagram, NodeId};

const STAGES: &[&str] = &["genesis", "custom", "product", "commodity"];

pub static KIND: Kind = Kind {
    name: "wardley",
    help: "Visibility and evolution of components in a value chain",
    page: include_str!("../../docs/kinds/wardley.md"),
    grammar: Grammar {
        options: &[SUBTITLE, LANGUAGE, THEME],
        keywords: &[&[own(
            "component",
            "component search [stage: custom]",
            "A need or capability in the value chain",
            &[
                Choice::one_of("stage", STAGES, "Current evolution stage"),
                Choice::flag("evolving", "Movement toward the next stage"),
            ],
            |b, s| {
                if s.options.has("evolving") && s.options.text("stage").as_deref() == Some("commodity") {
                    return Err(Diagnostic::at(s.span, "commodity is the last stage").help("remove `evolving`"));
                }
                boards::record(b, s, "component", &["stage"])
            },
        )]],
        check: |d| boards::resolve(d, ValueChain::read),
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

struct ValueChain {
    ranks: Ranks,
    components: Vec<Component>,
}

struct Component {
    /// The rank of its stage of evolution.
    stage: usize,
    is_evolving: bool,
}

impl ValueChain {
    fn read(diagram: &Diagram, records: &Records) -> Result<Self> {
        let ranks = Ranks::new(diagram, false)?;
        let components = (0..diagram.nodes.len()).map(|node| {
            let record = records.get(node);
            let stage = record.text("stage");
            Component {
                stage: STAGES.iter().position(|&known| known == stage).expect("a stage is one of them"),
                is_evolving: record.options.has("evolving"),
            }
        });
        Ok(Self { ranks, components: components.collect() })
    }
}

const NAME_LIMIT: f64 = 158.0;
const NARROWEST_SLOT: f64 = 258.0;
const LOWEST_ROW: f64 = 148.0;
/// From the middle of a component to the bottom of its row.
const UNDER_DOT: f64 = 52.0;
/// How far a link stays from the middle of a component it does not concern.
const CLEARANCE: f64 = 24.0;
/// More would not make a place better.
const ENOUGH: f64 = 42.0;

/// Where the components stand: across the page by evolution, down it by depth in the chain.
struct Map<'a> {
    chain: &'a ValueChain,
    /// The four stages, from the top of the first row to the bottom of the last one.
    area: Rect,
    slot: f64,
    pitch: f64,
    /// The middle of the slot of each component, where its name stays.
    slots: Vec<Point>,
    /// The components themselves, moved away from the links that go past them.
    dots: Vec<Point>,
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let chain: &ValueChain = diagram.content.get();
    let words = diagram.language.words();
    let names: Vec<_> = diagram.nodes.iter().map(|node| fonts.wrap(&node.title, LABEL, NAME_LIMIT)).collect();
    let slot = names.iter().map(|lines| fonts.widest(lines, LABEL) + 48.0).fold(NARROWEST_SLOT, f64::max);
    let row = names.iter().map(|lines| lines.len() as f64 * LABEL.line_height + 96.0).fold(LOWEST_ROW, f64::max);
    let gutter = words.visibility_axis.iter().map(|end| fonts.width(end, LABEL)).fold(0.0, f64::max) + 24.0;
    let mut canvas = Canvas::new(theme, fonts);
    let busiest = chain.occupancy().into_iter().flatten().max().unwrap_or(1);
    let (width, top) = canvas.header(diagram, gutter + STAGES.len() as f64 * busiest as f64 * slot);
    let left = MARGIN + gutter;
    let map = Map::new(chain, Rect::new(left, top, width - MARGIN - left, 0.0), slot, row);
    map.draw_axes(&mut canvas, words.evolution, words.visibility_axis);
    for (from, to) in map.links() {
        canvas.gap(from, to, &theme.link, 2.2);
    }
    for (node, lines) in names.iter().enumerate() {
        map.draw_component(&mut canvas, node, lines);
    }
    Ok(canvas.finish(diagram, Size { width, height: map.area.bottom() + MARGIN + 50.0 }))
}

impl ValueChain {
    /// How many components each stage holds, for each rank of the chain.
    fn occupancy(&self) -> Vec<[usize; 4]> {
        let mut occupancy = vec![[0; 4]; self.ranks.rows.len()];
        for (component, &depth) in self.components.iter().zip(&self.ranks.depth) {
            occupancy[depth][component.stage] += 1;
        }
        occupancy
    }
}

impl<'a> Map<'a> {
    /// Stands the components in `area` from its top down.
    fn new(chain: &'a ValueChain, area: Rect, slot: f64, row: f64) -> Self {
        let ranks = &chain.ranks;
        let band = area.width / STAGES.len() as f64;
        // The flattest link must clear the neighbour of its end.
        let steepness = if ranks.rows.iter().any(|row| row.len() > STAGES.len()) { 50.0 } else { 30.0 };
        let pitch = row.max(steepness * STAGES.len() as f64 * band / slot);
        let area = Rect { height: pitch * ranks.rows.len() as f64, ..area };
        let occupancy = chain.occupancy();
        let mut taken = vec![[0; 4]; ranks.rows.len()];
        let slots = chain.components.iter().zip(&ranks.depth).map(|(component, &depth)| {
            let stage = component.stage;
            let rank = taken[depth][stage];
            taken[depth][stage] += 1;
            let shift = rank as f64 - (occupancy[depth][stage] - 1) as f64 / 2.0;
            let x = area.x + (stage as f64 + 0.5) * band + shift * slot;
            Point::new(x, area.y + (depth + 1) as f64 * pitch - UNDER_DOT)
        });
        let slots: Vec<_> = slots.collect();
        let dots = cleared(ranks, &slots, slot);
        Self { chain, area, slot, pitch, slots, dots }
    }

    fn links(&self) -> impl Iterator<Item = (Point, Point)> + '_ {
        self.chain.ranks.links().map(|(from, to)| (self.dots[from], self.dots[to]))
    }

    fn draw_axes(&self, canvas: &mut Canvas, stages: [&str; 4], visibility: [&str; 2]) {
        let theme = canvas.theme;
        let Rect { x: left, y: top, .. } = self.area;
        let (right, bottom) = (self.area.right(), self.area.bottom());
        let band = self.area.width / STAGES.len() as f64;
        for (rank, name) in stages.into_iter().enumerate() {
            let x = left + rank as f64 * band;
            if rank > 0 {
                let line = format!("M{} {}V{}", num(x), num(top), num(bottom));
                canvas.dashes(&line, &theme.outline, 1.5, (6.0, 7.0));
            }
            canvas.text(name, Point::new(x + band / 2.0, bottom + 42.0), NAME, &theme.ink, Anchor::Middle);
        }
        for (name, y) in visibility.into_iter().zip([top + 18.0, bottom]) {
            canvas.text(name, Point::new(left - 18.0, y), LABEL, &theme.secondary, Anchor::End);
        }
        let origin = Point::new(left, bottom);
        for end in [Point::new(left, top), Point::new(right, bottom)] {
            canvas.link(&Link::angular(&[origin, end], 0.0, false, false));
        }
    }

    fn draw_component(&self, canvas: &mut Canvas, node: NodeId, name: &[String]) {
        let theme = canvas.theme;
        let dot = self.dots[node];
        let is_evolving = self.chain.components[node].is_evolving;
        let area = self.name_area(node, name, canvas.fonts);
        canvas.rect(area, 5.0, &theme.canvas, None);
        canvas.lines(name, Point::new(area.center().x, area.y + 22.0), LABEL, &theme.ink, Anchor::Middle);
        let (color, middle) = if is_evolving { (&theme.accent, &theme.accent) } else { (&theme.symbol, &theme.canvas) };
        if is_evolving {
            let end = Point::new(self.slots[node].x + self.slot * 0.46, dot.y);
            let arrow = Link::angular(&[Point::new(dot.x + 10.0, dot.y), end], 0.0, true, false);
            canvas.link_in(&arrow, color, 3.0);
        }
        canvas.ellipse(Rect::centered(dot, 24.0, 24.0), color);
        canvas.ellipse(Rect::centered(dot, 16.0, 16.0), middle);
    }

    /// The place of a name around its component, in its own slot, that covers the fewest links. The first ones look best.
    fn name_area(&self, node: NodeId, name: &[String], fonts: &Fonts) -> Rect {
        let (slot, dot) = (self.slots[node], self.dots[node]);
        let (width, height) = (fonts.widest(name, LABEL), name.len() as f64 * LABEL.line_height);
        let above = Rect::new(slot.x - width / 2.0 - 8.0, dot.y - height - 28.0, width + 16.0, height + 8.0);
        let aside = width / 2.0 + 18.0;
        let down = height / 2.0 + 24.0;
        let moved = dot.x - slot.x;
        let row_bottom = self.area.y + (self.chain.ranks.depth[node] + 1) as f64 * self.pitch - 6.0;
        let clears_arrow = |area: &Rect| {
            area.bottom() < dot.y - 12.0 || area.right() < dot.x || !self.chain.components[node].is_evolving
        };
        let fits = |area: &Rect| {
            area.x > self.area.x
                && area.right() < self.area.right()
                && area.bottom() < self.area.bottom()
                && area.bottom() <= row_bottom
                && area.x >= slot.x - self.slot / 2.0
                && area.right() <= slot.x + self.slot / 2.0
        };
        let covered = |area: &Rect| self.links().filter(|&(a, b)| area.inflate(2.0).hit_by(a, b)).count();
        let places = [
            (moved, 0.0),
            (0.0, 0.0),
            (moved - aside, 0.0),
            (moved + aside, 0.0),
            (moved - aside - 10.0, down),
            (moved + aside + 10.0, down),
        ];
        let areas = places.into_iter().map(|(x, y)| above.translate(x, y));
        areas.filter(|area| fits(area) && clears_arrow(area)).min_by_key(covered).unwrap_or(above)
    }
}

/// Moves the components inside their slots, away from the links that go past their row.
fn cleared(ranks: &Ranks, slots: &[Point], slot: f64) -> Vec<Point> {
    let mut dots = slots.to_vec();
    let long: Vec<_> = ranks.links().filter(|&link| ranks.is_long(link)).collect();
    // A move changes the links of the component, which can touch another one.
    for _ in 0..3 {
        let mut has_moved = false;
        for &(from, to) in &long {
            for &node in ranks.rows[ranks.depth[from] + 1..ranks.depth[to]].iter().flatten() {
                if dots[node].distance_to_segment(dots[from], dots[to]) >= CLEARANCE {
                    continue;
                }
                let best = clearest(node, slots[node], slot / 4.0, &long, &dots);
                has_moved |= best.x != dots[node].x;
                dots[node] = best;
            }
        }
        if !has_moved {
            break;
        }
    }
    dots
}

/// The place farthest from the long links, on both sides of the middle of the slot.
fn clearest(node: NodeId, middle: Point, reach: f64, long: &[(NodeId, NodeId)], dots: &[Point]) -> Point {
    let clearance = |at: &Point| {
        let others = long.iter().filter(|(from, to)| *from != node && *to != node);
        others.map(|&(from, to)| at.distance_to_segment(dots[from], dots[to])).fold(ENOUGH, f64::min)
    };
    let places = [-reach, reach, -0.5 * reach, 0.5 * reach, 0.0].map(|x| Point::new(middle.x + x, middle.y));
    places.into_iter().max_by(|a, b| clearance(a).total_cmp(&clearance(b))).unwrap_or(middle)
}
