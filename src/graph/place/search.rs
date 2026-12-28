//! Where the search starts, and how it goes from a composition to the next one.

use std::collections::HashSet;

use super::spot::{Spot, after, exchange, key, normalized};
use super::{KEPT_PER_RESTART, Pool, Problem};
use crate::graph::analysis::layers;
use crate::graph::memo::{Known, Memo};
use crate::graph::random::Random;
use crate::model::{Flow, NodeId};

/// Steps for a dozen elements. The space to explore grows faster than their number.
const STEPS: usize = 41_000;
/// Numbers of columns tried on purpose, and the cost of each column more or less.
const SHAPES: i32 = 5;
const MISSHAPEN: f64 = 30.0;

impl Problem<'_> {
    /// Starting point of a diagram with families: each one where it finds room, in declaration order.
    fn packed(&self, columns: i32) -> Vec<Spot> {
        let mut spots: Vec<Option<Spot>> = vec![None; self.spans.len()];
        for root in (0..spots.len()).filter(|&node| self.hierarchy.parents[node].is_none()) {
            let family = self.hierarchy.arrange(root, &self.hierarchy.children);
            let room = (columns - family.width).max(0);
            let anchors = (0..).flat_map(|y| (0..=room).map(move |x| (x, y)));
            let spot = |x: i32, y: i32| {
                let place = move |&(node, columns, row): &(NodeId, (i32, i32), i32)| {
                    (node, Spot { x: (columns.0 + x, columns.1 + x), y: (row + y, row + y) })
                };
                family.places.iter().map(place).collect::<Vec<_>>()
            };
            let is_free = |places: &Vec<(NodeId, Spot)>| {
                places.iter().all(|(_, own)| spots.iter().flatten().all(|other| !own.overlaps(*other)))
            };
            let found = anchors.map(|(x, y)| spot(x, y)).find(is_free).expect("there is room below");
            found.into_iter().for_each(|(node, spot)| spots[node] = Some(spot));
        }
        spots.into_iter().map(|spot| spot.expect("every element has a family")).collect()
    }

    /// Tries one random change that keeps every family together.
    fn mutate_families(&self, spots: &mut [Spot], flow: Flow, random: &mut Random) {
        const AROUND: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        let (columns, rows) = self.bounds(flow);
        let fits = |spot: &Spot| spot.x.0 >= 0 && spot.y.0 >= 0 && spot.x.1 < columns && spot.y.1 < rows;
        let family = |node: NodeId| &self.hierarchy.families[node];
        let node = random.below(spots.len());
        let mut next = spots.to_vec();
        let shift = |next: &mut [Spot], members: &[NodeId], (dx, dy): (i32, i32)| {
            members.iter().for_each(|&member| next[member] = next[member].moved(dx, dy));
        };
        let around = AROUND[random.below(4)];
        match random.below(10) {
            0..=4 => {
                let by = |target: Spot| (target.x.0 - spots[node].x.0, target.y.0 - spots[node].y.0);
                let linked = &self.neighbours[node];
                let step = match random.below(5) {
                    0 => by(Spot::single(random.below(columns as usize) as i32, random.below(rows as usize) as i32)),
                    1 | 2 if !linked.is_empty() => {
                        by(spots[node].beside(spots[linked[random.below(linked.len())]], around))
                    }
                    _ => around,
                };
                shift(&mut next, family(node), step);
            }
            // Trade places with another family.
            5..=6 => {
                let other = random.below(spots.len());
                let (own, others) = (family(node), family(other));
                if own.contains(&other) {
                    return;
                }
                let (dx, dy) = (spots[other].x.0 - spots[node].x.0, spots[other].y.0 - spots[node].y.0);
                shift(&mut next, own, (dx, dy));
                shift(&mut next, others, (-dx, -dy));
            }
            7 if !self.diagram.groups.is_empty() => {
                let group = random.below(self.diagram.groups.len());
                let members: Vec<NodeId> = (0..spots.len()).filter(|&node| self.holds(group, node)).collect();
                shift(&mut next, &members, around);
            }
            // Exchange two elements under the same one.
            _ => {
                let Some(parent) = self.hierarchy.parents[node] else { return };
                let mut children = self.hierarchy.children.clone();
                for siblings in &mut children {
                    siblings.sort_by_key(|&child| (spots[child].y, spots[child].x));
                }
                let siblings = &mut children[parent];
                let place = siblings.iter().position(|&child| child == node).expect("one of its children");
                let other = random.below(siblings.len());
                siblings.swap(place, other);
                let root = self.hierarchy.root(node);
                let members = family(node);
                let left = members.iter().map(|&member| spots[member].x.0).min().unwrap_or(0);
                for (member, (first, last), row) in self.hierarchy.arrange(root, &children).places {
                    let row = row + spots[root].y.0;
                    next[member] = Spot { x: (first + left, last + left), y: (row, row) };
                }
            }
        }
        let is_apart = |a: usize| next[a + 1..].iter().all(|other| !next[a].overlaps(*other));
        if next.iter().all(fits) && (0..next.len()).all(is_apart) {
            spots.copy_from_slice(&next);
        }
    }

    /// Starting point: one column per step of the flow, in declaration order.
    fn layered(&self) -> Vec<Spot> {
        let layer = layers(self.diagram.nodes.len(), &self.links, &self.backward);
        let mut taken = HashSet::new();
        layer
            .into_iter()
            .map(|layer| {
                let mut cell = (layer.min(self.length - 1), 0);
                while !taken.insert(cell) {
                    cell.1 += 1;
                    if cell.1 >= self.breadth {
                        cell = ((cell.0 + 1) % self.length, 0);
                    }
                }
                Spot::single(cell.0, cell.1)
            })
            .collect()
    }

    /// The steps in the order of the flow, folded into rows of `width` columns read in turn rightward and leftward.
    pub(super) fn folded(&self, width: i32) -> Option<Vec<Spot>> {
        if self.profile.fold >= self.profile.reversal {
            return None;
        }
        let layer = layers(self.spans.len(), &self.links, &self.backward);
        let last = layer.iter().copied().max().unwrap_or(0);
        if last < width {
            return None;
        }
        let members = |step: i32| (0..layer.len()).filter(|&n| layer[n] == step).collect::<Vec<_>>();
        let mut spots = vec![Spot::single(0, 0); layer.len()];
        let mut top = 0;
        for (row, first) in (0..=last).step_by(width as usize).enumerate() {
            let steps: Vec<Vec<NodeId>> = (first..=last.min(first + width - 1)).map(members).collect();
            // An even number of branches leaves the median free for the path.
            let height = |count: usize| if count.is_multiple_of(2) { 2 * count as i32 - 1 } else { count as i32 };
            let highest = steps.iter().map(|step| height(step.len())).max().unwrap_or(1);
            for (column, step) in steps.iter().enumerate() {
                let x = if row.is_multiple_of(2) { column as i32 } else { width - 1 - column as i32 };
                let apart = if step.len().is_multiple_of(2) { 2 } else { 1 };
                let start = top + (highest - height(step.len())) / 2;
                for (i, &node) in step.iter().enumerate() {
                    spots[node] = Spot::single(x, start + apart * i as i32);
                }
            }
            top += highest;
        }
        let (columns, rows) = self.bounds(Flow::Rightward);
        (width <= columns && top <= rows).then_some(spots)
    }

    /// A number of columns to try, around that of a square.
    pub(super) fn columns(&self, attempt: usize) -> i32 {
        let square = (self.diagram.nodes.len() as f64).sqrt().ceil() as i32;
        square - 1 + attempt as i32 % SHAPES
    }

    /// Simulated annealing. From a given `start`, it stays cool enough not to forget it.
    pub(super) fn anneal(
        &self,
        flow: Flow,
        start: Option<Vec<Spot>>,
        columns: Option<i32>,
        watched: bool,
        random: &mut Random,
    ) -> Pool {
        let misshapen = |spots: &[Spot]| {
            let first = spots.iter().map(|spot| spot.x.0).min().unwrap_or(0);
            let last = spots.iter().map(|spot| spot.x.1).max().unwrap_or(0);
            columns.map_or(0.0, |columns| MISSHAPEN * f64::from((last - first + 1 - columns).abs()))
        };
        let penalty = |spots: &[Spot]| misshapen(spots) + if watched { self.group_vacancy(spots) } else { 0.0 };
        let mut pool = Vec::new();
        let heat = if start.is_some() { 5.0 } else { 14.0 };
        let is_given = start.is_some();
        let is_flat = self.hierarchy.is_flat();
        let packed = || self.packed(columns.unwrap_or(self.length));
        let mut current = start.unwrap_or_else(|| if is_flat { self.layered() } else { packed() });
        if flow == Flow::Downward && !is_given && is_flat {
            current.iter_mut().for_each(|spot| *spot = spot.turned());
        }
        let mut cost = self.cost(&current, flow) + penalty(&current);
        let mut best = (cost, current.clone());
        let size = (self.diagram.nodes.len() as f64 / 12.0).max(1.0);
        let steps = (STEPS as f64 * size.powi(3)) as usize;
        let mut memo = Memo::new();
        let mut next = current.clone();
        for step in 0..steps {
            let progress = step as f64 / steps as f64;
            let temperature = heat * (1.0 - progress).powi(2) + 0.05;
            next.clone_from(&current);
            self.mutate(&mut next, flow, random);
            if next == current {
                continue;
            }
            // The highest cost that this step accepts.
            let limit = cost - temperature * random.unit().max(f64::MIN_POSITIVE).ln();
            let key = key(&next);
            let known = memo.get(key);
            let penalty = known.map_or_else(|| penalty(&next), |known| known.penalty);
            let next_cost = match known.map(|known| known.cost) {
                Some(Ok(cost)) => cost,
                Some(Err(least)) if least > limit - penalty => continue,
                _ => {
                    let cost = self.cost_within(&next, flow, limit - penalty);
                    memo.insert(key, Known { penalty, cost });
                    let Ok(cost) = cost else { continue };
                    cost
                }
            };
            if next_cost <= limit - penalty {
                std::mem::swap(&mut current, &mut next);
                cost = next_cost + penalty;
                if cost < best.0 + 8.0 && progress > 0.5 {
                    pool.push((cost, normalized(&current)));
                }
                if cost < best.0 {
                    best = (cost, current.clone());
                }
            }
        }
        pool.push((best.0, normalized(&best.1)));
        pool.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        pool.dedup();
        pool.truncate(4 * KEPT_PER_RESTART);
        pool
    }

    /// Tries one random change. A change that does not fit leaves the composition as it was.
    pub(super) fn mutate(&self, spots: &mut Vec<Spot>, flow: Flow, random: &mut Random) {
        const AROUND: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        if !self.hierarchy.is_flat() {
            return self.mutate_families(spots, flow, random);
        }
        let (columns, rows) = self.bounds(flow);
        let fits = |spot: Spot| spot.x.0 >= 0 && spot.y.0 >= 0 && spot.x.1 < columns && spot.y.1 < rows;
        if !self.shared_ends.is_empty() && random.below(16) == 0 {
            let (end, before) = &self.shared_ends[random.below(self.shared_ends.len())];
            let target = after(before.iter().map(|&node| spots[node]), flow);
            let is_free = |(n, spot): (usize, &Spot)| n == *end || !spot.overlaps(target);
            if fits(target) && spots.iter().enumerate().all(is_free) {
                spots[*end] = target;
            }
            return;
        }
        let node = random.below(spots.len());
        match random.below(12) {
            // Move one node, or trade places with the node already there.
            0..=4 => {
                let (dx, dy) = AROUND[random.below(4)];
                let target = match (random.below(6), self.neighbours[node].len()) {
                    (0, _) | (1, 0) => {
                        let (x, y) = (random.below(columns as usize), random.below(rows as usize));
                        spots[node].at(Spot::single(x as i32, y as i32))
                    }
                    // Right beside an element it is linked to.
                    (1, linked) => spots[node].beside(spots[self.neighbours[node][random.below(linked)]], (dx, dy)),
                    _ => spots[node].moved(dx, dy),
                };
                let mut inside = (0..spots.len()).filter(|&n| n != node && spots[n].overlaps(target));
                match (inside.next(), inside.next()) {
                    (None, _) if fits(target) => spots[node] = target,
                    (Some(other), None) if fits(target) => {
                        let freed = spots[other].at(spots[node]);
                        let is_free = |(n, spot): (usize, &Spot)| n == node || n == other || !spot.overlaps(freed);
                        if fits(freed) && !freed.overlaps(target) && spots.iter().enumerate().all(is_free) {
                            spots[node] = target;
                            spots[other] = freed;
                        }
                    }
                    _ => {}
                }
            }
            5..=6 => {
                let other = random.below(spots.len());
                let (a, b) = (spots[node].at(spots[other]), spots[other].at(spots[node]));
                let is_free =
                    |(n, spot): (usize, &Spot)| n == node || n == other || !(spot.overlaps(a) || spot.overlaps(b));
                if node != other && fits(a) && fits(b) && !a.overlaps(b) && spots.iter().enumerate().all(is_free) {
                    spots[node] = a;
                    spots[other] = b;
                }
            }
            // Slide a whole group.
            7 if !self.diagram.groups.is_empty() => {
                let group = random.below(self.diagram.groups.len());
                let (dx, dy) = AROUND[random.below(4)];
                let is_member = |n: usize| self.holds(group, n);
                let moved: Vec<Spot> = spots
                    .iter()
                    .enumerate()
                    .map(|(n, spot)| if is_member(n) { spot.moved(dx, dy) } else { *spot })
                    .collect();
                let collides = |a: usize, b: usize| is_member(a) && !is_member(b) && moved[a].overlaps(moved[b]);
                let count = moved.len();
                if moved.iter().all(|spot| fits(*spot)) && !(0..count).any(|a| (0..count).any(|b| collides(a, b))) {
                    *spots = moved;
                }
            }
            // Widen a node across a downward flow, or shrink it. A tall box would only waste room.
            8 | 9 if self.spans[node] > 1 && flow == Flow::Downward => {
                let mut spot = spots[node];
                let range = &mut spot.x;
                match random.below(4) {
                    0 => range.0 -= 1,
                    1 => range.1 += 1,
                    2 => range.0 += 1,
                    _ => range.1 -= 1,
                }
                let is_sound = range.0 <= range.1 && range.1 - range.0 < self.spans[node];
                let is_free = |(n, other): (usize, &Spot)| n == node || !other.overlaps(spot);
                if is_sound && fits(spot) && spots.iter().enumerate().all(is_free) {
                    spots[node] = spot;
                }
            }
            // Exchange two neighbouring rows or columns.
            10 => {
                let row = random.below(rows as usize - usize::from(rows > 1)) as i32;
                exchange(spots, row, rows, |spot| &mut spot.y);
            }
            _ => {
                let column = random.below(columns as usize - usize::from(columns > 1)) as i32;
                exchange(spots, column, columns, |spot| &mut spot.x);
            }
        }
    }
}
