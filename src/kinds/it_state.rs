//! Department lanes with an annotated inventory and explicit exchanges.
use super::Kind;
use crate::diagnostic::Diagnostic;
use crate::grammar::*;
use crate::graph::{Frames, Traits};
use crate::model::{Endpoint, Role};
use crate::source::Choice;

pub static KIND: Kind = Kind {
    name: "architecture",
    help: "Current systems by department and the exchanges between them",
    page: include_str!("../../docs/views/it-state.md"),
    grammar: Grammar {
        options: &[super::architecture::VIEW, SUBTITLE, LANGUAGE, THEME, LEGEND_DASHED, LEGEND_HIGHLIGHT],
        keywords: &[&[
            Keyword { word: "zone", help: "A department or phase of work", options: &[ICON], ..GROUP },
            own(
                "system",
                "system drive [issue: \"No backups\"]",
                "A system as operated today",
                &[ICON, DESCRIPTION, HIGHLIGHT, Choice::text("issue", "A known operational issue")],
                |b, mut s| {
                    let id = b.element("system", Role::Service, Icon::Default("service"), &mut s)?;
                    if let Some((issue, span)) = s.options.value("issue") {
                        if issue.trim().is_empty() {
                            return Err(Diagnostic::at(span, "an issue cannot be blank")
                                .help("describe the issue or omit the option"));
                        }
                        let node = &mut b.diagram.nodes[id];
                        let prefix = b.diagram.language.words().issue;
                        let message = format!("{prefix} · {issue}");
                        node.description = Some(match node.description.take() {
                            Some(existing) if !existing.trim().is_empty() => {
                                let text = existing.trim_end();
                                let stop = if text.ends_with(['.', '!', '?']) { "" } else { "." };
                                format!("{text}{stop} {message}")
                            }
                            _ => message,
                        });
                    }
                    s.end()
                },
            ),
            STORE,
            QUEUE,
            EXTERNAL,
            GRID,
        ]],
        check_place: |word, _, parent, span| {
            if word != "zone" && parent.is_none() {
                return Err(Diagnostic::at(span, "systems belong inside zones").help("put this system inside a zone"));
            }
            if word == "zone" && parent.is_some() {
                return Err(Diagnostic::at(span, "zones contain systems and cannot be nested")
                    .help("use a separate zone for each department"));
            }
            Ok(())
        },
        check_link: |_, edge| {
            if !matches!((edge.from, edge.to), (Endpoint::Node(_), Endpoint::Node(_)))
                || edge.label.as_ref().is_none_or(|s| s.trim().is_empty())
            {
                return Err(Diagnostic::at(edge.span, "an exchange needs two systems and a label")
                    .help("write `a -> b \"CSV\"`"));
            }
            Ok(())
        },
        ..Grammar::GRAPH
    },
    traits: Traits { lanes: true, frames: Frames::LANES, text_limit: Some(232.0), ..Traits::STANDARD },
    ..Kind::GRAPH
};
