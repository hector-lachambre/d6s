//! A single count out of a hundred. One cell always stands for one unit.

use super::{Kind, chart};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::Diagram;
use crate::source::Choice;
use crate::svg::{Anchor, Canvas, MARGIN};
use crate::text::{Fonts, LABEL, NAME, Style, TITLE};
use crate::theme::Theme;

const VALUE: Choice = Choice::number("value", "73", "A whole number from 0 to 100");

pub static KIND: Kind = Kind {
    name: "unit-grid",
    help: "A count out of 100 shown as equal cells",
    page: include_str!("../../docs/kinds/unit-grid.md"),
    grammar: Grammar {
        aliases: &["waffle", "wafflechart"],
        options: &[SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[own(
            "item",
            "item passed [value: 73]",
            "The count of filled cells out of 100",
            &[VALUE, HIGHLIGHT],
            |builder, statement| chart::item(builder, statement, VALUE),
        )]],
        link: None,
        finish: |builder| {
            let diagram = &builder.diagram;
            let [item] = diagram.nodes.as_slice() else {
                return Err(Diagnostic::at(builder.header, "a unit grid has exactly one item")
                    .help("write one count, such as `item passed [value: 73]`"));
            };
            let count = diagram.values[0].value();
            if count > 100.0 || count.fract() != 0.0 {
                return Err(Diagnostic::at(item.span, "a unit grid needs a whole number from 0 to 100")
                    .help("use a `bar` chart for other quantities"));
            }
            if item.highlighted && count == 0.0 {
                return Err(
                    Diagnostic::at(item.span, "there is no filled cell to highlight").help("remove `highlight`")
                );
            }
            Ok(())
        },
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let item = &diagram.nodes[0];
    let count = diagram.values[0].value() as usize;
    let title = fonts.wrap(&item.title, NAME, 320.0);
    let mut canvas = Canvas::new(theme, fonts);
    // A wider gutter after each fifth cell keeps partial rows easy to count.
    let position = |n: usize| n as f64 * 40.0 + (n / 5) as f64 * 10.0;
    let grid = position(9) + 32.0;
    let gap = 80.0;
    let number = format!("{count}{}%", diagram.language.words().percent_space);
    let figure = Style { size: 88.0, line_height: 104.0, ..TITLE };
    let (width, top) =
        canvas.header(diagram, grid + gap + fonts.widest(&title, NAME).max(240.0).max(fonts.width(&number, figure)));
    let caption = title.len() as f64 * NAME.line_height + figure.line_height + 48.0;
    let height = grid.max(caption);
    for i in 0..100 {
        let x = MARGIN + position(i % 10);
        let y = top + (height - grid) / 2.0 + position(i / 10);
        let fill = if i >= count {
            &theme.shape
        } else if item.highlighted && i + 1 == count {
            &theme.accent
        } else {
            &theme.ink
        };
        canvas.rect(Rect::new(x, y, 32.0, 32.0), 5.0, fill, None);
    }
    let left = MARGIN + grid + gap;
    let y = top + (height - caption) / 2.0;
    let next = canvas.lines(&title, Point::new(left, y + 22.0), NAME, &theme.ink, Anchor::Start);
    let ink = if item.highlighted { &theme.accent } else { &theme.ink };
    canvas.text(&number, Point::new(left, next + 72.0), figure, ink, Anchor::Start);
    canvas.text(&format!("{count} / 100"), Point::new(left, next + 112.0), LABEL, &theme.secondary, Anchor::Start);
    Ok(canvas.finish(diagram, Size { width, height: top + height + MARGIN }))
}
