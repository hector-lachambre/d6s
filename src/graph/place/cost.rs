//! How good a composition looks, estimated without drawing it.

use std::collections::{BTreeSet, HashSet};

use super::Problem;
use super::occupancy::{Joints, Occupancy, holes};
use super::spot::{Spot, extent, joint, middle, steps};
use crate::drawing::geometry::{Point, Rect};
use crate::elements::shapes::keeps_own_size;
use crate::graph::profile::excess;
use crate::model::{Diagram, Endpoint, Flow, GroupId, Node, NodeId, Role};

/// Cost of a child that does not stand under its parent.
const INVERTED: f64 = 400.0;
/// Cost of two elements under the same one that do not read in the order of the source.
const DISORDER: f64 = 1.0;
/// Cost of a branch that a shared end does not stand after, and of each half cell between this end and their middle, or
/// the main path.
const EARLY: f64 = 40.0;
const OFF_CENTER: f64 = 10.0;
/// Cost of a numbered step that is before the previous one across or down the page, and of one that is before it in both
/// directions.
const ASIDE_IN_ORDER: f64 = 20.0;
const BACK_IN_ORDER: f64 = 110.0;
/// Cost of a way through a disc that the eye would not follow.
const MISREAD: f64 = 36.0;

/// What never changes about a group while its elements move.
pub(super) struct Frame {
    members: Vec<NodeId>,
    /// Members that are not in a subgroup.
    direct: Vec<NodeId>,
    outsiders: Vec<NodeId>,
    /// Groups declared after this one, and not inside it.
    unrelated: Vec<GroupId>,
    /// Elements outside, once for each link with a member.
    guests: Vec<NodeId>,
    /// Links between two elements outside.
    foreign: Vec<(NodeId, NodeId)>,
}

impl Frame {
    pub(super) fn new(diagram: &Diagram, links: &[(NodeId, NodeId)], group: GroupId) -> Self {
        let holds = |node: NodeId| diagram.group_contains(group, node);
        let (members, outsiders): (Vec<_>, Vec<_>) = (0..diagram.nodes.len()).partition(|&node| holds(node));
        let guest = |&(from, to): &(NodeId, NodeId)| match (holds(from), holds(to)) {
            (true, false) => Some(to),
            (false, true) => Some(from),
            _ => None,
        };
        let is_nested = |other: GroupId| diagram.ancestors(Some(other)).any(|ancestor| ancestor == group);
        Self {
            direct: members.iter().copied().filter(|&node| diagram.nodes[node].parent == Some(group)).collect(),
            members,
            outsiders,
            unrelated: (group + 1..diagram.groups.len()).filter(|&other| !is_nested(other)).collect(),
            guests: links.iter().filter_map(guest).collect(),
            foreign: links.iter().copied().filter(|&(from, to)| !holds(from) && !holds(to)).collect(),
        }
    }
}

impl Problem<'_> {
    /// Estimated cost of a composition, in the unit of one step away from a straight, forward link.
    pub(super) fn cost(&self, spots: &[Spot], flow: Flow) -> f64 {
        self.cost_within(spots, flow, f64::INFINITY).unwrap_or_else(|cost| cost)
    }

    /// The share of the cost that stands for lengths, bends, crossings and proportions.
    pub(super) fn measured(&self, spots: &[Spot]) -> f64 {
        let length = |&(from, to): &(NodeId, NodeId)| {
            let (dx, dy) = (steps(spots[from].x, spots[to].x).abs(), steps(spots[from].y, spots[to].y).abs());
            let askew = if dx != 0 && dy != 0 { self.profile.askew } else { 0.0 };
            askew + 3.0 * f64::from(dx.min(dy)) + 6.0 * f64::from((dx.max(dy) - 1).max(0))
        };
        let joints = Joints::new(&self.links, spots);
        self.links.iter().map(length).sum::<f64>()
            + self.profile.crossing * self.crossings(&joints) as f64
            + self.profile.obstacle * self.nodes_crossed(spots, &joints, &Occupancy::new(spots)) as f64
            + self.stray_resources(spots)
            + self.proportions(spots)
            + width_cost(spots)
            + self.widened(spots)
    }

    /// A hole over a sixth of the page makes the drawing look unfinished.
    fn vacancy(&self, occupancy: &Occupancy) -> f64 {
        self.profile.vacancy * (occupancy.void_within(None) - 1.0 / 6.0).max(0.0)
    }

    /// Pairs of elements under the same one that are not in the order of the source.
    fn disorder(&self, spots: &[Spot]) -> usize {
        let place = |node: NodeId| (spots[node].y, spots[node].x);
        let swapped = |siblings: &Vec<NodeId>| {
            let after = |(at, &node): (usize, &NodeId)| {
                siblings[at + 1..].iter().filter(|&&other| place(other) < place(node)).count()
            };
            siblings.iter().enumerate().map(after).sum::<usize>()
        };
        self.hierarchy.children.iter().map(swapped).sum()
    }

    /// Same for the groups.
    pub(super) fn group_vacancy(&self, spots: &[Spot]) -> f64 {
        let occupancy = Occupancy::new(spots);
        let cover = |frame: &Frame| frame.members.iter().map(|&node| spots[node]).reduce(Spot::union);
        let hole = |group: Spot| (occupancy.void_within(Some(group)) - 0.15).max(0.0);
        self.profile.group_vacancy * self.frames.iter().filter_map(cover).map(hole).sum::<f64>()
    }

    fn widened(&self, spots: &[Spot]) -> f64 {
        let extra = |(node, spot): (&Node, &Spot)| self.profile.widening(node) * f64::from(spot.x.1 - spot.x.0);
        self.diagram.nodes.iter().zip(spots).map(extra).sum()
    }

    /// The cost of a composition or, as soon as it is past `limit`, what it costs at least: every term adds to it.
    pub(super) fn cost_within(&self, spots: &[Spot], flow: Flow, limit: f64) -> Result<f64, f64> {
        let turned: Vec<Spot>;
        // From here on, the flow goes along x.
        let read = if flow == Flow::Downward {
            turned = spots.iter().map(|spot| spot.turned()).collect();
            &turned
        } else {
            spots
        };
        let mut cost = 0.0;
        for (link, (&(from, to), &backward)) in self.links.iter().zip(&self.backward).enumerate() {
            let (dx, dy) = (steps(read[from].x, read[to].x), steps(read[from].y, read[to].y));
            cost += 3.0 * f64::from(dy.abs());
            cost += if dx != 0 && dy != 0 { self.profile.askew } else { 0.0 };
            // Reading goes down as well as right, so going up is the exception.
            cost += if dx == 0 && dy < 0 && !backward { 9.0 } else { 0.0 };
            // The way to an element that only leads back is already the way back.
            let backward = backward || (dx < 0 && self.returning[link]);
            cost += match (dx, backward) {
                (0, _) => 3.5 + 4.0 * f64::from((dy.abs() - 1).max(0)),
                (1.., false) => 6.0 * f64::from(dx - 1),
                (..0, true) => 1.5 * f64::from(-dx - 1),
                (-1, false) if dy == 0 => self.profile.fold,
                (_, false) => self.profile.reversal + 6.0 * f64::from(-dx),
                (_, true) => 8.0 * f64::from(dx),
            };
        }
        if cost > limit {
            return Err(cost);
        }
        cost += 6.0 * self.asymmetry(read);
        cost += self.broken_twins(read)
            + self.uneven_parallels(spots)
            + self.broken_ranks(spots)
            + self.misled(read)
            + self.stray_resources(spots)
            + self.opening(read)
            + self.spine(read)
            + self.unlike_groups(read);
        if cost > limit {
            return Err(cost);
        }
        cost += self.scattering(read)
            + self.climbs(spots)
            + self.misplaced_ends(spots)
            + self.reversed_steps(spots)
            + self.misreadings(spots)
            + self.eccentricity(spots)
            + self.proportions(spots)
            + width_cost(spots)
            + self.widened(spots);
        let is_inverted = |&&(child, parent): &&(NodeId, NodeId)| spots[parent].y.0 >= spots[child].y.0;
        cost += INVERTED * self.inherited.iter().filter(is_inverted).count() as f64;
        cost += DISORDER * self.disorder(spots) as f64;
        if cost > limit {
            return Err(cost);
        }
        let joints = Joints::new(&self.links, read);
        let occupancy = Occupancy::new(read);
        // The terms that take the longest come last.
        let terms: [&dyn Fn() -> f64; 6] = [
            &|| self.vacancy(&occupancy),
            &|| 4.0 * occupancy.empty_blocks() as f64 + 5.0 * occupancy.sparse_lines() as f64,
            &|| self.profile.crossing * self.crossings(&joints) as f64,
            &|| self.stretching(read),
            &|| {
                let price = self.profile.obstacle + self.profile.interposed;
                price * self.nodes_crossed(read, &joints, &occupancy) as f64
            },
            &|| self.framing(spots),
        ];
        for term in terms {
            if cost > limit {
                return Err(cost);
            }
            cost += term();
        }
        if cost <= limit { Ok(cost) } else { Err(cost) }
    }

    /// Links that cut each other. Two links that share an element meet there, which is no crossing.
    fn crossings(&self, joints: &Joints) -> usize {
        let Joints { from_x, from_y, to_x, to_y } = joints;
        let count = self.links.len();
        let mut crossings = 0;
        // Written without branches on small integers, so that several pairs are tested at once.
        for i in 0..count {
            let (ax, ay, bx, by) = (from_x[i], from_y[i], to_x[i], to_y[i]);
            let side =
                |px: i16, py: i16, qx: i16, qy: i16, rx: i16, ry: i16| (qx - px) * (ry - py) - (qy - py) * (rx - px);
            let opposite = |a: i16, b: i16| ((a < 0) & (b > 0)) | ((a > 0) & (b < 0));
            let others = from_x[i + 1..].iter().zip(&from_y[i + 1..]).zip(to_x[i + 1..].iter().zip(&to_y[i + 1..]));
            let found: i16 = others
                .zip(&self.disjoint[i * count + i + 1..(i + 1) * count])
                .map(|(((&cx, &cy), (&dx, &dy)), &disjoint)| {
                    let apart = opposite(side(ax, ay, bx, by, cx, cy), side(ax, ay, bx, by, dx, dy));
                    let across = opposite(side(cx, cy, dx, dy, ax, ay), side(cx, cy, dx, dy, bx, by));
                    i16::from(disjoint & apart & across)
                })
                .sum();
            crossings += found as usize;
        }
        crossings
    }

    /// Elements that the straight line of a link would go through.
    fn nodes_crossed(&self, spots: &[Spot], joints: &Joints, occupancy: &Occupancy) -> usize {
        let crossed = |(link, &(from, to)): (usize, &(NodeId, NodeId))| {
            let (a, b) = joints.of(link);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            // The line passes at less than 0.4 cell of the middle of this one.
            let on_the_way = |x: i32, y: i32| {
                let (px, py) = (2 * x - a.0, 2 * y - a.1);
                let along = px * dx + py * dy;
                let off = (px * dy - py * dx).abs();
                along > 0 && along < dx * dx + dy * dy && 10 * off < 8 * dx.abs().max(dy.abs())
            };
            // Such cells lie between both ends, given in half cells.
            let between = |a: i32, b: i32| (a.min(b) + 1).div_euclid(2)..=a.max(b).div_euclid(2);
            let cells = between(a.1, b.1).flat_map(|y| between(a.0, b.0).map(move |x| (x, y)));
            let is_crossed = |&(x, y): &(i32, i32)| {
                let Some(node) = occupancy.at(x, y) else { return false };
                // A wide element counts once, for its first cell on the way.
                let is_first = || {
                    let Spot { x: columns, y: rows } = spots[node];
                    let mut own = (rows.0..=rows.1).flat_map(|y| (columns.0..=columns.1).map(move |x| (x, y)));
                    own.find(|&(x, y)| on_the_way(x, y)) == Some((x, y))
                };
                node != from && node != to && on_the_way(x, y) && (spots[node].extra() == 0 || is_first())
            };
            cells.filter(is_crossed).count()
        };
        self.links.iter().enumerate().map(crossed).sum()
    }

    /// Interchangeable links should mirror each other, or one would look more important.
    fn broken_twins(&self, spots: &[Spot]) -> f64 {
        let offset = |link: usize| {
            let (from, to) = self.links[link];
            (middle(spots[to].x) - middle(spots[from].x), middle(spots[to].y) - middle(spots[from].y))
        };
        let mirrored = |(a, b): &&(usize, usize)| {
            let (a, b) = (offset(*a), offset(*b));
            (a.0 == b.0 && a.1 == -b.1) || (a.1 == b.1 && a.0 == -b.0)
        };
        self.profile.twins * self.twins.iter().filter(|pair| !mirrored(pair)).count() as f64
    }

    /// The flow starts at the top left, then goes forward or down.
    /// What an element leads to in one group reads best on a single row or column.
    fn broken_ranks(&self, spots: &[Spot]) -> f64 {
        let lines = |rank: &Vec<NodeId>| {
            let count = |line: fn(&Spot) -> (i32, i32)| {
                rank.iter().map(|&node| line(&spots[node]).0).collect::<BTreeSet<_>>().len()
            };
            count(|spot| spot.x).min(count(|spot| spot.y))
        };
        60.0 * self.ranks.iter().map(|rank| lines(rank) - 1).sum::<usize>() as f64
    }

    /// A resource stands in line with the only element that uses it.
    fn stray_resources(&self, spots: &[Spot]) -> f64 {
        let askew = |&&(owner, resource): &&(NodeId, NodeId)| {
            steps(spots[owner].x, spots[resource].x) != 0 && steps(spots[owner].y, spots[resource].y) != 0
        };
        14.0 * self.resources.iter().filter(askew).count() as f64
    }

    /// The straight way out of an element leads to its destination, not to a loop back to an earlier element.
    fn misled(&self, spots: &[Spot]) -> f64 {
        let straight = |link: usize| {
            let (from, to) = self.links[link];
            steps(spots[from].y, spots[to].y) == 0 && steps(spots[from].x, spots[to].x) > 0
        };
        30.0 * self.loops.iter().filter(|&&(back, on)| straight(back) && !straight(on)).count() as f64
    }

    /// Parallel elements stand side by side, between what comes before and what comes after.
    fn uneven_parallels(&self, spots: &[Spot]) -> f64 {
        let cost = |&(a, b): &(NodeId, NodeId)| {
            let between = |line: fn(&Spot) -> (i32, i32)| {
                steps(line(&spots[a]), line(&spots[b])) == 0
                    && self.links.iter().all(|&(from, to)| {
                        let (joins, other) = if to == a { (true, from) } else { (from == a, to) };
                        let away = steps(line(&spots[a]), line(&spots[other]));
                        !joins || (to == a && away < 0) || (from == a && away > 0)
                    })
            };
            // What they share stands on their median, so that both branches weigh the same.
            let line: fn(&Spot) -> (i32, i32) = match (between(|spot| spot.x), between(|spot| spot.y)) {
                (true, _) => |spot| spot.y,
                (_, true) => |spot| spot.x,
                _ => return 150.0,
            };
            let median = middle(line(&spots[a])) + middle(line(&spots[b]));
            let shared = self.links.iter().filter_map(|&(from, to)| match a {
                a if a == from => Some(to),
                a if a == to => Some(from),
                _ => None,
            });
            50.0 * shared.filter(|&other| 2 * middle(line(&spots[other])) != median).count() as f64
        };
        self.parallels.iter().map(cost).sum()
    }

    fn opening(&self, spots: &[Spot]) -> f64 {
        let left = spots.iter().map(|spot| spot.x.0).min().unwrap_or(0);
        let top = spots.iter().map(|spot| spot.y.0).min().unwrap_or(0);
        let origin = spots[self.origin];
        let away = 3.0 * f64::from(origin.x.0 - left) + 4.0 * f64::from(origin.y.0 - top);
        let start = self.profile.corner * away;
        let turns = self.opening.iter().map(|&link| {
            let (from, to) = self.links[link];
            match (steps(spots[from].x, spots[to].x), steps(spots[from].y, spots[to].y)) {
                (1.., _) => 0.0,
                (0, 0..) => 1.0,
                (..0, _) => 12.0,
                (0, _) => 8.0,
            }
        });
        3.0 * (start + turns.sum::<f64>())
    }

    /// The members of a family stay next to each other.
    fn scattering(&self, spots: &[Spot]) -> f64 {
        let apart = |&(a, b, attraction): &(NodeId, NodeId, f64)| {
            let (dx, dy) = (steps(spots[a].x, spots[b].x).abs(), steps(spots[a].y, spots[b].y).abs());
            // Out of line, they do not read as a family even when they touch.
            let askew = if dx > 0 && dy > 0 { 1 } else { 0 };
            attraction * f64::from((dx + dy - 1).max(0) + askew)
        };
        self.relatives.iter().map(apart).sum()
    }

    /// A wide element is only worth it when several straight links leave from the same side.
    fn stretching(&self, spots: &[Spot]) -> f64 {
        let cost = |(node, spot): (NodeId, &Spot)| {
            let straight = |other: NodeId| other != node && steps(spot.y, spots[other].y) == 0;
            let ends = self.links.iter().zip(self.diagram.edges()).filter_map(|(&(from, to), edge)| match node {
                // A link to a group does not start from the element itself.
                n if edge.from == Endpoint::Node(n) => Some(to),
                n if edge.to == Endpoint::Node(n) => Some(from),
                _ => None,
            });
            let joined: HashSet<NodeId> = ends.filter(|&other| straight(other)).collect();
            // One link on each side would only hide a bend inside the box.
            let before = joined.iter().filter(|&&other| spots[other].x.0 < spot.x.0).count();
            let idle = (spot.extra() + 1 - before.max(joined.len() - before) as i32).max(0);
            // A lone link meets a wide element in its middle, unless the other one is wide too.
            let aside = |before: bool| {
                let mut side = joined.iter().filter(|&&other| (spots[other].x.0 < spot.x.0) == before);
                match (side.next(), side.next()) {
                    (Some(&other), None) if spots[other].extra() == 0 => {
                        (middle(spots[other].y) - middle(spot.y)).abs()
                    }
                    _ => 0,
                }
            };
            2.5 * f64::from(spot.extra()) + 80.0 * f64::from(idle) + 12.0 * f64::from(aside(true) + aside(false))
        };
        // An element that keeps its own size does not grow with its cells.
        let is_wide = |&(node, spot): &(NodeId, &Spot)| spot.extra() > 0 && !keeps_own_size(&self.diagram.nodes[node]);
        spots.iter().enumerate().filter(is_wide).map(cost).sum()
    }

    /// A hub stands in the middle of the page.
    fn eccentricity(&self, spots: &[Spot]) -> f64 {
        let (columns, rows) = extent(spots);
        let away = |&hub: &NodeId| {
            let (dx, dy) = (middle(spots[hub].x) - middle(columns), middle(spots[hub].y) - middle(rows));
            // As many neighbours on each side, so that the links spread around it.
            let mut balance = (0, 0);
            for &(from, to) in self.links.iter().filter(|&&(from, to)| from == hub || to == hub) {
                let other = if from == hub { to } else { from };
                balance.0 += steps(spots[hub].x, spots[other].x).signum();
                balance.1 += steps(spots[hub].y, spots[other].y).signum();
            }
            30.0 * f64::from(dx.abs() + dy.abs()) + 12.0 * f64::from(balance.0.abs() + balance.1.abs())
        };
        self.hubs.iter().map(away).sum()
    }

    /// The main path goes down or across the page, never up.
    fn climbs(&self, spots: &[Spot]) -> f64 {
        let goes_up = |&&link: &&usize| {
            let (from, to) = self.links[link];
            steps(spots[from].y, spots[to].y) < 0
        };
        self.profile.climb * self.spine.iter().filter(goes_up).count() as f64
    }

    /// A numbered step comes after the previous one, whether the page is read by rows or by columns.
    fn reversed_steps(&self, spots: &[Spot]) -> f64 {
        let cost = |&(before, after): &(NodeId, NodeId)| {
            let across = steps(spots[before].x, spots[after].x);
            let down = steps(spots[before].y, spots[after].y);
            match (across.min(down) < 0, across.max(down) > 0) {
                (false, _) => 0.0,
                (true, true) => ASIDE_IN_ORDER,
                (true, false) => BACK_IN_ORDER,
            }
        };
        self.in_order.iter().map(cost).sum()
    }

    /// An end that several branches reach stands after all of them, down or across the page: in the middle, or in line with
    /// the main path.
    fn misplaced_ends(&self, spots: &[Spot]) -> f64 {
        type Line = fn(&Spot) -> (i32, i32);
        let cost = |(end, before): &(NodeId, Vec<NodeId>)| {
            let toward = |along: Line, across: Line| {
                let early = before.iter().filter(|&&node| steps(along(&spots[node]), along(&spots[*end])) <= 0).count();
                let middles = before.iter().map(|&node| middle(across(&spots[node])));
                let (low, high) = middles.fold((i32::MAX, i32::MIN), |(low, high), at| (low.min(at), high.max(at)));
                let place = 2 * middle(across(&spots[*end]));
                let away = |axis: i32| f64::from((place - axis).abs()) / 2.0;
                let main = self.spine.last().map(|&link| self.links[link]).filter(|link| link.1 == *end);
                let off_path = main.map_or(f64::INFINITY, |(from, _)| away(2 * middle(across(&spots[from]))));
                EARLY * early as f64 + OFF_CENTER * away(low + high).min(off_path)
            };
            toward(|spot| spot.y, |spot| spot.x).min(toward(|spot| spot.x, |spot| spot.y))
        };
        self.shared_ends.iter().map(cost).sum()
    }

    /// The way through a disc of a group is in line with what is outside, without turning back. What only looks like its
    /// next step, because the arrow into the disc points at it, costs as much as turning back.
    fn misreadings(&self, spots: &[Spot]) -> f64 {
        let step = |link: usize| {
            let (from, to) = self.links[link];
            [steps(spots[from].x, spots[to].x).signum(), steps(spots[from].y, spots[to].y).signum()]
        };
        let misread = |&(before, after): &(usize, usize)| {
            let [into, out] = [before, after].map(step);
            let is_start = self.diagram.nodes[self.links[after].0].role == Role::Start;
            let turns_back = (0..2).any(|axis| into[axis] * out[axis] < 0);
            let is_askew = |step: [i32; 2]| step[0] != 0 && step[1] != 0;
            let is_rival =
                |&link: &usize| link != after && self.links[link].0 == self.links[after].0 && step(link) == into;
            // The arrow at the edge of the group points at the disc, not at an element in front of it.
            let (from, to) = self.links[if is_start { before } else { after }];
            let is_hidden = (0..spots.len())
                .any(|node| node != from && node != to && spots[node].is_between(spots[from], spots[to]));
            let rivals = (0..self.links.len()).filter(is_rival).count();
            let misleading = usize::from(turns_back) + usize::from(is_hidden) + rivals;
            // Another way in leads to the same disc, and not to the element that its arrow would point at.
            let disc = self.links[after].0;
            let group = self.diagram.nodes[disc].parent.expect("a passage goes through the disc of a group");
            let faces = |from: NodeId, node: NodeId| {
                let aligned = steps(spots[from].x, spots[node].x) == 0 || steps(spots[from].y, spots[node].y) == 0;
                node != disc && aligned && self.diagram.group_contains(group, node)
            };
            let strays = (0..self.links.len())
                .filter(|&link| {
                    is_start && link != before && self.links[link].1 == disc && {
                        let [x, y] = step(link);
                        x != 0 && y != 0 && (0..spots.len()).any(|node| faces(self.links[link].0, node))
                    }
                })
                .count();
            // The arrow of the disc itself is the shortest one, and has no reason to turn.
            let own = if is_start { out } else { into };
            2 * (misleading + usize::from(is_askew(own))) + strays + usize::from(is_askew(into) || is_askew(out))
        };
        MISREAD * self.passages.iter().map(misread).sum::<usize>() as f64
    }

    /// The main path is a straight line, as far as possible.
    fn spine(&self, spots: &[Spot]) -> f64 {
        let is_straight = |&&link: &&usize| {
            let (from, to) = self.links[link];
            steps(spots[from].y, spots[to].y) == 0
        };
        self.profile.spine * (self.spine.len() - self.spine.iter().filter(is_straight).count()) as f64
    }

    /// Two groups that play the same part have the same composition, and are lined up.
    fn unlike_groups(&self, spots: &[Spot]) -> f64 {
        let cost = |(a, b): &(Vec<NodeId>, Vec<NodeId>)| {
            let shift = |i: usize| {
                let (a, b) = (spots[a[i]], spots[b[i]]);
                (b.x.0 - a.x.0, b.y.0 - a.y.0)
            };
            let first = shift(0);
            let moved = (1..a.len()).filter(|&i| shift(i) != first).count();
            30.0 * moved as f64 + if first.0 != 0 && first.1 != 0 { 100.0 } else { 0.0 }
        };
        self.alike.iter().map(cost).sum()
    }

    /// Distance between each node and the middle of what it leads to, or of what leads to it.
    fn asymmetry(&self, spots: &[Spot]) -> f64 {
        // Sum of the rows of the neighbours after and before each element, and how many there are.
        let mut rows = vec![[(0, 0); 2]; spots.len()];
        for (&(from, to), backward) in self.links.iter().zip(&self.backward) {
            if !backward && steps(spots[from].x, spots[to].x) != 0 {
                for (side, this, other) in [(0, from, to), (1, to, from)] {
                    let (sum, count) = rows[this][side];
                    rows[this][side] = (sum + middle(spots[other].y), count + 1);
                }
            }
        }
        let off_center = |(spot, rows): (&Spot, &[(i32, i32); 2])| {
            let away = |&(sum, count): &(i32, i32)| {
                if count > 1 {
                    (f64::from(sum) / f64::from(count) - f64::from(middle(spot.y))).abs() / 2.0
                } else {
                    0.0
                }
            };
            rows.iter().map(away).sum::<f64>()
        };
        spots.iter().zip(&rows).map(off_center).sum()
    }

    /// Frames that hold strangers, overlap, or read as empty boxes.
    fn framing(&self, spots: &[Spot]) -> f64 {
        let around = |frame: &Frame| {
            let member = |&node: &NodeId| spots[node];
            frame.members.iter().map(member).reduce(Spot::union).expect("the parser refuses empty groups")
        };
        let covers: Vec<Spot> = self.frames.iter().map(around).collect();
        let mut entries = 0;
        let mut through = 0;
        for (frame, cover) in self.frames.iter().zip(&covers) {
            // The title is written above the only column, right where the link goes down.
            let enters = |&&above: &&NodeId| {
                let above = spots[above];
                above.y.1 < cover.y.0 && above.x.0 <= cover.x.0 && cover.x.0 <= above.x.1
            };
            if cover.x.0 == cover.x.1 {
                entries += frame.guests.iter().filter(enters).count();
            }
            // A link that goes through a frame seems to have something to do with it.
            let goes_through = |&&(from, to): &&(NodeId, NodeId)| {
                let (a, b) = joint(spots[from], spots[to]);
                let apart = |a: i32, b: i32, range: (i32, i32)| a.max(b) < 2 * range.0 || a.min(b) > 2 * range.1;
                if apart(a.0, b.0, cover.x) || apart(a.1, b.1, cover.y) {
                    return false;
                }
                let point = |(x, y): (i32, i32)| Point::new(f64::from(x), f64::from(y));
                let edges = |(low, high): (i32, i32)| (2.0 * f64::from(low) - 0.8, 2.0 * f64::from(high - low) + 1.6);
                let ((left, width), (top, height)) = (edges(cover.x), edges(cover.y));
                Rect::new(left, top, width, height).hit_by(point(a), point(b))
            };
            through += frame.foreign.iter().filter(goes_through).count();
        }
        let mut cost = self.profile.top_entry * entries as f64 + 10.0 * through as f64;
        for (frame, cover) in self.frames.iter().zip(&covers) {
            let strangers = frame.outsiders.iter().filter(|&&node| cover.overlaps(spots[node])).count();
            let overlaps = frame.unrelated.iter().filter(|&&other| cover.overlaps(covers[other])).count();
            cost += self.profile.intrusion * (strangers + overlaps) as f64;
            cost += 15.0 * f64::from(holes(&frame.direct, *cover, spots));
            let members: i32 = frame.members.iter().map(|&node| spots[node].area()).sum();
            cost += 1.2 * f64::from(cover.area() - members);
            // Below this density a frame reads as an empty box.
            cost += 30.0 * (0.55 - f64::from(members) / f64::from(cover.area())).max(0.0);
        }
        cost
    }

    /// A diagram is read on a screen or on a page: long strips are penalised.
    fn proportions(&self, spots: &[Spot]) -> f64 {
        let ((left, right), (top, bottom)) = extent(spots);
        let (columns, rows) = (f64::from(right - left + 1), f64::from(bottom - top + 1));
        let ratio = (columns * 320.0 + 96.0) / (rows * 224.0 + 176.0);
        let covered: i32 = spots.iter().map(|s| (s.x.1 - s.x.0 + 1) * (s.y.1 - s.y.0 + 1)).sum();
        1.6 * (columns * rows - f64::from(covered)) + 30.0 * excess(ratio, self.profile.ratio)
    }
}

/// A wide diagram ends up with small texts on a page: the same rule as the final score, on usual columns.
fn width_cost(spots: &[Spot]) -> f64 {
    const COLUMN: f64 = 320.0;
    let ((left, right), _) = extent(spots);
    crate::graph::width_cost(COLUMN * f64::from(right - left + 1))
}
