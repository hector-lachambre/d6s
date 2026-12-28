//! Longest-path ranks for diagrams that read from entry points down to prerequisites.
use crate::diagnostic::{Diagnostic, Result};
use crate::model::{Diagram, Endpoint, NodeId};
use std::collections::{BTreeSet, VecDeque};

/// The elements on the rank of their longest path, and the links of each one.
#[derive(Debug, Clone)]
pub struct Ranks {
    pub rows: Vec<Vec<NodeId>>,
    pub depth: Vec<usize>,
    pub outgoing: Vec<Vec<NodeId>>,
    pub incoming: Vec<Vec<NodeId>>,
    /// The dashed link that closes a cycle.
    pub back: Option<(NodeId, NodeId)>,
}

/// Between two links on the same side of an element.
const PORT_STEP: f64 = 28.0;

impl Ranks {
    pub fn new(d: &Diagram, allow_return: bool) -> Result<Self> {
        let n = d.nodes.len();
        if n == 0 {
            return Err(Diagnostic::new("there are no components").help("declare the components before linking them"));
        }
        let mut outgoing = vec![Vec::new(); n];
        let mut incoming = vec![Vec::new(); n];
        let mut back = None;
        let mut seen = BTreeSet::new();
        for edge in d.edges() {
            let (Endpoint::Node(a), Endpoint::Node(b)) = (edge.from, edge.to) else {
                unreachable!("no groups in this grammar")
            };
            if edge.both_ways || edge.label.is_some() || (edge.dashed && !allow_return) {
                return Err(
                    Diagnostic::at(edge.span, "expected a directed dependency without a label").help("write `a -> b`")
                );
            }
            if a == b || !seen.insert((a, b)) {
                return Err(Diagnostic::at(edge.span, "a dependency must be unique and join distinct nodes")
                    .help("remove this link"));
            }
            if edge.dashed {
                if back.replace((a, b)).is_some() {
                    return Err(
                        Diagnostic::at(edge.span, "only one return link is allowed").help("keep one dashed arrow")
                    );
                }
            } else {
                outgoing[a].push(b);
                incoming[b].push(a);
            }
        }
        let mut depth = vec![0; n];
        let mut pending: Vec<_> = incoming.iter().map(Vec::len).collect();
        let mut ready: VecDeque<_> = (0..n).filter(|&i| pending[i] == 0).collect();
        while let Some(i) = ready.pop_front() {
            for &j in &outgoing[i] {
                depth[j] = depth[j].max(depth[i] + 1);
                pending[j] -= 1;
                if pending[j] == 0 {
                    ready.push_back(j);
                }
            }
        }
        if let Some(i) = pending.iter().position(|&n| n > 0) {
            let help = if allow_return { "mark one return link with `..>`" } else { "remove the circular dependency" };
            return Err(Diagnostic::at(d.nodes[i].span, "the solid arrows contain a cycle").help(help));
        }
        if let Some((from, to)) = back {
            let mut visits = vec![to];
            let mut visited = vec![false; n];
            while let Some(v) = visits.pop() {
                if !visited[v] {
                    visited[v] = true;
                    visits.extend(outgoing[v].iter().copied());
                }
            }
            if !visited[from] {
                return Err(Diagnostic::at(d.nodes[from].span, "the return link does not close a cycle")
                    .help("use a solid arrow instead"));
            }
        }
        let mut rows = vec![vec![]; 1 + depth.iter().max().unwrap()];
        for (i, &rank) in depth.iter().enumerate() {
            rows[rank].push(i);
        }
        Ok(Self { rows, depth, incoming, outgoing, back })
    }

    /// Every link but the one that closes a cycle, by the element it leaves.
    pub fn links(&self) -> impl Iterator<Item = (NodeId, NodeId)> + '_ {
        self.outgoing.iter().enumerate().flat_map(|(from, ends)| ends.iter().map(move |&to| (from, to)))
    }

    /// Whether a link goes past at least one rank.
    pub fn is_long(&self, (from, to): (NodeId, NodeId)) -> bool {
        self.depth[to] > self.depth[from] + 1
    }

    /// An element that no link joins to the first one, whatever their directions.
    pub fn unreachable(&self) -> Option<NodeId> {
        let mut is_seen = vec![false; self.depth.len()];
        let mut next = vec![0];
        while let Some(node) = next.pop() {
            if !std::mem::replace(&mut is_seen[node], true) {
                next.extend(self.incoming[node].iter().chain(&self.outgoing[node]));
            }
        }
        is_seen.iter().position(|is_seen| !is_seen)
    }

    /// Puts the links of each element in the order of the places they lead to, so that they leave without crossing.
    pub fn sort_links(&mut self, place: impl Fn(NodeId) -> f64) {
        for ends in self.incoming.iter_mut().chain(&mut self.outgoing) {
            ends.sort_by(|&a, &b| place(a).total_cmp(&place(b)));
        }
    }

    /// Where a link leaves its first element, from the middle of its side.
    pub fn exit(&self, (from, to): (NodeId, NodeId)) -> f64 {
        port(&self.outgoing[from], to)
    }

    /// Where a link enters its second element.
    pub fn entry(&self, (from, to): (NodeId, NodeId)) -> f64 {
        port(&self.incoming[to], from)
    }

    /// The room that the links of the busiest side need.
    pub fn ports(&self) -> f64 {
        let busiest = self.incoming.iter().chain(&self.outgoing).map(Vec::len).max().unwrap_or(0);
        busiest as f64 * PORT_STEP
    }
}

fn port(ends: &[NodeId], end: NodeId) -> f64 {
    let rank = ends.iter().position(|&other| other == end).expect("a link is known at both of its ends");
    (rank as f64 - (ends.len() - 1) as f64 / 2.0) * PORT_STEP
}
