//! Architecture: services, stores and queues, what they send to each other, and the groups they belong to.

use super::Kind;
use crate::language::grammar::*;

const VIEW: crate::language::source::Choice<'static> =
    crate::language::source::Choice::one_of("view", &["lanes", "integration"], "Choose a layout for the same data");

pub static KIND: Kind = Kind {
    views: &[&super::views::lanes::VIEW, &super::views::integration::VIEW],
    name: "architecture",
    help: "Services, stores and queues, what they send to each other, the groups they belong to",
    page: include_str!("../../docs/kinds/architecture.md"),
    grammar: GRAMMAR,
    ..Kind::GRAPH
};

const GRAMMAR: Grammar = Grammar {
    aliases: &["c4", "component", "components", "system"],
    options: &[VIEW, TARGET_WIDTH, DELTA, NUMBERED, SUBTITLE, LANGUAGE, THEME, LINKS, LEGEND_DASHED, LEGEND_HIGHLIGHT],
    keywords: &[&[SERVICE, STORE, QUEUE, PERSON, EXTERNAL, GROUP, GRID]],
    ..Grammar::GRAPH
};
