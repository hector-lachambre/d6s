//! Runtime topology with explicit network boundaries and positive replica counts.
use super::Kind;
use crate::diagnostic::Diagnostic;
use crate::graph::{Profile, Traits};
use crate::language::grammar::*;
use crate::language::source::Choice;
use crate::model::{Endpoint, Role};

pub static KIND: Kind = Kind {
    name: "deployment",
    help: "Runtime instances, network boundaries and replica counts",
    page: include_str!("../../docs/kinds/deployment.md"),
    grammar: Grammar {
        options: &[SUBTITLE, LANGUAGE, THEME, LEGEND_DASHED, LEGEND_HIGHLIGHT],
        keywords: &[&[
            Keyword { word: "environment", help: "A network or hosting boundary", options: &[ICON], ..GROUP },
            own(
                "instance",
                "instance api [replicas: 2]",
                "A running service inside an environment",
                &[
                    ICON,
                    DESCRIPTION,
                    HIGHLIGHT,
                    TOOLTIP,
                    HREF,
                    Choice::number("replicas", "2", "Number of identical instances"),
                ],
                |b, mut s| {
                    let id = b.element("instance", Role::Service, Icon::Default("server"), &mut s)?;
                    if let Some((count, span)) = s.options.value("replicas") {
                        let n = count.parse::<u32>().ok().filter(|n| *n > 0).ok_or_else(|| {
                            Diagnostic::at(span, "replicas must be a positive whole number").help("write `replicas: 2`")
                        })?;
                        b.diagram.nodes[id].title.push_str(&format!("\u{a0}×{n}"));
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
            if word == "external" && parent.is_some() {
                return Err(Diagnostic::at(span, "external clients belong outside environments")
                    .help("move this declaration outside the braces"));
            }
            if !matches!(word, "external" | "environment") && parent.is_none() {
                return Err(Diagnostic::at(span, "a runtime component needs an environment")
                    .help("place it inside `environment production { ... }`"));
            }
            Ok(())
        },
        check_link: |_, edge| {
            if !matches!((edge.from, edge.to), (Endpoint::Node(_), Endpoint::Node(_))) {
                return Err(Diagnostic::at(edge.span, "link deployed components directly")
                    .help("replace the environment with an instance"));
            }
            Ok(())
        },
        check: |d| {
            if d.groups.is_empty() {
                Err(Diagnostic::new("deployment needs an environment").help("declare an environment and its instances"))
            } else {
                Ok(())
            }
        },
        ..Grammar::GRAPH
    },
    traits: Traits { weights: Profile { span: 1, ..Profile::STANDARD }, ..Traits::STANDARD },
    ..Kind::GRAPH
};
