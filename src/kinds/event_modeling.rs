//! Commands, domain events and the read models they update.
use super::Kind;
use super::shared::boards;
use super::shared::stages::{self, Notation};
use crate::language::grammar::*;
use crate::language::source::Choice;

pub static KIND: Kind = Kind {
    name: "event-modeling",
    help: "Commands, domain events and the read models they update",
    page: include_str!("../../docs/kinds/event-modeling.md"),
    grammar: Grammar {
        options: &[SUBTITLE, LANGUAGE, THEME],
        keywords: &[&[own(
            "stage",
            r#"stage scan [command: "Scan ticket", event: "Ticket scanned", view: "Attendance"]"#,
            "One stage in reading order",
            &[
                Choice::text("command", "An instruction to change the system"),
                Choice::text("event", "A fact recorded after the command"),
                Choice::text("view", "The updated read model"),
                HIGHLIGHT,
            ],
            |b, s| boards::record(b, s, "stage", &["command", "event", "view"]),
        )]],
        link: None,
        finish: |b| stages::finish(b, Notation::Events),
        ..Grammar::GRAPH
    },
    render: Some(stages::render),
    ..Kind::GRAPH
};
