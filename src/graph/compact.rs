//! Closes a finished drawing up: every distance becomes the least one between two things that face each other, wherever
//! the rows and the columns of the grid are.
//!
//! The composition does not change. What is on the left of something stays there, a straight link stays straight, and no
//! link crosses another one that it did not cross. Each direction is a system of differences, solved in turn.

use crate::drawing::geometry::{Point, Rect};
use crate::model::{Diagram, Endpoint, GroupId, NodeId};

use super::bands::straight;
use super::trunks::Trunks;

/// Times each direction is closed up: what moved across leaves room down the page.
const ROUNDS: usize = 3;
/// Rounds that bring the ends of the links together.
const PULLS: usize = 24;
/// A link that turns by less goes straight when nothing prevents it.
const JOG: f64 = 64.0;
/// Two coordinates that differ by less are the same one.
const SAME: f64 = 0.5;

/// The least distances, across the page and down it.
#[derive(Debug, Clone, Copy)]
pub struct Spacing {
    /// Between two elements, joined by a straight link or not.
    pub linked: [f64; 2],
    pub elements: [f64; 2],
    /// Between a frame and what it holds: before it, where the title is down the page, and after it.
    pub inside: [f64; 2],
    pub after: f64,
    /// Between a frame and what it does not hold.
    pub outside: f64,
    /// Between a link and an element, a frame or another link.
    pub link: f64,
    pub links: f64,
    /// Between an element and the first turn of its own link.
    pub turn: f64,
    /// Around a text, and between a label and the link of another one.
    pub text: f64,
    pub stranger: f64,
    /// What a straight dashed link takes on top: with two dashes, it reads as a broken line.
    pub dashed: f64,
}

/// What is drawn, without the way it was found.
#[derive(Debug, Clone)]
pub struct Scene {
    /// What each element fills, without the empty part of its box.
    pub nodes: Vec<Rect>,
    /// The point of each element that its straight links aim at.
    pub middles: Vec<Point>,
    pub groups: Vec<Rect>,
    pub titles: Vec<Rect>,
    pub links: Vec<Vec<Point>>,
    pub labels: Vec<Option<Rect>>,
}

impl Scene {
    fn transposed(&self) -> Self {
        let rect = |rect: &Rect| Rect::new(rect.y, rect.x, rect.height, rect.width);
        let rects = |rects: &[Rect]| rects.iter().map(rect).collect();
        Self {
            nodes: rects(&self.nodes),
            middles: self.middles.iter().map(|p| Point::new(p.y, p.x)).collect(),
            groups: rects(&self.groups),
            titles: rects(&self.titles),
            links: self.links.iter().map(|link| link.iter().map(|p| Point::new(p.y, p.x)).collect()).collect(),
            labels: self.labels.iter().map(|label| label.as_ref().map(rect)).collect(),
        }
    }
}

/// The same drawing, as tight as `spacing` allows.
pub fn close_up(diagram: &Diagram, trunks: &Trunks, spacing: &Spacing, scene: Scene) -> Scene {
    (0..ROUNDS).fold(scene, |scene, _| {
        let scene = Axis::new(diagram, trunks, spacing, scene, 0).close_up().transposed();
        Axis::new(diagram, trunks, spacing, scene, 1).close_up().transposed()
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Node(NodeId),
    /// A run of a link across the direction: the link, and its place on it.
    Run(usize, usize),
    Label(usize),
    Title(GroupId),
    Start(GroupId),
    End(GroupId),
}

/// Something that keeps its distance from the others.
#[derive(Debug, Clone, Copy)]
struct Item {
    kind: Kind,
    /// Where it stands: its first and its last coordinates.
    low: f64,
    high: f64,
    /// What it covers in the other direction.
    across: (f64, f64),
    /// What moves with it.
    body: usize,
}

/// One direction of the page. The positions of the bodies are how far they move.
struct Axis<'a> {
    diagram: &'a Diagram,
    trunks: &'a Trunks,
    spacing: &'a Spacing,
    scene: Scene,
    direction: usize,
    items: Vec<Item>,
    /// The item that holds each point of each link.
    holders: Vec<Vec<usize>>,
    /// Runs of a link that end in line.
    straightened: Vec<Bound>,
}

/// The second body moves at least `least` more than the first one.
#[derive(Debug, Clone, Copy)]
struct Bound {
    first: usize,
    second: usize,
    least: f64,
}

impl<'a> Axis<'a> {
    fn new(diagram: &'a Diagram, trunks: &'a Trunks, spacing: &'a Spacing, scene: Scene, direction: usize) -> Self {
        let mut axis = Self {
            diagram,
            trunks,
            spacing,
            scene,
            direction,
            items: Vec::new(),
            holders: Vec::new(),
            straightened: Vec::new(),
        };
        axis.collect();
        axis
    }

    fn add(&mut self, kind: Kind, (low, high): (f64, f64), across: (f64, f64)) -> usize {
        let body = self.items.len();
        self.items.push(Item { kind, low, high, across, body });
        body
    }

    /// Makes two items move together.
    fn join(&mut self, a: usize, b: usize) {
        let (kept, moved) = (self.items[a].body, self.items[b].body);
        self.items.iter_mut().filter(|item| item.body == moved).for_each(|item| item.body = kept);
    }

    fn collect(&mut self) {
        let scene = self.scene.clone();
        for (node, rect) in scene.nodes.iter().enumerate() {
            self.add(Kind::Node(node), (rect.x, rect.right()), (rect.y, rect.bottom()));
        }
        let first_group = self.items.len();
        for (group, rect) in scene.groups.iter().enumerate() {
            let across = (rect.y, rect.bottom());
            self.add(Kind::Start(group), (rect.x, rect.x), across);
            self.add(Kind::End(group), (rect.right(), rect.right()), across);
        }
        for (group, rect) in scene.titles.iter().enumerate() {
            let title = self.add(Kind::Title(group), (rect.x, rect.right()), (rect.y, rect.bottom()));
            self.join(first_group + 2 * group, title);
        }
        let edges: Vec<_> = self.diagram.edges().map(|edge| [edge.from, edge.to]).collect();
        for (link, points) in scene.links.iter().enumerate() {
            let last = points.len() - 1;
            let mut holders = vec![usize::MAX; points.len()];
            for (at, run) in points.windows(2).enumerate().filter(|(_, run)| is_upright(run)) {
                let across = (run[0].y.min(run[1].y), run[0].y.max(run[1].y));
                let item = self.add(Kind::Run(link, at), (run[0].x, run[0].x), across);
                (holders[at], holders[at + 1]) = (item, item);
            }
            for (at, end) in [(0, edges[link][0]), (last, edges[link][1])] {
                let is_run = holders[at] != usize::MAX;
                match end {
                    Endpoint::Node(node) if is_run => self.join(node, holders[at]),
                    Endpoint::Node(node) => holders[at] = node,
                    Endpoint::Group(_) if is_run => {}
                    Endpoint::Group(group) => {
                        let rect = scene.groups[group];
                        let is_end = (points[at].x - rect.right()).abs() < (points[at].x - rect.x).abs();
                        holders[at] = first_group + 2 * group + usize::from(is_end);
                    }
                }
            }
            self.holders.push(holders);
        }
        // Links that share a line keep sharing it.
        let runs: Vec<usize> = (0..self.items.len()).filter(|&at| self.run(at).is_some()).collect();
        for (i, &a) in runs.iter().enumerate() {
            for &b in &runs[i + 1..] {
                let (one, other) = (self.items[a], self.items[b]);
                let (Kind::Run(link, _), Kind::Run(second, _)) = (one.kind, other.kind) else { continue };
                let is_shared = (one.low - other.low).abs() < SAME && overlap(one.across, other.across) > SAME;
                if is_shared && self.trunks.join(link, second) {
                    self.join(a, b);
                }
            }
        }
        for (link, label) in scene.labels.iter().enumerate() {
            let Some(rect) = label else { continue };
            let item = self.add(Kind::Label(link), (rect.x, rect.right()), (rect.y, rect.bottom()));
            let at = nearest_run(&scene.links[link], *rect);
            // Beside an upright run it moves with it, along a flat one it can slide.
            if is_upright(&scene.links[link][at..at + 2]) {
                self.join(self.holders[link][at], item);
            }
        }
    }

    fn run(&self, item: usize) -> Option<(usize, usize)> {
        match self.items[item].kind {
            Kind::Run(link, at) => Some((link, at)),
            _ => None,
        }
    }

    /// Whether a link turns right after it leaves an element, or before it reaches it.
    fn turns_at(&self, node: NodeId, (link, at): (usize, usize)) -> bool {
        let holders = &self.holders[link];
        (at == 1 && holders[0] == node) || (at + 3 == holders.len() && holders[holders.len() - 1] == node)
    }

    fn is_straight(&self, a: NodeId, b: NodeId) -> bool {
        self.holders.iter().any(|holders| *holders == [a, b] || *holders == [b, a])
    }

    fn is_dashed(&self, a: NodeId, b: NodeId) -> bool {
        let ends = [Endpoint::Node(a), Endpoint::Node(b)];
        self.diagram.edges().any(|edge| edge.dashed && ends.contains(&edge.from) && ends.contains(&edge.to))
    }

    fn holds(&self, group: GroupId, kind: Kind) -> bool {
        match kind {
            Kind::Node(node) => self.diagram.group_contains(group, node),
            Kind::Start(inner) | Kind::End(inner) | Kind::Title(inner) => {
                self.diagram.ancestors(Some(inner)).skip(1).any(|outer| outer == group)
            }
            _ => false,
        }
    }

    /// The least space from `a` to `b`, which stands after it.
    fn gap(&self, a: Kind, b: Kind) -> f64 {
        let Spacing { linked, elements, inside, after, outside, link, links, turn, text, stranger, dashed } =
            *self.spacing;
        let at = self.direction;
        match (a, b) {
            (Kind::Node(a), Kind::Node(b)) if self.is_straight(a, b) => {
                linked[at] + if self.is_dashed(a, b) { dashed } else { 0.0 }
            }
            (Kind::Node(_), Kind::Node(_)) => elements[at],
            (Kind::Title(_), Kind::Run(..)) | (Kind::Run(..), Kind::Title(_)) => link,
            (Kind::Label(one), Kind::Run(other, _)) | (Kind::Run(other, _), Kind::Label(one))
                if one != other && !self.trunks.join(one, other) =>
            {
                stranger
            }
            (Kind::Label(_) | Kind::Title(_), _) | (_, Kind::Label(_) | Kind::Title(_)) => text,
            (Kind::Node(node), Kind::Run(link, at)) | (Kind::Run(link, at), Kind::Node(node))
                if self.turns_at(node, (link, at)) =>
            {
                turn
            }
            (Kind::Run(..), Kind::Run(..)) => links,
            (Kind::Run(..), _) | (_, Kind::Run(..)) => link,
            (Kind::Start(group), kind) if self.holds(group, kind) => inside[at],
            (kind, Kind::End(group)) if self.holds(group, kind) => after,
            (Kind::Start(_), _) | (_, Kind::End(_)) => 0.0,
            _ => outside,
        }
    }

    /// How close two things can be in the other direction without facing each other.
    fn reach(&self, a: Kind, b: Kind) -> f64 {
        let Spacing { linked, elements, outside, link, links, turn, text, .. } = *self.spacing;
        let across = 1 - self.direction;
        match (a, b) {
            (Kind::Node(_), Kind::Node(_)) => elements[across].min(linked[across]),
            (Kind::Label(_) | Kind::Title(_), _) | (_, Kind::Label(_) | Kind::Title(_)) => text,
            (Kind::Run(..), Kind::Run(..)) => links,
            (Kind::Run(..), Kind::Node(_)) | (Kind::Node(_), Kind::Run(..)) => link.min(turn),
            (Kind::Run(..), _) | (_, Kind::Run(..)) => link,
            _ => outside,
        }
    }

    fn bounds(&self) -> Vec<Bound> {
        let mut bounds = self.straightened.clone();
        for (i, a) in self.items.iter().enumerate() {
            for (j, b) in self.items.iter().enumerate() {
                let is_before = (a.low + a.high, i) < (b.low + b.high, j);
                if a.body == b.body || !is_before || -overlap(a.across, b.across) >= self.reach(a.kind, b.kind) {
                    continue;
                }
                let space = b.low - a.high;
                if self.is_same_link(a.kind, b.kind) && space.abs() < JOG {
                    continue;
                }
                // What is already closer stays as it is, except the ends of a dashed link that has no room for its dashes.
                let gap = self.gap(a.kind, b.kind);
                let is_short = matches!((a.kind, b.kind), (Kind::Node(a), Kind::Node(b)) if self.is_dashed(a, b));
                let least = if is_short { gap } else { gap.min(space) };
                bounds.push(Bound { first: a.body, second: b.body, least: least - space });
                if space < 0.0 {
                    bounds.push(Bound { first: b.body, second: a.body, least: 0.0 });
                }
            }
        }
        // A label stays along its run.
        for (at, item) in self.items.iter().enumerate() {
            let Kind::Label(link) = item.kind else { continue };
            let label = self.scene.labels[link].expect("only the labels that are written are items");
            let run = nearest_run(&self.scene.links[link], label);
            let (a, b) = (self.scene.links[link][run], self.scene.links[link][run + 1]);
            if item.body != at {
                continue;
            }
            let (a, b) = ((a.x, self.holders[link][run]), (b.x, self.holders[link][run + 1]));
            let (start, stop) = if a.0 < b.0 { (a, b) } else { (b, a) };
            for (first, second, space) in
                [(start.1, at, item.low - start.0), (at, stop.1, stop.0 - item.high)].into_iter()
            {
                let least = (2.0 * self.spacing.text).min(space) - space;
                bounds.push(Bound { first: self.items[first].body, second: self.items[second].body, least });
            }
        }
        bounds.sort_by_key(|bound| (bound.first, bound.second));
        bounds.dedup_by(|next, kept| {
            let is_same = (next.first, next.second) == (kept.first, kept.second);
            if is_same {
                kept.least = kept.least.max(next.least);
            }
            is_same
        });
        bounds
    }

    /// Whether two runs belong to the same link: they can come as close as they want, up to be in line.
    fn is_same_link(&self, a: Kind, b: Kind) -> bool {
        matches!((a, b), (Kind::Run(one, _), Kind::Run(other, _)) if one == other)
    }

    /// Removes the short turns, when the drawing does not get longer.
    fn straighten(&mut self) {
        let Some(mut end) = self.shortest() else { return };
        for link in 0..self.scene.links.len() {
            let points = &self.scene.links[link];
            let jogs: Vec<usize> = (0..points.len().saturating_sub(3))
                .filter(|&at| is_upright(&points[at..at + 2]) && (points[at].x - points[at + 2].x).abs() < JOG)
                .collect();
            for at in jogs {
                let (a, b) = (self.holders[link][at], self.holders[link][at + 2]);
                let by = self.scene.links[link][at].x - self.scene.links[link][at + 2].x;
                let (first, second) = (self.items[a].body, self.items[b].body);
                if first == second {
                    continue;
                }
                self.straightened.push(Bound { first, second, least: by });
                self.straightened.push(Bound { first: second, second: first, least: -by });
                match self.shortest().filter(|&longer| longer <= end + SAME) {
                    Some(longer) => end = longer,
                    None => self.straightened.truncate(self.straightened.len() - 2),
                }
            }
        }
    }

    /// The least length of the drawing, unless the bounds contradict each other.
    fn shortest(&self) -> Option<f64> {
        let bounds = self.bounds();
        let moves = self.least_moves(&bounds)?;
        Some(self.end(&moves))
    }

    /// The smallest moves, which bring everything as close to the start as possible.
    fn least_moves(&self, bounds: &[Bound]) -> Option<Vec<f64>> {
        let mut moves = vec![f64::NEG_INFINITY; self.items.len()];
        for item in &self.items {
            moves[item.body] = moves[item.body].max(-item.low);
        }
        let is_settled = settle(&mut moves, bounds, |moves, bound| {
            let least = moves[bound.first] + bound.least;
            let is_short = moves[bound.second] < least - 1e-6;
            if is_short {
                moves[bound.second] = least;
            }
            is_short
        });
        is_settled.then_some(moves)
    }

    fn end(&self, moves: &[f64]) -> f64 {
        self.items.iter().map(|item| item.high + moves[item.body]).fold(0.0, f64::max)
    }

    /// Keeps in line the elements that are, always in the same frame, and elsewhere when it costs nothing.
    fn align(&mut self) {
        let count = self.scene.nodes.len();
        let parent = |node: NodeId| self.diagram.nodes[node].parent;
        let center = |node: NodeId| self.scene.middles[node].x;
        let mut pairs: Vec<(bool, i64, NodeId, NodeId)> = Vec::new();
        for a in 0..count {
            for b in (a + 1..count).filter(|&b| (center(a) - center(b)).abs() < SAME) {
                let far = (self.scene.middles[a].y - self.scene.middles[b].y).abs();
                pairs.push((parent(a) != parent(b), far as i64, a, b));
            }
        }
        pairs.sort_unstable();
        // Stacked frames keep their common sides.
        let sides: Vec<usize> =
            (0..self.items.len()).filter(|&at| matches!(self.items[at].kind, Kind::Start(_) | Kind::End(_))).collect();
        for (i, &a) in sides.iter().enumerate() {
            for &b in &sides[i + 1..] {
                let alike = match (self.items[a].kind, self.items[b].kind) {
                    (Kind::Start(one), Kind::Start(other)) | (Kind::End(one), Kind::End(other)) => {
                        self.diagram.groups[one].parent == self.diagram.groups[other].parent
                    }
                    _ => false,
                };
                if alike && (self.items[a].low - self.items[b].low).abs() < SAME {
                    self.join(a, b);
                }
            }
        }
        let Some(mut end) = self.shortest() else { return };
        for (is_apart, _, a, b) in pairs {
            if self.items[a].body == self.items[b].body {
                continue;
            }
            let kept = self.items.clone();
            self.join(a, b);
            match self.shortest().filter(|&longer| !is_apart || longer <= end + SAME) {
                Some(longer) => end = longer,
                None => self.items = kept,
            }
        }
    }

    /// The bodies that each flat run joins.
    fn pulls(&self) -> Vec<(usize, f64, usize, f64)> {
        let mut pulls = Vec::new();
        for (points, holders) in self.scene.links.iter().zip(&self.holders) {
            for at in (0..points.len() - 1).filter(|&at| !is_upright(&points[at..at + 2])) {
                let (a, b) = (self.items[holders[at]].body, self.items[holders[at + 1]].body);
                if a != b {
                    pulls.push((a, points[at].x, b, points[at + 1].x));
                }
            }
        }
        for (group, rect) in self.scene.groups.iter().enumerate() {
            let body = |kind: Kind| self.items.iter().find(|item| item.kind == kind).map(|item| item.body);
            let ends = body(Kind::Start(group)).zip(body(Kind::End(group)));
            // A frame is as tight as it can be: nothing pulls harder.
            pulls.extend(ends.into_iter().flat_map(|(a, b)| std::iter::repeat_n((a, rect.x, b, rect.right()), 8)));
        }
        pulls
    }

    /// What moves as a whole: each body, then each frame with all that it holds.
    fn clusters(&self) -> Vec<Vec<bool>> {
        let count = self.items.len();
        let mut clusters: Vec<Vec<bool>> = Vec::new();
        for body in
            (0..count).filter(|&body| self.items[body].body == body || self.items.iter().any(|i| i.body == body))
        {
            clusters.push((0..count).map(|other| other == body).collect());
        }
        for rect in &self.scene.groups {
            let is_inside = |item: &Item| {
                item.low >= rect.x - SAME
                    && item.high <= rect.right() + SAME
                    && item.across.0 >= rect.y - SAME
                    && item.across.1 <= rect.bottom() + SAME
            };
            let mut cluster = vec![false; count];
            self.items.iter().filter(|item| is_inside(item)).for_each(|item| cluster[item.body] = true);
            clusters.push(cluster);
        }
        clusters
    }

    /// How far a cluster can go back and forth from where it is.
    fn freedom(&self, cluster: &[bool], moves: &[f64], bounds: &[Bound], end: f64) -> (f64, f64) {
        let mut freedom = (f64::NEG_INFINITY, f64::INFINITY);
        for item in self.items.iter().filter(|item| cluster[item.body]) {
            freedom.0 = freedom.0.max(-item.low - moves[item.body]);
            freedom.1 = freedom.1.min(end - item.high - moves[item.body]);
        }
        for bound in bounds {
            let spare = moves[bound.second] - moves[bound.first] - bound.least;
            match (cluster[bound.first], cluster[bound.second]) {
                (true, false) => freedom.1 = freedom.1.min(spare),
                (false, true) => freedom.0 = freedom.0.max(-spare),
                _ => {}
            }
        }
        (freedom.0.min(0.0), freedom.1.max(0.0))
    }

    /// Brings the ends of the links together, within the shortest drawing.
    fn relax(&self, bounds: &[Bound], moves: &mut [f64], end: f64) {
        let (pulls, clusters) = (self.pulls(), self.clusters());
        for _ in 0..PULLS {
            let mut has_moved = false;
            for cluster in &clusters {
                let wish = |&(a, from, b, to): &(usize, f64, usize, f64)| {
                    let way = to + moves[b] - from - moves[a];
                    match (cluster[a], cluster[b]) {
                        (true, false) => Some(way),
                        (false, true) => Some(-way),
                        _ => None,
                    }
                };
                let mut wishes: Vec<f64> = pulls.iter().filter_map(wish).collect();
                if wishes.is_empty() {
                    continue;
                }
                wishes.sort_by(f64::total_cmp);
                let (low, high) = (wishes[(wishes.len() - 1) / 2], wishes[wishes.len() / 2]);
                let freedom = self.freedom(cluster, moves, bounds, end);
                let by = 0.0_f64.clamp(low, high).clamp(freedom.0, freedom.1);
                if by.abs() > SAME {
                    has_moved = true;
                    moves.iter_mut().zip(cluster).filter(|(_, is_in)| **is_in).for_each(|(own, _)| *own += by);
                }
            }
            if !has_moved {
                break;
            }
        }
    }

    /// Leaves the same air on both sides of what a frame holds.
    fn center(&self, bounds: &[Bound], moves: &mut [f64], end: f64) {
        let mut groups: Vec<GroupId> = (0..self.scene.groups.len()).collect();
        groups.sort_by_key(|&group| std::cmp::Reverse(self.diagram.group_depth(group)));
        let place = |kind: Kind| self.items.iter().find(|item| item.kind == kind);
        for group in groups {
            let mut content: Option<(f64, f64)> = None;
            let mut cluster = vec![false; self.items.len()];
            for item in self.items.iter().filter(|item| self.holds(group, item.kind)) {
                cluster[item.body] = true;
                let (low, high) = (item.low + moves[item.body], item.high + moves[item.body]);
                content = Some(content.map_or((low, high), |(a, b)| (a.min(low), b.max(high))));
            }
            let sides = place(Kind::Start(group)).zip(place(Kind::End(group)));
            let (Some((low, high)), Some((start, stop))) = (content, sides) else { continue };
            if cluster[start.body] || cluster[stop.body] {
                continue;
            }
            let before = low - start.low - moves[start.body] - self.spacing.inside[self.direction];
            let after = stop.low + moves[stop.body] - high - self.spacing.after;
            let freedom = self.freedom(&cluster, moves, bounds, end);
            let by = ((after - before) / 2.0).clamp(freedom.0, freedom.1);
            moves.iter_mut().zip(&cluster).filter(|(_, is_in)| **is_in).for_each(|(own, _)| *own += by);
        }
    }

    fn close_up(mut self) -> Scene {
        self.align();
        self.straighten();
        let bounds = self.bounds();
        let Some(mut moves) = self.least_moves(&bounds) else { return self.scene };
        let end = self.end(&moves);
        self.relax(&bounds, &mut moves, end);
        self.center(&bounds, &mut moves, end);
        self.moved(&moves)
    }

    /// Everything where its body brings it, on whole units.
    fn moved(self, moves: &[f64]) -> Scene {
        let Self { mut scene, items, holders, .. } = self;
        let by = |item: usize| moves[items[item].body].round();
        for (link, holders) in holders.iter().enumerate() {
            for (point, &holder) in scene.links[link].iter_mut().zip(holders) {
                point.x += by(holder);
            }
        }
        for (at, item) in items.iter().enumerate() {
            match item.kind {
                Kind::Node(node) => {
                    scene.nodes[node].x += by(at);
                    scene.middles[node].x += by(at);
                }
                Kind::Title(group) => scene.titles[group].x += by(at),
                Kind::Label(link) => scene.labels[link].as_mut().expect("it is written").x += by(at),
                Kind::Start(group) => {
                    scene.groups[group].x += by(at);
                    scene.groups[group].width -= by(at);
                }
                Kind::End(group) => scene.groups[group].width += by(at),
                Kind::Run(..) => {}
            }
        }
        scene.links.iter_mut().for_each(straight);
        scene
    }
}

fn is_upright(run: &[Point]) -> bool {
    (run[0].x - run[1].x).abs() < SAME
}

/// The length that two intervals share, negative when they are apart.
fn overlap(a: (f64, f64), b: (f64, f64)) -> f64 {
    a.1.min(b.1) - a.0.max(b.0)
}

/// The run of a link that a label stands along.
fn nearest_run(link: &[Point], label: Rect) -> usize {
    let center = label.center();
    let far = |run: &[Point]| {
        let half = if is_upright(run) { label.width } else { label.height } / 2.0;
        (center.distance_to_segment(run[0], run[1]) - half).max(0.0)
    };
    let runs = link.windows(2).enumerate().map(|(at, run)| (at, far(run)));
    runs.min_by(|a, b| a.1.total_cmp(&b.1)).map_or(0, |(at, _)| at)
}

/// Applies every bound until nothing moves. Returns whether it ends: bounds that contradict each other never do.
fn settle(moves: &mut [f64], bounds: &[Bound], apply: impl Fn(&mut [f64], &Bound) -> bool) -> bool {
    (0..=moves.len()).any(|_| bounds.iter().filter(|bound| apply(moves, bound)).count() == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPACING: Spacing = Spacing {
        linked: [40.0, 56.0],
        elements: [32.0, 36.0],
        inside: [24.0, 56.0],
        after: 24.0,
        outside: 28.0,
        link: 20.0,
        links: 16.0,
        turn: 32.0,
        text: 10.0,
        stranger: 22.0,
        dashed: 16.0,
    };

    /// Elements of 100 by 100 around these points, and links between them.
    fn closed(source: &str, middles: &[(f64, f64)], links: Vec<Vec<Point>>) -> Scene {
        let diagram = crate::language::parser::parse(source).unwrap();
        let middles: Vec<Point> = middles.iter().map(|&(x, y)| Point::new(x, y)).collect();
        let scene = Scene {
            nodes: middles.iter().map(|&middle| Rect::centered(middle, 100.0, 100.0)).collect(),
            middles,
            groups: Vec::new(),
            titles: Vec::new(),
            labels: vec![None; links.len()],
            links,
        };
        close_up(&diagram, &Trunks::new(&diagram), &SPACING, scene)
    }

    #[test]
    fn a_straight_link_gets_the_least_length_and_stays_straight() {
        let link = vec![Point::new(100.0, 50.0), Point::new(600.0, 50.0)];
        let scene =
            closed("architecture \"T\"\nservice a\nservice b\na -> b", &[(50.0, 50.0), (650.0, 50.0)], vec![link]);
        assert_eq!(scene.nodes[1].x - scene.nodes[0].right(), 40.0);
        assert_eq!(scene.links[0], [Point::new(100.0, 50.0), Point::new(140.0, 50.0)]);
    }

    #[test]
    fn a_dashed_link_keeps_the_room_of_its_dashes() {
        let link = vec![Point::new(100.0, 50.0), Point::new(600.0, 50.0)];
        let scene =
            closed("architecture \"T\"\nservice a\nservice b\na ..> b", &[(50.0, 50.0), (650.0, 50.0)], vec![link]);
        assert_eq!(scene.nodes[1].x - scene.nodes[0].right(), 56.0);
    }

    #[test]
    fn what_is_already_tight_does_not_move() {
        let link = vec![Point::new(100.0, 50.0), Point::new(130.0, 50.0)];
        let scene =
            closed("architecture \"T\"\nservice a\nservice b\na -> b", &[(50.0, 50.0), (180.0, 50.0)], vec![link]);
        assert_eq!(scene.nodes[1].x, 130.0);
    }
}
