//! Composition: which cells each node covers.
//!
//! No single heuristic composes well for every diagram, so this stage works like a procedural
//! generator. It anneals many compositions from a fixed seed against a cheap estimate of the final
//! quality and returns the best distinct ones. The caller draws each of them for real and keeps the
//! winner. Same source, same seed, same result.

mod cost;
mod occupancy;
mod search;
mod spot;

use std::collections::HashSet;

use super::analysis::{
    HUB, alike_groups, backward_links, hubs, in_order, loops, members, neighbours_of, parallels, passages, ranks,
    resources, returning, shared_ends, spine, twins,
};
use super::families::{Families, node_links};
use super::profile::Profile;
use super::random::Random;
use super::trunks::{Hierarchy, is_branch};
use crate::elements::shapes::keeps_own_size;
use crate::model::{Cells, Diagram, Flow, GroupId, NodeId};
use cost::Frame;
use spot::{Spot, normalized, to_cells};

/// Half of them read rightward, the other half downward.
const RESTARTS: usize = 32;
const KEPT_PER_RESTART: usize = 5;
/// How much worse than its origin the estimate of a neighbour can be: a real drawing may prove it wrong.
const NEARBY: f64 = 45.0;

/// A composition and its estimated cost.
#[derive(Debug, Clone)]
pub struct Candidate {
    pub cells: Vec<Cells>,
    pub estimate: f64,
    /// The share of the estimate that a finished drawing cannot measure: order, symmetry, alignment.
    pub structure: f64,
    /// The restart it descends from.
    pub lineage: usize,
    pub flow: Flow,
}

impl Candidate {
    /// The composition written by the author.
    pub fn imposed(cells: Vec<Cells>) -> Self {
        Self { cells, estimate: 0.0, structure: 0.0, lineage: 0, flow: Flow::Downward }
    }

    fn new(problem: &Problem, estimate: f64, lineage: usize, flow: Flow, spots: &[Spot]) -> Self {
        let structure = estimate - problem.measured(spots) + problem.group_vacancy(spots);
        Self { estimate, structure, lineage, flow, cells: to_cells(spots) }
    }
}

/// The best compositions of a restart, with their costs.
type Pool = Vec<(f64, Vec<Spot>)>;

pub struct Problem<'a> {
    pub diagram: &'a Diagram,
    pub profile: Profile,
    /// Links between nodes. A link to a group stands for one link to its first element.
    links: Vec<(NodeId, NodeId)>,
    /// Links that close a cycle, expected to run against the flow.
    backward: Vec<bool>,
    /// Pairs of interchangeable links: same source, same style, no label, targets of the same role.
    twins: Vec<(usize, usize)>,
    /// Elements that come after the same ones and lead to the same ones.
    parallels: Vec<(NodeId, NodeId)>,
    /// The elements of one group that a same element leads to, when there are three or more and most of them
    /// lead nowhere else.
    ranks: Vec<Vec<NodeId>>,
    /// Elements used by a single other one, after it.
    resources: Vec<(NodeId, NodeId)>,
    /// Whether each link goes to an element that only leads back.
    returning: Vec<bool>,
    /// Elements that each element is linked to.
    neighbours: Vec<Vec<NodeId>>,
    /// In a numbered diagram, elements that are met one after the other. Going back to a known one breaks no order.
    in_order: Vec<(NodeId, NodeId)>,
    /// The ends that several elements lead to, with these elements.
    shared_ends: Vec<(NodeId, Vec<NodeId>)>,
    /// Links that leave the same element: one to an element that only leads back, the other one onwards.
    loops: Vec<(usize, usize)>,
    /// Whether each group holds each node.
    membership: Vec<bool>,
    /// Whether two links have no element in common, for each pair of them.
    disjoint: Vec<bool>,
    frames: Vec<Frame>,
    /// Elements that everything revolves around.
    hubs: Vec<NodeId>,
    /// Links of the longest path from the origin, without the parallel branches.
    spine: Vec<usize>,
    /// The links before and after each disc of a group.
    passages: Vec<(usize, usize)>,
    /// Pairs of elements that attract each other, with the cost of each cell between them.
    relatives: Vec<(NodeId, NodeId, f64)>,
    /// Members of two groups that play the same part, side by side.
    alike: Vec<(Vec<NodeId>, Vec<NodeId>)>,
    /// Where the reader starts, and the first links they follow.
    origin: NodeId,
    opening: Vec<usize>,
    /// How many cells a node can cover in a row.
    spans: Vec<i32>,
    /// The elements that stand under another one, and move with it.
    hierarchy: Hierarchy,
    /// Each child with the element it has to stand under.
    inherited: Vec<(NodeId, NodeId)>,
    length: i32,
    breadth: i32,
}

impl<'a> Problem<'a> {
    pub fn new(diagram: &'a Diagram) -> Self {
        let links = node_links(diagram);
        let count = diagram.nodes.len();
        let backward = backward_links(count, &links);
        let twins = twins(diagram, &links);
        let origin = (0..count).find(|&n| links.iter().all(|&(_, to)| to != n)).unwrap_or(0);
        let mut opening = Vec::new();
        let mut reached = origin;
        while let Some(next) = (0..links.len()).find(|&l| links[l].0 == reached && !backward[l]) {
            // Without a direction, there is no first step.
            if opening.len() == 2 || !diagram.traits().is_directed {
                break;
            }
            opening.push(next);
            reached = links[next].1;
        }
        let degree = |node: NodeId| links.iter().filter(|&&(from, to)| from == node || to == node).count() as i32;
        let profile = Profile::of(diagram);
        let parallels = parallels(diagram, &links);
        let forks =
            |(from, to): (NodeId, NodeId)| parallels.iter().any(|&(a, b)| [a, b].iter().any(|&n| n == from || n == to));
        let alike = if profile.alike_groups { alike_groups(diagram) } else { Vec::new() };
        let spans = diagram.nodes.iter().enumerate();
        let shared_ends = shared_ends(diagram, &links);
        let spans = spans.map(|(n, node)| match keeps_own_size(node) {
            // Between two columns, an end stands in the middle of what leads to it.
            true if shared_ends.iter().any(|(end, _)| *end == n) => 2,
            true => 1,
            false => widest(degree(n), profile.span),
        });
        let spans = spans.collect();
        let returning = returning(&links, &backward);
        let hierarchy = Hierarchy::new(diagram);
        let branches = links.iter().copied().zip(diagram.edges()).filter(|(_, edge)| is_branch(diagram, edge));
        // A family has to fit in the search, whatever the number of the other elements.
        let widest = |size: fn(&super::trunks::Arrangement) -> i32| {
            let families = (0..count).filter(|&node| hierarchy.parents[node].is_none());
            families.map(|root| size(&hierarchy.arrange(root, &hierarchy.children))).max().unwrap_or(0)
        };
        let extent = if hierarchy.is_flat() { 0 } else { 2 + widest(|family| family.width).max(widest(|f| f.height)) };
        Self {
            diagram,
            profile,
            twins,
            membership: (0..diagram.groups.len())
                .flat_map(|group| (0..count).map(move |node| diagram.group_contains(group, node)))
                .collect(),
            disjoint: links.iter().flat_map(|a| links.iter().map(move |b| are_disjoint(a, b))).collect(),
            frames: (0..diagram.groups.len()).map(|group| Frame::new(diagram, &links, group)).collect(),
            hubs: hubs(diagram),
            // Parallel branches spread on both sides of the path, which is neither a turn nor a step back.
            passages: passages(diagram),
            spine: spine(diagram, &links, &backward).into_iter().filter(|&link| !forks(links[link])).collect(),
            alike: alike.into_iter().map(|(a, b)| (members(diagram, a), members(diagram, b))).collect(),
            parallels,
            ranks: ranks(diagram, &links),
            loops: loops(&links, &backward, &returning),
            returning,
            in_order: if diagram.is_numbered() { in_order(&links) } else { Vec::new() },
            shared_ends,
            neighbours: (0..count).map(|node| neighbours_of(node, &links)).collect(),
            resources: resources(&links),
            relatives: Families::new(diagram).relatives(),
            origin,
            opening,
            spans,
            // Past 20 elements, a page needs more lines, and the search some room to move them.
            length: extent.max(count.min(if count > 20 { 12 } else { 9 }) as i32),
            breadth: extent.max(count.min(if count > 20 { 8 } else { 7 }) as i32),
            inherited: branches.map(|(link, _)| link).collect(),
            hierarchy,
            links,
            backward,
        }
    }

    /// How much wider the search is on a small diagram, where every drawing is quick.
    pub fn effort(&self) -> usize {
        let effort = (48 / self.diagram.nodes.len().max(1)).clamp(1, 4);
        // Without a direction to follow, there are more ways to go wrong.
        if self.diagram.traits().is_directed { effort } else { 2 * effort }
    }

    fn holds(&self, group: GroupId, node: NodeId) -> bool {
        self.membership[group * self.spans.len() + node]
    }

    /// Columns and rows of the search.
    fn bounds(&self, flow: Flow) -> (i32, i32) {
        match flow {
            Flow::Rightward => (self.length, self.breadth),
            Flow::Downward => (self.breadth, self.length),
        }
    }
}

/// How many cells an element can cover. A hub reads better as a small box with links on its four sides than as
/// a long bar.
fn widest(degree: i32, limit: i32) -> i32 {
    if degree > HUB { 1 } else { degree.clamp(1, limit) }
}

fn are_disjoint(a: &(NodeId, NodeId), b: &(NodeId, NodeId)) -> bool {
    a.0 != b.0 && a.0 != b.1 && a.1 != b.0 && a.1 != b.1
}

pub fn compose(problem: &Problem) -> Vec<Candidate> {
    let run = |restart: usize| {
        // A hierarchy only reads down.
        let is_rightward = restart.is_multiple_of(2) && problem.hierarchy.is_flat();
        let flow = if is_rightward { Flow::Rightward } else { Flow::Downward };
        // Some of them start from a folded path, which is hard to find by chance.
        let folded = restart.is_multiple_of(4).then(|| problem.folded(4 + restart as i32 / 4 % 4)).flatten();
        // Others are held to a number of columns: left alone, they would all settle on the same shape.
        let columns = (restart % 4 >= 2).then(|| problem.columns(restart / 4));
        // The holes of the groups can trap the search: only half of the restarts look at them.
        let watched = restart / 4 % 2 == 1;
        let random = &mut Random(0x7472_616D_6500 + restart as u64);
        (flow, problem.anneal(flow, folded, columns, watched, random))
    };
    // Each restart has its own seed and its own pool, so running them side by side changes nothing.
    let restarts = (0..RESTARTS * problem.effort()).collect();
    let pools: Vec<(Flow, Pool)> = super::in_parallel(restarts, run);
    // Every restart keeps its best ones, even when another restart did better: the estimate can be wrong.
    let mut seen = HashSet::new();
    let mut candidates = Vec::new();
    for (lineage, (flow, pool)) in pools.into_iter().enumerate() {
        let fresh = pool.into_iter().filter(|(_, spots)| seen.insert(spots.clone())).take(KEPT_PER_RESTART);
        // The cost of a shape held on purpose is not a fault of the composition.
        candidates
            .extend(fresh.map(|(_, spots)| Candidate::new(problem, problem.cost(&spots, flow), lineage, flow, &spots)));
    }
    candidates
}

/// Compositions one or two moves away from `origin`, for a search on finished drawings.
pub fn neighbours(problem: &Problem, origin: &Candidate, count: usize, seed: u64) -> Vec<Candidate> {
    let mut random = Random(0x6E65_6172_0000 + seed);
    let spots: Vec<Spot> = origin.cells.iter().map(Spot::covering).collect();
    let mut seen = HashSet::from([spot::key(&spots)]);
    let mut found = Vec::new();
    for attempt in 0..count * 12 {
        let mut next = spots.clone();
        for _ in 0..=attempt % 3 {
            problem.mutate(&mut next, origin.flow, &mut random);
        }
        let next = normalized(&next);
        // The same composition always has the same estimate: once is enough, kept or not.
        if !seen.insert(spot::key(&next)) {
            continue;
        }
        let limit = origin.estimate + NEARBY;
        let Ok(estimate) = problem.cost_within(&next, origin.flow, limit) else { continue };
        if estimate < limit {
            found.push(Candidate::new(problem, estimate, origin.lineage, origin.flow, &next));
        }
    }
    found.sort_by(|a, b| a.estimate.total_cmp(&b.estimate));
    // The estimate can be wrong: only half of them are the most promising ones.
    let promising = count.div_ceil(2);
    if found.len() > count {
        let rest = found.split_off(promising);
        let step = rest.len() as f64 / (count - promising) as f64;
        found.extend((0..count - promising).map(|i| rest[(i as f64 * step) as usize].clone()));
    }
    found
}
