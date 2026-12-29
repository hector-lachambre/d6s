//! Topological routing: which tracks each link runs through, before anything has a size.
//!
//! Links are searched one after the other on the track grid with a cost that favours straight, short
//! and uncrossed paths, then rerouted until none can improve against the others.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};

use super::analysis::{hubs, parallels, passages};
use super::families::node_links;
use super::tracks::{Area, Axis, Range, TrackGrid};
use super::trunks::Trunks;
use crate::drawing::geometry::Side;
use crate::elements::shapes::keeps_own_size;
use crate::model::{Diagram, Endpoint, Flow, NodeId, Role};

const BEND: u32 = 40;
/// Bends that the search tells apart when each one costs twice as much as the one before it. The next ones cost the same.
const ESCALATION: usize = 4;
const CROSSING: u32 = 160;
const TURNING: u32 = 20;
const SHARED_LANE: u32 = 4;
const SIDEWAYS_EXIT: u32 = 34;
const AWAY_EXIT: u32 = 90;
const SHARED_SIDE: u32 = 6;
const SHARED_VERTEX: u32 = 900;
const TITLE_STRIP: u32 = 60;
const OFF_AXIS: u32 = 60;
const UNMATCHED: u32 = 50;
/// Each step out of a group that holds both ends.
const EXCURSION: u32 = 30;
const MISALIGNED: u32 = 45;
/// An element between two columns is reached by the side where the other end is, not from above.
const BETWEEN: u32 = 10;
const WANDERING: u32 = 30;
const WRONG_GATE: u32 = 400;
/// A branch that leaves its trunk, or that reaches it by another side than the others.
const STRAY: u32 = 3000;
const PASSES: usize = 4;

/// The tiles a link goes through, and the sides it leaves from and arrives at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    pub tiles: Vec<(usize, usize)>,
    /// Direction of travel when entering each tile, then when leaving the last one.
    pub directions: Vec<Side>,
}

impl Route {
    pub fn exit(&self) -> Side {
        self.directions[0]
    }

    pub fn entry(&self) -> Side {
        self.directions[self.directions.len() - 1].opposite()
    }

    pub fn bends(&self) -> usize {
        self.directions.windows(2).filter(|pair| pair[0] != pair[1]).count()
    }
}

/// How many links already use a tile, per orientation.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Usage {
    horizontal: u32,
    vertical: u32,
    turning: u32,
}

struct Router<'a> {
    diagram: &'a Diagram,
    grid: &'a TrackGrid,
    width: usize,
    height: usize,
    /// The tracks that each element keeps for itself.
    bodies: Vec<Area>,
    hubs: Vec<usize>,
    /// Pairs of links that lead to parallel elements from the same one, or from them to the same one.
    branches: HashSet<(usize, usize)>,
    /// The side by which the process enters each parallel step, and the one by which it leaves.
    gates: Vec<Option<(Side, Side)>>,
    blocked: Vec<bool>,
    title_strip: Vec<bool>,
    /// Where the title of a group is written when nothing is in the way.
    title_corner: Vec<bool>,
    usage: Vec<Usage>,
    /// Links that are the way in or out of a group, through one of its discs.
    passing: Vec<usize>,
    trunks: Trunks,
    /// What the link that is searched has to join, when it is the branch of a trunk.
    trunk: Option<Trunk>,
    /// Whether it has to: other links only save on the parts that they share.
    is_branch: bool,
    /// Whether the links keep to the gates.
    gated: bool,
    /// Whether each bend of a link costs twice as much as the one before it.
    escalates: bool,
    /// The last searches of each link.
    searched: Vec<Vec<Searched>>,
    scratch: Scratch,
}

/// A search, and all that its result depends on: the same surroundings lead to the same route.
struct Searched {
    taken: TakenSides,
    gated: bool,
    /// The tiles that it went over, as they were.
    surroundings: Vec<(usize, Usage)>,
    route: Route,
}

/// Searches remembered for each link.
const REMEMBERED: usize = 8;

/// The lists of a search, kept from one link to the next.
#[derive(Default)]
struct Scratch {
    best: Vec<u32>,
    previous: Vec<u32>,
    goals: Vec<u32>,
    queue: BinaryHeap<Reverse<(u32, u32)>>,
}

/// The way of the other branches: each tile, with the direction of travel.
#[derive(Default)]
struct Trunk {
    steps: HashSet<(usize, Side)>,
    /// The last tile, under the element that they reach.
    door: Option<usize>,
}

/// What a way of routing the links puts before the rest.
#[derive(Debug, Clone, Default)]
pub struct Preference {
    /// Two links that want the same side of an element settle it in the favour of the first one: these ones, in order.
    first: Vec<usize>,
    /// Parallel steps are entered by one side and left by the other, so that no link crosses another between them.
    gated: bool,
}

/// The usual routes, then the ones found with other preferences.
pub fn alternatives(diagram: &Diagram, grid: &TrackGrid, usual: Vec<Route>) -> Vec<Vec<Route>> {
    // A link with a single turn, or none, already has one of the best ways.
    let turns = |route: &Route| route.directions.windows(2).filter(|pair| pair[0] != pair[1]).count();
    let mut router = Router::new(diagram, grid);
    let mut route = |preference: Preference| router.route(preference);
    let entered = route(Preference { first: Vec::new(), gated: true }).filter(|routes| *routes != usual);
    let gated = entered.is_some();
    let base = entered.as_ref().unwrap_or(&usual);
    let detours = (0..base.len()).filter(|&link| turns(&base[link]) > 1);
    let others: Vec<_> = detours.filter_map(|link| route(Preference { first: vec![link], gated })).collect();
    let mut found = vec![usual];
    for routes in entered.into_iter().chain(others) {
        if !found.contains(&routes) {
            found.push(routes);
        }
    }
    found
}

/// The routes found when each link that turns more than once chooses before the others, and before it the ones of `first`.
pub fn promotions(
    diagram: &Diagram,
    grid: &TrackGrid,
    routes: &[Route],
    first: &[usize],
) -> Vec<(Vec<usize>, Vec<Route>)> {
    let mut router = Router::new(diagram, grid);
    let links = (0..routes.len()).filter(|&link| routes[link].bends() > 1 && !first.contains(&link));
    let mut found: Vec<(Vec<usize>, Vec<Route>)> = Vec::new();
    for link in links {
        for order in [[first, &[link]].concat(), [&[link], first].concat()] {
            let Some(routes) = router.route(Preference { first: order.clone(), gated: false }) else { continue };
            if !found.iter().any(|(_, known)| *known == routes) {
                found.push((order, routes));
            }
        }
    }
    found
}

/// Routes every link. `None` when one of them has no way through.
pub fn route(diagram: &Diagram, grid: &TrackGrid, preference: Preference) -> Option<Vec<Route>> {
    Router::new(diagram, grid).route(preference)
}

impl Router<'_> {
    fn route(&mut self, preference: Preference) -> Option<Vec<Route>> {
        let router = self;
        let diagram = router.diagram;
        router.usage.fill(Usage::default());
        router.gates.fill(None);
        router.gated = preference.gated;
        if preference.gated {
            router.set_gates();
        }
        let edges: Vec<_> = diagram.edges().collect();
        let areas: Vec<_> = edges.iter().map(|edge| (router.area(edge.from), router.area(edge.to))).collect();
        // Short links have the least freedom, so they choose first.
        let mut order: Vec<usize> = (0..edges.len()).collect();
        let rank = |e: usize| preference.first.iter().position(|&first| first == e).unwrap_or(preference.first.len());
        order.sort_by_key(|&e| (rank(e), distance(areas[e].0, areas[e].1), e));

        let links = node_links(diagram);
        let mut routes: Vec<Option<Route>> = vec![None; edges.len()];
        for _ in 0..PASSES {
            let before = routes.clone();
            for &e in &order {
                if let Some(route) = &routes[e] {
                    router.count(route, false);
                }
                router.trunk = router.trunk_of(e, &routes);
                router.is_branch = router.trunks.of(e).is_some();
                let sides = router.taken_sides(&edges, &routes, e);
                let discs = if router.passing.contains(&e) { [Some(links[e].0), Some(links[e].1)] } else { [None; 2] };
                let route = match router.known_route(e, &sides) {
                    Some(route) => route,
                    None => {
                        let route = router.search(edges[e].from, edges[e].to, &sides, discs)?;
                        router.remember(e, sides, &route);
                        route
                    }
                };
                router.count(&route, true);
                routes[e] = Some(route);
            }
            if routes == before {
                break;
            }
        }
        routes.into_iter().collect()
    }
}

/// Whether each side of an element has a single point for the links.
fn is_pointed(role: Role) -> bool {
    role == Role::Decision || role.is_disc()
}

fn distance(a: Area, b: Area) -> usize {
    let gap = |a: super::tracks::Range, b: super::tracks::Range| {
        b.first.saturating_sub(a.last) + a.first.saturating_sub(b.last)
    };
    gap(a.x, b.x) + gap(a.y, b.y)
}

/// For both ends of a link: the cost of the links already on each side, and the side its parallel branch uses there.
type TakenSides = [([u32; 4], Option<Side>); 2];

impl<'a> Router<'a> {
    fn new(diagram: &'a Diagram, grid: &'a TrackGrid) -> Self {
        let (width, height) = (grid.x.tracks.len(), grid.y.tracks.len());
        let body = |(id, node)| grid.body(id, keeps_own_size(node));
        let bodies: Vec<Area> = diagram.nodes.iter().enumerate().map(body).collect();
        let mut blocked = vec![false; width * height];
        for area in &bodies {
            for y in area.y.first..=area.y.last {
                for x in area.x.first..=area.x.last {
                    blocked[y * width + x] = true;
                }
            }
        }
        let links = node_links(diagram);
        let parallels = parallels(diagram, &links);
        let is_branch = |&(i, j): &(usize, usize)| {
            let ((a, b), (c, d)) = (links[i], links[j]);
            let paired = |x: usize, y: usize| parallels.contains(&(x.min(y), x.max(y)));
            (a == c && paired(b, d)) || (b == d && paired(a, c))
        };
        let pairs = (0..links.len()).flat_map(|i| (i + 1..links.len()).map(move |j| (i, j)));
        let branches = pairs.filter(is_branch).collect();
        let mut title_strip = vec![false; width * height];
        let mut title_corner = vec![false; width * height];
        for group in 0..diagram.groups.len() {
            let area = grid.group(group);
            for x in area.x.first..=area.x.last {
                title_strip[area.y.first * width + x] = true;
            }
            for x in area.x.first..=area.x.last {
                title_corner[area.y.first * width + x] = true;
                if grid.x.is_cell(x) {
                    break;
                }
            }
        }
        Self {
            diagram,
            grid,
            width,
            height,
            bodies,
            hubs: hubs(diagram),
            branches,
            gates: vec![None; diagram.nodes.len()],
            blocked,
            title_strip,
            title_corner,
            usage: vec![Usage::default(); width * height],
            passing: passages(diagram).into_iter().flat_map(|(before, after)| [before, after]).collect(),
            trunks: Trunks::new(diagram),
            trunk: None,
            is_branch: false,
            gated: false,
            escalates: diagram.traits().weights.escalating_bends,
            searched: std::iter::repeat_with(Vec::new).take(links.len()).collect(),
            scratch: Scratch::default(),
        }
    }

    /// Parallel steps in a column are entered from the side of the step before them, those in a row from above or
    /// below.
    fn set_gates(&mut self) {
        let links = node_links(self.diagram);
        for (a, b) in parallels(self.diagram, &links) {
            let Some(&(before, _)) = links.iter().find(|link| link.1 == a) else { continue };
            let (own, other, before) = (self.grid.nodes[a], self.grid.nodes[b], self.grid.nodes[before]);
            let facing = |own: Range, before: Range, sides: (Side, Side)| {
                let after = (before.last < own.first).then_some(sides);
                after.or((before.first > own.last).then_some((sides.1, sides.0)))
            };
            let gate = if own.x == other.x {
                facing(own.x, before.x, (Side::Left, Side::Right))
            } else if own.y == other.y {
                facing(own.y, before.y, (Side::Top, Side::Bottom))
            } else {
                None
            };
            (self.gates[a], self.gates[b]) = (gate, gate);
        }
    }

    fn trunk_of(&self, link: usize, routes: &[Option<Route>]) -> Option<Trunk> {
        let mut trunk = Trunk::default();
        let others = routes.iter().enumerate().filter(|&(other, _)| other != link && self.trunks.join(other, link));
        for route in others.filter_map(|(_, route)| route.as_ref()) {
            let tiles = route.tiles.iter().map(|&(x, y)| y * self.width + x);
            trunk.door = tiles.clone().next_back();
            trunk.steps.extend(tiles.zip(route.directions.iter().copied()));
        }
        (self.trunks.of(link).is_some() || trunk.door.is_some()).then_some(trunk)
    }

    /// A branch goes up from its element, and reaches the bottom of the other one where the others do.
    fn branch_cost(&self, (x, y): (usize, usize), side: Side, is_exit: bool) -> u32 {
        let Some(trunk) = self.trunk.as_ref().filter(|_| self.is_branch) else { return 0 };
        let is_expected = side == if is_exit { Side::Top } else { Side::Bottom };
        let is_shared = is_exit || trunk.door.is_none_or(|door| door == y * self.width + x);
        if is_expected && is_shared { 0 } else { STRAY }
    }

    fn gate_cost(&self, endpoint: Endpoint, side: Side, is_exit: bool) -> u32 {
        let Endpoint::Node(node) = endpoint else { return 0 };
        let gate = self.gates[node].map(|(entry, exit)| if is_exit { exit } else { entry });
        if gate.is_none_or(|gate| gate == side) { 0 } else { WRONG_GATE }
    }

    fn area(&self, endpoint: Endpoint) -> Area {
        match endpoint {
            Endpoint::Node(node) => self.bodies[node],
            Endpoint::Group(group) => self.grid.group(group),
        }
    }

    /// The innermost group that holds both ends.
    fn shared_group(&self, from: Endpoint, to: Endpoint) -> Option<Area> {
        let around = |end: Endpoint| {
            let parent = match end {
                Endpoint::Node(node) => self.diagram.nodes[node].parent,
                Endpoint::Group(group) => self.diagram.groups[group].parent,
            };
            self.diagram.ancestors(parent)
        };
        around(from).find(|&group| around(to).any(|other| other == group)).map(|group| self.grid.group(group))
    }

    fn count(&mut self, route: &Route, add: bool) {
        for (i, &(x, y)) in route.tiles.iter().enumerate() {
            let usage = &mut self.usage[y * self.width + x];
            let (entering, leaving) = (route.directions[i], route.directions[i + 1]);
            let counter = if entering != leaving {
                &mut usage.turning
            } else if entering.is_horizontal() {
                &mut usage.horizontal
            } else {
                &mut usage.vertical
            };
            *counter = if add { *counter + 1 } else { *counter - 1 };
        }
    }

    /// What the other links that hold each side of both ends cost.
    fn taken_sides(&self, edges: &[&crate::model::Edge], routes: &[Option<Route>], current: usize) -> TakenSides {
        let mut taken = [([0; 4], None); 2];
        let others = |&(e, _): &(usize, &Option<Route>)| e != current && !self.trunks.join(e, current);
        for (e, route) in routes.iter().enumerate().filter(others) {
            let Some(route) = route else { continue };
            for (endpoint, side) in [(edges[e].from, route.exit()), (edges[e].to, route.entry())] {
                for (slot, own) in [edges[current].from, edges[current].to].into_iter().enumerate() {
                    if own == endpoint {
                        taken[slot].0[side as usize] += self.share_cost(own);
                        if self.branches.contains(&(e.min(current), e.max(current))) {
                            taken[slot].1 = Some(side);
                        }
                    }
                }
            }
        }
        taken
    }

    /// The cost of a side of an element that another link already holds.
    fn share_cost(&self, endpoint: Endpoint) -> u32 {
        let is_pointed = matches!(endpoint, Endpoint::Node(node) if is_pointed(self.diagram.nodes[node].role));
        if is_pointed { SHARED_VERTEX } else { SHARED_SIDE }
    }

    /// The route that a search would find again, when nothing changed where the last ones went.
    fn known_route(&self, link: usize, taken: &TakenSides) -> Option<Route> {
        if self.trunk.is_some() {
            return None;
        }
        let is_same = |searched: &&Searched| {
            let is_unchanged = |&(tile, usage): &(usize, Usage)| self.usage[tile] == usage;
            searched.gated == self.gated && searched.taken == *taken && searched.surroundings.iter().all(is_unchanged)
        };
        self.searched[link].iter().rev().find(is_same).map(|searched| searched.route.clone())
    }

    /// Keeps the search that just ended. A branch also depends on its trunk, so it is never kept.
    fn remember(&mut self, link: usize, taken: TakenSides, route: &Route) {
        if self.trunk.is_some() {
            return;
        }
        let is_reached = |sides: &[u32]| sides.iter().any(|&cost| cost != u32::MAX);
        let plane = 4 * self.usage.len();
        let is_reached = |tile: usize| self.scratch.best.chunks(plane).any(|sides| is_reached(&sides[4 * tile..][..4]));
        let surroundings = self.usage.iter().copied().enumerate().filter(|&(tile, _)| is_reached(tile)).collect();
        let searched = &mut self.searched[link];
        if searched.len() == REMEMBERED {
            searched.remove(0);
        }
        searched.push(Searched { taken, gated: self.gated, surroundings, route: route.clone() });
    }

    /// `inner` holds the elements inside both ends that the link should be in line with, when they are groups.
    fn search(
        &mut self,
        from: Endpoint,
        to: Endpoint,
        taken: &TakenSides,
        inner: [Option<NodeId>; 2],
    ) -> Option<Route> {
        let (source, target) = (self.area(from), self.area(to));
        let ends = [source, target];
        // A state is a tile and a direction, and the bends on the way to it when their number matters.
        let plane = self.width * self.height * 4;
        let levels = if self.escalates { ESCALATION } else { 1 };
        let Scratch { mut best, mut previous, mut goals, mut queue } = std::mem::take(&mut self.scratch);
        for (list, states) in [(&mut best, plane * levels), (&mut previous, plane * levels), (&mut goals, plane)] {
            list.clear();
            list.resize(states, u32::MAX);
        }
        queue.clear();
        let index = |x: usize, y: usize, side: Side| (y * self.width + x) * 4 + side as usize;
        let home = self.shared_group(from, to).filter(|_| self.grid.flow.is_none());
        let is_in = |range: Range, track: usize| (range.first..=range.last).contains(&track);
        let excursion = |x: usize, y: usize| match home {
            Some(area) if !is_in(area.x, x) || !is_in(area.y, y) => EXCURSION,
            _ => 0,
        };

        for side in Side::ALL {
            let cost = self.side_cost(from, source, target, side, &taken[0]) + self.gate_cost(from, side, true);
            for (x, y) in self.doors(from, side) {
                let state = index(x, y, side);
                let cost = cost
                    + self.enter_cost(x, y, side)
                    + self.wander_cost(x, y, side, ends)
                    + excursion(x, y)
                    + self.misaligned(inner[0], (x, y), side)
                    + self.branch_cost((x, y), side, true);
                if !self.blocked[y * self.width + x] && cost < best[state] {
                    best[state] = cost;
                    queue.push(Reverse((cost, state as u32)));
                }
            }
        }
        for side in Side::ALL {
            let cost = self.side_cost(to, target, source, side, &taken[1]) + self.gate_cost(to, side, false);
            for (x, y) in self.doors(to, side) {
                goals[index(x, y, side.opposite())] =
                    cost + self.misaligned(inner[1], (x, y), side) + self.branch_cost((x, y), side, false);
            }
        }

        let mut goal: Option<(u32, usize, Side)> = None;
        while let Some(Reverse((cost, state))) = queue.pop() {
            let state = state as usize;
            if goal.is_some_and(|(total, ..)| total <= cost) {
                break;
            }
            if cost > best[state] {
                continue;
            }
            let (level, place) = (state / plane, state % plane);
            // With fewer bends and a lower cost, another way already does better from here.
            if (0..level).any(|fewer| best[fewer * plane + place] <= cost) {
                continue;
            }
            let direction = Side::ALL[place % 4];
            let (x, y) = (place / 4 % self.width, place / 4 / self.width);
            for next in Side::ALL {
                if next == direction.opposite() {
                    continue;
                }
                let turn = if next == direction { 0 } else { (BEND << level) + self.turn_cost(x, y) };
                let level = if next == direction { level } else { (level + 1).min(levels - 1) };
                let turn = turn + self.pass_cost(x, y, direction, next);
                let arrival = goals[index(x, y, next)];
                if arrival != u32::MAX && goal.is_none_or(|(total, ..)| cost + turn + arrival < total) {
                    goal = Some((cost + turn + arrival, state, next));
                }
                let Some((nx, ny)) = self.neighbour(x, y, next) else { continue };
                if self.blocked[ny * self.width + nx] {
                    continue;
                }
                let total = cost
                    + turn
                    + self.enter_cost(nx, ny, next)
                    + self.wander_cost(nx, ny, next, ends)
                    + excursion(nx, ny);
                let state_next = level * plane + index(nx, ny, next);
                if total < best[state_next] {
                    best[state_next] = total;
                    previous[state_next] = state as u32;
                    queue.push(Reverse((total, state_next as u32)));
                }
            }
        }

        let found = goal.map(|(_, state, last)| {
            let mut tiles = Vec::new();
            let mut directions = vec![last];
            let mut state = state as u32;
            while state != u32::MAX {
                let at = state as usize % plane;
                tiles.push((at / 4 % self.width, at / 4 / self.width));
                directions.push(Side::ALL[at % 4]);
                state = previous[state as usize];
            }
            (tiles, directions)
        });
        self.scratch = Scratch { best, previous, goals, queue };
        let (mut tiles, mut directions) = found?;
        tiles.reverse();
        directions.reverse();
        Some(Route { tiles, directions })
    }

    /// A group is entered in line with its initial disc, and left in line with its final one.
    fn misaligned(&self, inner: Option<NodeId>, (x, y): (usize, usize), side: Side) -> u32 {
        let is_out = |node: NodeId| {
            let Area { x: columns, y: rows } = self.bodies[node];
            let (range, track) = if side.is_horizontal() { (rows, y) } else { (columns, x) };
            !(range.first..=range.last).contains(&track)
        };
        if inner.is_some_and(is_out) { MISALIGNED } else { 0 }
    }

    fn neighbour(&self, x: usize, y: usize, side: Side) -> Option<(usize, usize)> {
        let (dx, dy) = side.step();
        let (x, y) = (x.checked_add_signed(dx)?, y.checked_add_signed(dy)?);
        (x < self.width && y < self.height).then_some((x, y))
    }

    /// Tiles from which a link can touch a side of an endpoint. A box over several cells also has the lanes
    /// between them.
    fn doors(&self, endpoint: Endpoint, side: Side) -> Vec<(usize, usize)> {
        let area = self.area(endpoint);
        let fills_its_cells = matches!(endpoint, Endpoint::Node(node) if !keeps_own_size(&self.diagram.nodes[node]));
        let across = |range: Range, axis: &Axis| -> Vec<usize> {
            // In the middle of several cells, a box that keeps its own size may not reach any of the others.
            if !fills_its_cells && matches!(endpoint, Endpoint::Node(_)) {
                return vec![range.middle()];
            }
            (range.first..=range.last).filter(|&track| fills_its_cells || axis.is_cell(track)).collect()
        };
        match side {
            Side::Right => across(area.y, &self.grid.y).into_iter().map(|y| (area.x.last + 1, y)).collect(),
            Side::Left => across(area.y, &self.grid.y).into_iter().map(|y| (area.x.first - 1, y)).collect(),
            Side::Bottom => across(area.x, &self.grid.x).into_iter().map(|x| (x, area.y.last + 1)).collect(),
            Side::Top => across(area.x, &self.grid.x).into_iter().map(|x| (x, area.y.first - 1)).collect(),
        }
    }

    fn enter_cost(&self, x: usize, y: usize, side: Side) -> u32 {
        let tile = y * self.width + x;
        if self.trunk.as_ref().is_some_and(|trunk| trunk.steps.contains(&(tile, side))) {
            return 1;
        }
        let usage = self.usage[tile];
        let (axis, track, along, across) = if side.is_horizontal() {
            (&self.grid.x, x, usage.horizontal, usage.vertical)
        } else {
            (&self.grid.y, y, usage.vertical, usage.horizontal)
        };
        let length = match (axis.is_cell(track), side.is_horizontal()) {
            (true, true) => 24,
            (true, false) => 14,
            (false, _) => 8,
        };
        let on_title = if side.is_horizontal() { self.title_strip[tile] } else { self.title_corner[tile] };
        let strip = if on_title { TITLE_STRIP } else { 0 };
        let crossing = if self.grid.flow.is_some() { 0 } else { CROSSING * across };
        length + strip + crossing + SHARED_LANE * along + TURNING * usage.turning
    }

    /// A link crosses the lanes on its way, but only runs along those of its two ends.
    fn wander_cost(&self, x: usize, y: usize, side: Side, ends: [Area; 2]) -> u32 {
        let holds = |range: Range, track: usize| range.first <= track && track <= range.last;
        let (lanes, track, across): (_, _, fn(&Area) -> Range) = match self.grid.flow {
            Some(Flow::Rightward) if side.is_horizontal() => (&self.grid.y.groups, y, |area| area.y),
            Some(Flow::Downward) if !side.is_horizontal() => (&self.grid.x.groups, x, |area| area.x),
            _ => return 0,
        };
        let is_foreign = |lane: &Range| !ends.iter().any(|end| holds(*lane, across(end).first));
        if lanes.iter().any(|lane| holds(*lane, track) && is_foreign(lane)) { WANDERING } else { 0 }
    }

    /// In a swimlane, several links often reach an element by the same side. The one that turns to join the others
    /// runs beside them: only a link that goes straight on is sure to cross them.
    fn pass_cost(&self, x: usize, y: usize, direction: Side, next: Side) -> u32 {
        if self.grid.flow.is_none() {
            return 0;
        }
        let usage = self.usage[y * self.width + x];
        let across = if direction.is_horizontal() { usage.vertical } else { usage.horizontal };
        if next == direction { 2 * CROSSING * across } else { TURNING * across }
    }

    fn turn_cost(&self, x: usize, y: usize) -> u32 {
        let usage = self.usage[y * self.width + x];
        SHARED_LANE * (usage.horizontal + usage.vertical + usage.turning)
    }

    /// Leaving toward the other end is natural, leaving sideways or away from it is not.
    fn side_cost(
        &self,
        endpoint: Endpoint,
        own: Area,
        other: Area,
        side: Side,
        taken: &([u32; 4], Option<Side>),
    ) -> u32 {
        let toward = match side {
            Side::Right => other.x.first > own.x.last,
            Side::Left => other.x.last < own.x.first,
            Side::Bottom => other.y.first > own.y.last,
            Side::Top => other.y.last < own.y.first,
        };
        let away = match side {
            Side::Right => other.x.last < own.x.first,
            Side::Left => other.x.first > own.x.last,
            Side::Bottom => other.y.last < own.y.first,
            Side::Top => other.y.first > own.y.last,
        };
        let direction = match (toward, away) {
            (true, _) => 0,
            (_, true) => AWAY_EXIT,
            _ => SIDEWAYS_EXIT,
        };
        // Parallel branches meet an element on the same side, or face each other.
        let between = if self.stands_beside(endpoint, other, side) { BETWEEN } else { 0 };
        let is_matched = taken.1.is_none_or(|branch| branch.is_horizontal() == side.is_horizontal());
        let unmatched = if is_matched { 0 } else { UNMATCHED };
        direction + between + unmatched + taken.0[side as usize] + self.off_axis(endpoint, own, other, side)
    }

    /// Whether `side` faces along the columns, or the rows, that an element stands between, and the other end is in one of them.
    fn stands_beside(&self, endpoint: Endpoint, other: Area, side: Side) -> bool {
        let Endpoint::Node(node) = endpoint else { return false };
        let (cells, body) = (self.grid.nodes[node], self.bodies[node]);
        let (cells, body, other) =
            if side.is_horizontal() { (cells.y, body.y, other.y) } else { (cells.x, body.x, other.x) };
        let is_in = |range: Range| range.first <= other.first && other.last <= range.last;
        is_in(cells) && !is_in(body)
    }

    /// The neighbours of a hub at its corners go above or below it, and those beside it use its sides.
    fn off_axis(&self, endpoint: Endpoint, own: Area, other: Area, side: Side) -> u32 {
        if !matches!(endpoint, Endpoint::Node(node) if self.hubs.contains(&node)) {
            return 0;
        }
        let cells = |a: Range, b: Range, axis: &Axis| {
            let between = if b.first > a.last { a.last..b.first } else { b.last.min(a.first)..a.first };
            between.filter(|&track| axis.is_cell(track)).count()
        };
        let beside = cells(own.x, other.x, &self.grid.x) >= cells(own.y, other.y, &self.grid.y);
        if beside == side.is_horizontal() { 0 } else { OFF_AXIS }
    }
}
