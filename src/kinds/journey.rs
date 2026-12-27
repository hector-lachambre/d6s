//! Actions, touchpoints and sentiment over time.
use super::{
    Kind, boards,
    stages::{self, Layout},
};
use crate::grammar::*;
use crate::source::Choice;
pub static KIND: Kind = Kind {
    name: "journey",
    help: "Actions, touchpoints and sentiment over time",
    page: include_str!("../../docs/kinds/journey.md"),
    grammar: Grammar {
        options: &[SUBTITLE, LANGUAGE, THEME],
        keywords: &[&[own(
            "stage",
            r#"stage plan [action: "Compare routes", touchpoint: "Map", feeling: 4]"#,
            "One stage in reading order",
            &[
                Choice::text("action", "What the person does"),
                Choice::text("touchpoint", "Where the interaction happens"),
                Choice::one_of("feeling", &["1", "2", "3", "4", "5"], "A rating from 1 to 5"),
                HIGHLIGHT,
            ],
            |b, s| boards::record(b, s, "stage", &["action", "touchpoint", "feeling"]),
        )]],
        link: None,
        finish: stages::validate,
        ..Grammar::GRAPH
    },
    render: Some(|d, t, f| stages::render(d, t, f, Layout::Journey)),
    ..Kind::GRAPH
};
