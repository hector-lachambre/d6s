//! Customer actions and the work above and below the line of visibility.
use super::Kind;
use super::shared::boards;
use super::shared::stages::{self, Notation};
use crate::language::grammar::*;
use crate::language::source::Choice;

pub static KIND: Kind = Kind {
    name: "service-blueprint",
    help: "Customer actions and the work above and below the line of visibility",
    page: include_str!("../../docs/kinds/service-blueprint.md"),
    grammar: Grammar {
        options: &[SUBTITLE, LANGUAGE, THEME],
        keywords: &[&[own(
            "stage",
            r#"stage pay [customer: "Pay", frontstage: "Send receipt", backstage: "Record sale"]"#,
            "One stage in reading order",
            &[
                Choice::text("customer", "What the customer does"),
                Choice::text("frontstage", "What the customer sees"),
                Choice::text("backstage", "Internal work"),
                Choice::text("support", "An optional supporting process"),
                HIGHLIGHT,
            ],
            |b, s| boards::record(b, s, "stage", &["customer", "frontstage", "backstage"]),
        )]],
        link: None,
        finish: |b| stages::finish(b, Notation::Blueprint),
        ..Grammar::GRAPH
    },
    render: Some(stages::render),
    ..Kind::GRAPH
};
