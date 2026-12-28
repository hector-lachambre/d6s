//! Use the architecture groups as parallel lanes.
use crate::diagnostic::{Diagnostic, Result};
use crate::graph::{Frames, Traits, lane_flow};
use crate::kinds::{Layout, View};
use crate::model::{Diagram, Endpoint};

pub static VIEW: View = View {
    name: "lanes",
    aliases: &["it-state"],
    page: include_str!("../../../docs/views/lanes.md"),
    layout: Layout::Graph(&Traits { lanes: true, frames: Frames::LANES, text_limit: Some(232.0), ..Traits::STANDARD }),
    check,
};

fn check(d: &Diagram) -> Result<()> {
    if let Some(g) = d.groups.iter().find(|g| g.parent.is_some()) {
        return Err(
            Diagnostic::at(g.span, "a lane cannot contain another lane").help("use sibling groups or omit the view")
        );
    }
    if let Some(n) = d.nodes.iter().find(|n| n.parent.is_none()) {
        return Err(Diagnostic::at(n.span, "each element needs a group in the lanes view")
            .help("put it in a group or omit the view"));
    }
    for edge in d.edges() {
        if !matches!((edge.from, edge.to), (Endpoint::Node(_), Endpoint::Node(_))) {
            return Err(Diagnostic::at(edge.span, "a link cannot end on a lane").help("link two elements instead"));
        }
    }
    if d.grid.as_ref().is_some_and(|cells| lane_flow(d, cells).is_none()) {
        return Err(Diagnostic::new("the grid mixes lanes")
            .help("keep the groups in separate rows or columns, in source order"));
    }
    Ok(())
}
