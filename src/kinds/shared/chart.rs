//! A series of named quantities, in the order chosen by the author.

use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::geometry::Point;
use crate::drawing::svg::{Anchor, Canvas};
use crate::drawing::text::{Fonts, NAME, Style, TITLE};
use crate::language::grammar::*;
use crate::language::parser::Builder;
use crate::language::source::{Choice, Statement};
use crate::model::{Diagram, Role};
use crate::quantity::Quantity;

pub const FIGURE: Style = Style { size: 56.0, line_height: 68.0, ..TITLE };

pub(in crate::kinds) const VALUE: Choice = Choice::number("value", "12.5", "The quantity for this item, zero or more");

pub const GRAMMAR: Grammar = Grammar {
    options: &[UNIT, SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
    keywords: &[&[own(
        "item",
        "item storage \"Storage\" [value: 12.5]",
        "A named quantity, in the order it appears on the chart",
        &[VALUE, HIGHLIGHT],
        |builder, statement| item(builder, statement, VALUE),
    )]],
    link: None,
    hints: &[
        ("->", "items have values, not links. For flows between them, use a `sankey`"),
        ("grid", "write the items in the order you want to see them"),
    ],
    finish: |builder| {
        if builder.diagram.content.get_mut::<Values>().0.is_empty() {
            return Err(
                Diagnostic::at(builder.header, "the chart has no items").help("add `item storage [value: 12.5]`")
            );
        }
        Ok(())
    },
    ..Grammar::GRAPH
};

pub(in crate::kinds) fn item(builder: &mut Builder, mut statement: Statement, value: Choice) -> Result<()> {
    let id = builder.element("item", Role::Item, Icon::None, &mut statement)?;
    statement.end()?;
    let node = &builder.diagram.nodes[id];
    let Some((number, span)) = statement.options.value(value.name) else {
        return Err(Diagnostic::at(node.span, format!("`{}` has no value", node.name))
            .help(format!("add `{}` to its options", value.example())));
    };
    let value = Quantity::parse(&number, span)?;
    builder.diagram.content.get_mut::<Values>().0.push(value);
    Ok(())
}

/// One quantity for each element, in the order of the source.
#[derive(Debug, Clone, Default)]
pub struct Values(Vec<Quantity>);

pub fn values(diagram: &Diagram) -> &[Quantity] {
    &diagram.content.get::<Values>().0
}

pub struct Row {
    pub name: Vec<String>,
    pub value: Quantity,
    pub highlighted: bool,
}

impl Row {
    pub fn all(diagram: &Diagram, fonts: &Fonts) -> Vec<Self> {
        diagram
            .nodes
            .iter()
            .zip(values(diagram))
            .map(|(node, &value)| Self {
                name: fonts.wrap(&node.title, NAME, 280.0),
                value,
                highlighted: node.highlighted,
            })
            .collect()
    }

    pub fn height(&self) -> f64 {
        NAME.line_height * self.name.len() as f64 + 36.0
    }

    pub fn label(&self, canvas: &mut Canvas, at: Point) {
        let theme = canvas.theme;
        let color = if self.highlighted { &theme.accent } else { &theme.ink };
        canvas.centered(&self.name, at, NAME, color, Anchor::Start);
    }
}
