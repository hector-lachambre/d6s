//! A rectangular set of observations. Columns can be declared before or after their values.
use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::svg::Canvas;
use crate::drawing::theme::Theme;
use crate::language::grammar::{HIGHLIGHT, Icon};
use crate::language::parser::Builder;
use crate::language::source::Statement;
use crate::model::{Diagram, NodeId, Role};
use crate::quantity::Quantity;

#[derive(Debug, Clone, Default)]
pub struct Table {
    pub axes: Vec<NodeId>,
    pub series: Vec<(NodeId, Vec<Quantity>)>,
}

impl Table {
    /// The series from the first one to draw to the last one, which covers the others: the highlighted one.
    pub fn drawing_order(&self, diagram: &Diagram) -> Vec<usize> {
        let mut order: Vec<_> = (0..self.series.len()).collect();
        order.sort_by_key(|&i| diagram.nodes[self.series[i].0].highlighted);
        order
    }
}

/// How a series is drawn. Each one has a line pattern of its own, so that its colour is never the only key.
#[derive(Clone, Copy)]
pub struct Pen<'a> {
    pub ink: &'a str,
    dashes: Option<(f64, f64)>,
}

impl<'a> Pen<'a> {
    /// The pen of the series drawn at this rank. The first one has a solid line, and the next ones these patterns.
    pub fn new(theme: &'a Theme, rank: usize, highlighted: bool, patterns: [(f64, f64); 4]) -> Self {
        let ink = if highlighted {
            &theme.accent
        } else if rank.is_multiple_of(2) {
            &theme.ink
        } else {
            &theme.secondary
        };
        Self { ink, dashes: (!highlighted && rank > 0).then(|| patterns[rank - 1]) }
    }

    pub fn stroke(self, canvas: &mut Canvas, path: &str, width: f64) {
        match self.dashes {
            Some(pattern) => canvas.dashes(path, self.ink, width, pattern),
            None => canvas.path(path, "none", Some((self.ink, width))),
        }
    }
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
