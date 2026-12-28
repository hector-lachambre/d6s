//! The kinds of diagrams, one module for each.
//!
//! A kind is its language ([`Grammar`]) and what the engine can do for it ([`Traits`]). The rest of the compiler reads both,
//! and never asks which kind it draws. To add one: a module with its `KIND`, a line in [`ALL`], a page
//! in `docs/kinds/` and its row in the README.

mod architecture;
mod aws;
mod bar;
mod classes;
mod data_flow;
mod db_schema;
mod dependency;
mod deployment;
mod donut;
mod entities;
mod event_modeling;
mod feedback_loop;
mod fishbone;
mod flowchart;
mod gantt;
mod git_graph;
mod heatmap;
mod journey;
mod kanban;
mod layers;
mod line;
mod matrix;
mod mindmap;
mod packet;
mod pyramid;
mod quadrant;
mod radar;
mod sankey;
mod scatter;
mod schedule_network;
mod sequence;
mod service_blueprint;
mod shared;
mod states;
mod story_map;
mod swimlane;
mod timeline;
mod traceability;
mod tree;
mod treemap;
mod venn;
mod views;
mod wardley;
mod waterfall;

use crate::diagnostic::{Diagnostic, Result, closest};
use crate::drawing::text::Fonts;
use crate::drawing::theme::Theme;
use crate::graph::Traits;
use crate::language::grammar::Grammar;
use crate::model::Diagram;

pub static ALL: [&Kind; 42] = [
    &architecture::KIND,
    &flowchart::KIND,
    &aws::KIND,
    &sequence::KIND,
    &entities::KIND,
    &classes::KIND,
    &timeline::KIND,
    &gantt::KIND,
    &git_graph::KIND,
    &states::KIND,
    &swimlane::KIND,
    &layers::KIND,
    &sankey::KIND,
    &tree::KIND,
    &mindmap::KIND,
    &quadrant::KIND,
    &bar::KIND,
    &donut::KIND,
    &treemap::KIND,
    &radar::KIND,
    &packet::KIND,
    &heatmap::KIND,
    &line::KIND,
    &scatter::KIND,
    &waterfall::KIND,
    &pyramid::KIND,
    &journey::KIND,
    &service_blueprint::KIND,
    &event_modeling::KIND,
    &kanban::KIND,
    &story_map::KIND,
    &fishbone::KIND,
    &venn::KIND,
    &feedback_loop::KIND,
    &dependency::KIND,
    &wardley::KIND,
    &deployment::KIND,
    &data_flow::KIND,
    &matrix::KIND,
    &traceability::KIND,
    &db_schema::KIND,
    &schedule_network::KIND,
];

/// Draws a whole diagram.
pub type Render = fn(&Diagram, &Theme, &Fonts) -> Result<String>;

#[derive(Debug, Clone, Copy)]
pub enum Layout {
    Graph(&'static Traits),
    Fixed(Render),
}

/// A view can arrange a resolved diagram and check its shape. Only the kind owns a grammar.
#[derive(Debug)]
pub struct View {
    pub name: &'static str,
    /// Words that people write for it as if it were a kind.
    pub aliases: &'static [&'static str],
    pub page: &'static str,
    pub check: fn(&Diagram) -> Result<()>,
    pub layout: Layout,
}

impl View {
    const fn new(name: &'static str, page: &'static str, render: Render) -> Self {
        Self { name, aliases: &[], page, check: |_| Ok(()), layout: Layout::Fixed(render) }
    }

    pub fn is_fixed(&self) -> bool {
        matches!(self.layout, Layout::Fixed(_))
    }
}

/// What a diagram is about. Each kind has its vocabulary, its look and its idea of a good composition.
#[derive(Debug)]
pub struct Kind {
    pub name: &'static str,
    /// What it shows, as in the README.
    pub help: &'static str,
    /// Its documentation, with a source to copy.
    pub page: &'static str,
    pub views: &'static [&'static View],
    pub grammar: Grammar,
    pub traits: Traits,
    /// For a kind that leaves nothing to compose.
    pub render: Option<Render>,
    /// Fixed layouts opt in when they can identify nodes and links.
    pub interactive: Option<Render>,
    /// What compiles, but may confuse the reader.
    pub warnings: fn(&Diagram) -> Vec<Diagnostic>,
}

/// The words of a kind that open a block of members.
pub fn member_words(kind: &str) -> Vec<&'static str> {
    let grammar = Kind::named(kind).map(|kind| &kind.grammar).filter(|grammar| grammar.has_members);
    let words = grammar.into_iter().flat_map(Grammar::keywords).map(|keyword| keyword.word);
    words.filter(|word| grammar.is_some_and(|grammar| grammar.holds_fields(word))).collect()
}

impl Kind {
    /// Elements in groups and links between them, composed by the engine.
    const GRAPH: Kind = Kind {
        name: "",
        help: "",
        page: "",
        views: &[],
        grammar: Grammar::GRAPH,
        traits: Traits::STANDARD,
        render: None,
        interactive: None,
        warnings: unexplained_dashes,
    };

    pub fn named(name: &str) -> Option<&'static Kind> {
        ALL.into_iter().find(|kind| kind.name == name)
    }

    pub fn view(&self, name: &str) -> Option<&'static View> {
        self.views.iter().copied().find(|view| view.name == name)
    }

    /// The kind that the author asks for, or what to write instead.
    pub fn find(word: &str) -> Result<&'static Kind> {
        Kind::named(word).ok_or_else(|| {
            let mut views = ALL.into_iter().flat_map(|kind| kind.views.iter().map(move |view| (kind, view)));
            if let Some((parent, view)) = views.find(|(_, view)| view.name == word || view.aliases.contains(&word)) {
                let view = view.name;
                return Diagnostic::new(format!("use the `{view}` view of `{}` for `{word}`", parent.name)).help(
                    format!(
                        "write `{} \"Title\" [view: {view}]` or run `d6s new {} example.d6s --view {view}`",
                        parent.name, parent.name
                    ),
                );
            }
            if word == "medallion" {
                return Diagnostic::new("data quality tiers use ordinary layers")
                    .help("run `d6s new layers example.d6s --view columns` and name the layers after your tiers");
            }
            if word == "unit-grid" {
                return Diagnostic::new("the unit grid is no longer supported")
                    .help("use a bar with the percentage or a donut with the count and its complement");
            }
            Diagnostic::new(format!("`{word}` is not a kind of diagram")).help(match Kind::close_to(word) {
                Some(kind) => format!("did you mean `{}`?", kind.name),
                None => format!("the first word of a source is its kind. The kinds are {}", Kind::names()),
            })
        })
    }

    pub fn names() -> String {
        ALL.map(|kind| format!("`{}`", kind.name)).join(", ")
    }

    /// The source to copy of its page.
    pub fn starter(&self) -> &'static str {
        self.example(self.page)
    }

    pub fn example(&self, page: &'static str) -> &'static str {
        let mut blocks = page.split("```").skip(1).step_by(2).map(str::trim);
        let start = format!("{} \"", self.name);
        blocks.find(|block| block.starts_with(&start)).expect("every page has a source to copy")
    }

    /// The kind that the author may have meant: another name for it, or the same one with a typing mistake.
    pub fn close_to(word: &str) -> Option<&'static Kind> {
        let known = word.to_lowercase().replace('-', "");
        let has_alias = |kind: &&Kind| kind.grammar.aliases.contains(&known.as_str());
        ALL.into_iter()
            .find(has_alias)
            .or_else(|| closest(word, ALL.iter().map(|kind| kind.name)).and_then(Kind::named))
    }
}

fn unexplained_dashes(diagram: &Diagram) -> Vec<Diagnostic> {
    let dashed = diagram.edges().find(|edge| edge.dashed && diagram.legend.dashed.is_none());
    let warning = dashed.map(|edge| {
        Diagnostic::at(edge.span, "nothing tells the reader what a dashed link means")
            .warning()
            .help("add `[legend-dashed: \"Asynchronous\"]` to the first line, or use `->`")
    });
    warning.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::ALL;

    fn sources(folder: &Path, found: &mut Vec<(String, String)>) {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                sources(&path, found);
            } else {
                found.push((path.display().to_string(), std::fs::read_to_string(&path).unwrap()));
            }
        }
    }

    #[test]
    fn the_view_selectors_match_the_registry() {
        use crate::language::source::Value;
        for family in ALL {
            let option = family.grammar.options.iter().find(|o| o.name == "view");
            if family.views.is_empty() {
                assert!(option.is_none());
                continue;
            }
            let option = option.unwrap();
            let Value::OneOf(names) = option.value else { panic!("expected a view selector") };
            assert_eq!(names, family.views.iter().map(|v| v.name).collect::<Vec<_>>());
            for &view in family.views {
                let source = family.example(view.page);
                let parsed = crate::language::parser::parse(source).unwrap();
                assert!(std::ptr::eq(parsed.kind, family));
                assert!(std::ptr::eq(parsed.view.unwrap(), view));
                let base = source.replacen(&format!("view: {}, ", view.name), "", 1);
                let plain = crate::language::parser::parse(&base).unwrap();
                assert!(std::ptr::eq(plain.kind, family) && plain.view.is_none());
            }
        }
    }

    /// Another name leads to one kind only, and is written as `Kind::close_to` reads it.
    #[test]
    fn the_other_names_are_not_ambiguous() {
        let mut known: Vec<String> = ALL.iter().map(|kind| kind.name.replace('-', "")).collect();
        for alias in ALL.iter().flat_map(|kind| kind.grammar.aliases) {
            assert_eq!(alias.to_lowercase().replace('-', ""), *alias);
            assert!(!known.iter().any(|name| name == alias), "{alias} is there twice");
            known.push((*alias).to_owned());
        }
    }

    /// An editor shows these texts, and the README has those of the kinds.
    #[test]
    fn everything_is_explained() {
        let readme = std::fs::read_to_string("README.md").unwrap();
        for kind in ALL {
            assert!(readme.contains(&format!("| {} |", kind.help)), "{}: {}", kind.name, kind.help);
            let grammar = &kind.grammar;
            let of_links = grammar.link.map_or(&[][..], |(_, options)| options);
            let options = grammar.keywords().flat_map(|keyword| keyword.options);
            let options = options.chain(grammar.options).chain(grammar.fields).chain(of_links);
            let texts = options.map(|choice| (choice.name, choice.help));
            for (word, help) in texts.chain(grammar.keywords().map(|keyword| (keyword.word, keyword.help))) {
                assert!(!help.is_empty() && !help.ends_with('.'), "{} {word}: `{help}`", kind.name);
            }
            for keyword in grammar.keywords() {
                assert!(keyword.usage().starts_with(&format!("{} ", keyword.word)), "{} {}", kind.name, keyword.word);
            }
        }
    }

    /// What a kind needs goes in its grammar or in its traits, where the next kind can use it too.
    #[test]
    fn nothing_but_the_kinds_knows_their_names() {
        let mut files = Vec::new();
        sources(Path::new("src"), &mut files);
        files.retain(|(path, _)| !path.starts_with("src/kinds"));
        assert!(files.len() > 20);
        let modules = ALL.map(|kind| format!("kinds::{}", kind.name.replace('-', "_")));
        for (path, content) in files {
            let code = content.split("#[cfg(test)]").next().unwrap();
            assert!(!code.contains("kind.name =="), "{path} compares the name of a kind");
            let named = modules.iter().find(|module| code.contains(*module));
            assert!(named.is_none(), "{path} uses {}", named.unwrap());
        }
    }
}
