//! Longest-path ranks for diagrams that read from entry points down to prerequisites.
use crate::diagnostic::{Diagnostic, Result};
use crate::model::{Diagram, Endpoint, NodeId};
use std::collections::{BTreeSet, VecDeque};

pub struct Ranks {
    pub rows: Vec<Vec<NodeId>>,
    pub depth: Vec<usize>,
    pub outgoing: Vec<Vec<NodeId>>,
    pub incoming: Vec<Vec<NodeId>>,
    pub back: Option<(NodeId, NodeId)>,
}

impl Ranks {
    pub fn new(d: &Diagram, allow_return: bool) -> Result<Self> {
        Self::build(d, allow_return, false)
    }

    /// The caller checks the arc semantics. All arcs contribute to layout depth.
    pub fn typed(d: &Diagram) -> Result<Self> {
        Self::build(d, false, true)
    }

    fn build(d: &Diagram, allow_return: bool, typed: bool) -> Result<Self> {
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
            if !typed && (edge.both_ways || edge.label.is_some() || (edge.dashed && !allow_return)) {
                return Err(
                    Diagnostic::at(edge.span, "expected a directed dependency without a label").help("write `a -> b`")
                );
            }
            if a == b || !seen.insert((a, b)) {
                return Err(Diagnostic::at(edge.span, "a dependency must be unique and join distinct nodes")
                    .help("remove this link"));
            }
            if !typed && edge.dashed {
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
}
