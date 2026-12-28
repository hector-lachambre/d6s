//! What the links and the groups of a diagram say about its structure, whatever its composition.

use std::collections::{BTreeMap, BTreeSet};

use super::families::node_links;
use super::trunks::is_branch;
use crate::model::{Diagram, GroupId, NodeId, Role};

/// The step of the flow each node belongs to.
pub fn layers(count: usize, links: &[(NodeId, NodeId)], backward: &[bool]) -> Vec<i32> {
    let mut layer = vec![0; count];
    for _ in 0..count {
        for (&(from, to), &backward) in links.iter().zip(backward) {
            if !backward && from != to {
                layer[to] = layer[to].max(layer[from] + 1);
            }
        }
    }
    layer
}

/// The links of the main path of a diagram.
pub fn main_path(diagram: &Diagram) -> Vec<usize> {
    let links = node_links(diagram);
    spine(diagram, &links, &backward_links(diagram.nodes.len(), &links))
}

/// The way in through the initial disc of each group, and the way out through its final one: the links before and after
/// the disc. With several ways, the one of the main path counts, or else the first one that goes forward.
pub fn passages(diagram: &Diagram) -> Vec<(usize, usize)> {
    let links = node_links(diagram);
    let backward = backward_links(diagram.nodes.len(), &links);
    let spine = spine(diagram, &links, &backward);
    let is_inner = |&node: &NodeId| diagram.nodes[node].role.is_disc() && diagram.nodes[node].parent.is_some();
    let first = |is_there: &dyn Fn((NodeId, NodeId)) -> bool| {
        (0..links.len())
            .filter(|&link| is_there(links[link]))
            .min_by_key(|&link| (!spine.contains(&link), backward[link], link))
    };
    let around = |disc| Some((first(&|(_, to)| to == disc)?, first(&|(from, _)| from == disc)?));
    (0..diagram.nodes.len()).filter(is_inner).filter_map(around).collect()
}

/// The longest path that follows the flow, the first declared one when several are as long. A life goes to its end.
pub fn spine(diagram: &Diagram, links: &[(NodeId, NodeId)], backward: &[bool]) -> Vec<usize> {
    let count = diagram.nodes.len();
    let layer = layers(count, links, backward);
    let is_end = |n: NodeId| diagram.nodes[n].role == Role::End && diagram.nodes[n].parent.is_none();
    let mut node = (0..count).rev().max_by_key(|&n| (is_end(n), layer[n])).unwrap_or(0);
    let mut path = Vec::new();
    while let Some(link) = (0..links.len()).find(|&l| {
        let (from, to) = links[l];
        to == node && !backward[l] && layer[from] + 1 == layer[to]
    }) {
        path.push(link);
        node = links[link].0;
    }
    path.reverse();
    path
}

/// An element with more links than this is the hub of the diagram.
pub const HUB: i32 = 8;

/// Elements linked to most of the others.
pub fn hubs(diagram: &Diagram) -> Vec<NodeId> {
    if diagram.traits().is_single_path {
        return Vec::new();
    }
    let links = node_links(diagram);
    let count = diagram.nodes.len();
    // The branches of a trunk are a single line.
    let links: Vec<_> = links.into_iter().zip(diagram.edges()).filter(|(_, edge)| !is_branch(diagram, edge)).collect();
    let degree = |node: NodeId| links.iter().filter(|((from, to), _)| *from == node || *to == node).count();
    (0..count).filter(|&node| degree(node) > HUB as usize && degree(node) * 3 > 2 * count).collect()
}

pub fn members(diagram: &Diagram, group: GroupId) -> Vec<NodeId> {
    (0..diagram.nodes.len()).filter(|&node| diagram.group_contains(group, node)).collect()
}

/// Pairs of sibling groups of the same kind that hold the same elements.
pub fn alike_groups(diagram: &Diagram) -> Vec<(GroupId, GroupId)> {
    let groups = &diagram.groups;
    let pairs = (0..groups.len()).flat_map(|a| (a + 1..groups.len()).map(move |b| (a, b)));
    pairs
        .filter(|&(a, b)| groups[a].parent == groups[b].parent && groups[a].frame == groups[b].frame)
        .filter(|&(a, b)| {
            let (a, b) = (members(diagram, a), members(diagram, b));
            let same = |(a, b): (&NodeId, &NodeId)| diagram.nodes[*a].icon == diagram.nodes[*b].icon;
            a.len() == b.len() && a.iter().zip(&b).all(same)
        })
        .collect()
}

/// Each element that the links reach for the first time, after the one they leave and after the last one reached so.
pub fn in_order(links: &[(NodeId, NodeId)]) -> Vec<(NodeId, NodeId)> {
    let mut known = BTreeSet::new();
    let mut pairs = BTreeSet::new();
    let mut last = None;
    for &(from, to) in links {
        known.insert(from);
        if known.insert(to) {
            pairs.extend([(from, to), (last.unwrap_or(from), to)]);
            last = Some(to);
        }
    }
    pairs.into_iter().collect()
}

/// The last events and the final discs that several elements lead to, with these elements.
pub fn shared_ends(diagram: &Diagram, links: &[(NodeId, NodeId)]) -> Vec<(NodeId, Vec<NodeId>)> {
    let is_end = |node: &NodeId| diagram.nodes[*node].role.is_terminal() && diagram.is_final(*node);
    let before = |end: NodeId| {
        let before: BTreeSet<NodeId> = links.iter().filter(|link| link.1 == end).map(|link| link.0).collect();
        (end, before.into_iter().collect::<Vec<_>>())
    };
    (0..diagram.nodes.len()).filter(is_end).map(before).filter(|(_, before)| before.len() > 1).collect()
}

/// Links from an element to what it alone uses.
pub fn resources(links: &[(NodeId, NodeId)]) -> Vec<(NodeId, NodeId)> {
    let is_only_used =
        |&(_, node): &(NodeId, NodeId)| links.iter().filter(|&&(a, b)| a == node || b == node).count() == 1;
    let own: Vec<_> = links.iter().copied().filter(is_only_used).collect();
    // The many neighbours of a hub cannot all be in line with it.
    let is_shared_out = |&&(owner, _): &&(NodeId, NodeId)| own.iter().filter(|link| link.0 == owner).count() <= 2;
    own.iter().filter(is_shared_out).copied().collect()
}

/// Whether each link goes to an element that only leads back to earlier ones.
pub fn returning(links: &[(NodeId, NodeId)], backward: &[bool]) -> Vec<bool> {
    let leads_back = |link: usize| {
        let mut next = (0..links.len()).filter(|&other| links[other].0 == links[link].1).peekable();
        next.peek().is_some() && next.all(|other| backward[other])
    };
    (0..links.len()).map(|link| !backward[link] && leads_back(link)).collect()
}

pub fn loops(links: &[(NodeId, NodeId)], backward: &[bool], returning: &[bool]) -> Vec<(usize, usize)> {
    let onwards = (0..links.len()).filter(|&link| !backward[link]);
    let pairs = onwards.clone().flat_map(|a| onwards.clone().map(move |b| (a, b)));
    pairs.filter(|&(a, b)| links[a].0 == links[b].0 && returning[a] && !returning[b]).collect()
}

pub fn ranks(diagram: &Diagram, links: &[(NodeId, NodeId)]) -> Vec<Vec<NodeId>> {
    let mut ranks: BTreeMap<(NodeId, GroupId), BTreeSet<NodeId>> = BTreeMap::new();
    for &(from, to) in links {
        if let Some(group) = diagram.nodes[to].parent.filter(|&group| !diagram.group_contains(group, from)) {
            ranks.entry((from, group)).or_default().insert(to);
        }
    }
    // Elements that lead further belong to their own chains first.
    let is_last = |node: &&NodeId| links.iter().all(|(from, _)| from != *node);
    let are_last = |rank: &BTreeSet<NodeId>| 2 * rank.iter().filter(is_last).count() > rank.len();
    ranks.into_values().filter(|rank| rank.len() > 2 && are_last(rank)).map(|rank| rank.into_iter().collect()).collect()
}

/// Elements of the same group that come after the same ones and lead to the same ones.
pub fn parallels(diagram: &Diagram, links: &[(NodeId, NodeId)]) -> Vec<(NodeId, NodeId)> {
    if diagram.traits().is_single_path {
        return Vec::new();
    }
    let count = diagram.nodes.len();
    let together = |&(a, b): &(NodeId, NodeId)| diagram.nodes[a].parent == diagram.nodes[b].parent;
    let ends = |node: NodeId| {
        let before: BTreeSet<NodeId> = links.iter().filter(|link| link.1 == node).map(|link| link.0).collect();
        let after: BTreeSet<NodeId> = links.iter().filter(|link| link.0 == node).map(|link| link.1).collect();
        (before, after)
    };
    let ends: Vec<_> = (0..count).map(ends).collect();
    let pairs = (0..count).flat_map(|a| (a + 1..count).map(move |b| (a, b)));
    let pairs = pairs.filter(together);
    pairs.filter(|&(a, b)| ends[a] == ends[b] && !ends[a].0.is_empty() && !ends[a].1.is_empty()).collect()
}

pub fn twins(diagram: &Diagram, links: &[(NodeId, NodeId)]) -> Vec<(usize, usize)> {
    let edges: Vec<_> = diagram.edges().collect();
    let alike = |a: usize, b: usize| {
        links[a].0 == links[b].0
            && links[a].1 != links[b].1
            && edges[a].dashed == edges[b].dashed
            && edges[a].label.is_none()
            && edges[b].label.is_none()
            && diagram.nodes[links[a].1].role == diagram.nodes[links[b].1].role
    };
    // Only three links or fewer can all stand around the same axis.
    let is_fan = |a: usize| (0..links.len()).filter(|&b| alike(a, b)).count() > 2;
    let pairs = (0..links.len()).flat_map(|a| (a + 1..links.len()).map(move |b| (a, b)));
    pairs.filter(|&(a, b)| alike(a, b) && !is_fan(a)).collect()
}

pub fn neighbours_of(node: NodeId, links: &[(NodeId, NodeId)]) -> Vec<NodeId> {
    let other = |&(a, b): &(NodeId, NodeId)| if a == node { Some(b) } else { (b == node).then_some(a) };
    links.iter().filter_map(other).filter(|&other| other != node).collect()
}

/// Marks the links that close a cycle. A cycle starts where the author does: at its first declared element.
pub fn backward_links(count: usize, links: &[(NodeId, NodeId)]) -> Vec<bool> {
    #[derive(Clone, Copy, PartialEq)]
    enum State {
        New,
        Open,
        Done,
    }
    fn visit(node: NodeId, links: &[(NodeId, NodeId)], state: &mut [State], backward: &mut [bool]) {
        state[node] = State::Open;
        for (index, &(from, to)) in links.iter().enumerate() {
            if from == node {
                match state[to] {
                    State::New => visit(to, links, state, backward),
                    State::Open => backward[index] = true,
                    State::Done => {}
                }
            }
        }
        state[node] = State::Done;
    }
    let mut state = vec![State::New; count];
    let mut backward = vec![false; links.len()];
    for node in 0..count {
        if state[node] == State::New {
            visit(node, links, &mut state, &mut backward);
        }
    }
    backward
}
