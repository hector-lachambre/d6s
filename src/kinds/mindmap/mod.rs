//! Mind maps: the ideas around one subject, on branches that fork, on both sides of it.
//!
//! A tree says who depends on what, with boxes and right angles. Here the texts stand on the branches themselves, which
//! get thinner from the subject to the tips.

mod branch;
mod heights;
mod idea;
mod page;
mod subject;

use super::Kind;
use super::shared::nesting::Nesting;
use crate::diagnostic::Result;
use crate::drawing::svg::Canvas;
use crate::drawing::text::Fonts;
use crate::drawing::theme::Theme;
use crate::language::grammar::*;
use crate::model::{Diagram, Role};

use page::Page;
use subject::Subject;

pub static KIND: Kind = Kind {
    name: "mindmap",
    help: "The ideas around one subject",
    page: include_str!("../../../docs/kinds/mindmap.md"),
    grammar: GRAMMAR,
    render: Some(render),
    ..Kind::GRAPH
};

const GRAMMAR: Grammar = Grammar {
    options: &[SUBTITLE, LANGUAGE, THEME, COLOURED],
    keywords: &[&[Keyword {
        options: &[DESCRIPTION, HIGHLIGHT],
        ..element("idea", Role::Step, Icon::None, "An idea. Those that come from it stand between its braces")
    }]],
    link: None,
    is_nested: true,
    hints: &[
        ("->", "the braces say it: write an idea between those of the one it comes from, `idea a { idea b }`"),
        ("group", "an idea that holds others is an `idea` too: `idea budget \"Budget\" {`"),
        ("grid", "a mind map has none: the order of the source decides where everything goes"),
    ],
    ..Grammar::GRAPH
};

/// Shares of the usual line lengths. The first one that makes the page narrow enough is taken. When none does, the lines
/// are hardly shorter: columns of single words would not save the page.
const LINE_LENGTHS: [f64; 4] = [1.0, 0.875, 0.75, 0.625];
const FIRST_LENGTHS: usize = 2;

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let nesting = Nesting::new(&diagram.nodes);
    let subject = Subject::new(diagram, fonts);
    let attempt = |length: &f64| {
        let ideas = idea::measure(&nesting, *length, fonts);
        (Page::new(&nesting, &ideas, &subject), ideas)
    };
    let fits = |(page, _): &(Page, _)| page.size.width <= page::WIDEST;
    let (page, ideas) = LINE_LENGTHS.iter().map(attempt).find(fits).unwrap_or_else(|| {
        let nearly = LINE_LENGTHS[..FIRST_LENGTHS].iter().map(attempt);
        nearly.min_by(|a, b| a.0.size.width.total_cmp(&b.0.size.width)).expect("there is a usual length")
    });

    let mut canvas = Canvas::new(theme, fonts);
    let has_highlight = diagram.nodes.iter().any(|node| node.highlighted);
    // Ideas are in source order. Each main idea starts a new branch, followed by all its descendants.
    let mut colors = theme.palette.iter().cycle();
    let mut color = theme.link.as_str();
    for ((id, idea), (&fork, &run)) in ideas.iter().enumerate().zip(page.forks.iter().zip(&page.runs)) {
        if nesting.depths[id] == 0 {
            if diagram.coloured {
                color = colors.next().unwrap_or(&theme.link);
            }
            branch::draw_main(&mut canvas, fork, run, idea.node.highlighted, color);
        } else {
            branch::draw(&mut canvas, fork, run, idea.stroke, idea.node.highlighted, color);
        }
    }
    subject.draw(&mut canvas, page.center, !has_highlight);
    for (idea, run) in ideas.iter().zip(&page.runs) {
        idea.draw(&mut canvas, *run);
    }
    Ok(canvas.finish(diagram, page.size))
}
