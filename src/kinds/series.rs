//! A rectangular set of observations. Columns can be declared before or after their values.
use crate::diagnostic::{Diagnostic, Result};
use crate::grammar::{HIGHLIGHT, Icon};
use crate::model::{NodeId, Role};
use crate::parser::Builder;
use crate::quantity::Quantity;
use crate::source::Statement;

#[derive(Debug, Clone, Default)]
pub struct Table {
    pub axes: Vec<NodeId>,
    pub series: Vec<(NodeId, Vec<Quantity>)>,
}

pub fn axis(builder: &mut Builder, mut statement: Statement, keyword: &str) -> Result<()> {
    let id = builder.element(keyword, Role::Item, Icon::None, &mut statement)?;
    statement.end()?;
    let node = &builder.diagram.nodes[id];
    if node.name == HIGHLIGHT.name {
        return Err(Diagnostic::at(node.span, "`highlight` is a series option").help("give this axis another name"));
    }
    builder.diagram.content.get_mut::<Table>().axes.push(id);
    Ok(())
}

pub fn row(builder: &mut Builder, mut statement: Statement, keyword: &str, bounded: bool) -> Result<()> {
    // A measure named "icon" or "changed" is a score, not a node option.
    let options = std::mem::take(&mut statement.options);
    let id = builder.element(keyword, Role::Item, Icon::None, &mut statement)?;
    builder.diagram.nodes[id].highlighted = builder.highlight(&options)?;
    statement.end()?;
    let node = &builder.diagram.nodes[id];
    let noun = if bounded { "score" } else { "value" };
    let mut scores = Vec::new();
    for axis in &builder.measures {
        let Some((word, span)) = options.value(axis) else {
            return Err(Diagnostic::at(node.span, format!("`{}` has no {noun} for `{axis}`", node.name))
                .help(format!("add `{axis}: 50` to its options")));
        };
        let score = Quantity::parse(&word, span)?;
        if bounded && score.value() > 100.0 {
            return Err(Diagnostic::at(span, "a score goes from 0 to 100").help("use the same scale on every axis"));
        }
        scores.push(score);
    }
    builder.diagram.content.get_mut::<Table>().series.push((id, scores));
    Ok(())
}
