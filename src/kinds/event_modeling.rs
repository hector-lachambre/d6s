//! Commands, domain events and the read models they update.
use super::{
    Kind, boards,
    stages::{self, Layout},
};
use crate::grammar::*;
use crate::source::Choice;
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
        finish: stages::validate,
        ..Grammar::GRAPH
    },
    render: Some(|d, t, f| stages::render(d, t, f, Layout::Events)),
    ..Kind::GRAPH
};
