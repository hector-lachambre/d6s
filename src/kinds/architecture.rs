//! Architecture: services, stores and queues, what they send to each other, and the groups they belong to.

use super::Kind;
use crate::grammar::*;

pub(super) const VIEW: crate::source::Choice<'static> =
    crate::source::Choice::one_of("view", &["it-state", "integration"], "Select a specialised view of this diagram");

pub static KIND: Kind = Kind {
    views: &[("it-state", &super::it_state::KIND), ("integration", &super::dp_integration::KIND)],
    name: "architecture",
    help: "Services, stores and queues, what they send to each other, the groups they belong to",
    page: include_str!("../../docs/kinds/architecture.md"),
    grammar: GRAMMAR,
    ..Kind::GRAPH
};

const GRAMMAR: Grammar = Grammar {
    aliases: &["c4", "component", "components", "system"],
    options: &[VIEW, DELTA, NUMBERED, SUBTITLE, LANGUAGE, THEME, LINKS, LEGEND_DASHED, LEGEND_HIGHLIGHT],
    keywords: &[&[SERVICE, STORE, QUEUE, PERSON, EXTERNAL, GROUP, GRID]],
    ..Grammar::GRAPH
};
