//! Named records in source order. A block binds its children to a single column.
use crate::diagnostic::{Diagnostic, Result};
use crate::grammar::Icon;
use crate::model::{Diagram, NodeId, Role};
use crate::parser::Builder;
use crate::source::{Options, Statement};

#[derive(Debug, Clone)]
pub struct Record {
    pub id: NodeId,
    pub word: &'static str,
    pub options: Options,
}

impl Record {
    pub fn text(&self, key: &str) -> String {
        self.options.text(key).unwrap_or_default()
    }
    pub fn required(&self, d: &Diagram, key: &str) -> Result<String> {
        self.options.text(key).filter(|text| !text.trim().is_empty()).ok_or_else(|| {
            let n = &d.nodes[self.id];
            let choice = d.kind.grammar.keyword(self.word).unwrap().options.iter().find(|c| c.name == key).unwrap();
            Diagnostic::at(n.span, format!("`{}` needs `{key}`", n.name)).help(format!("add `{}`", choice.example()))
        })
    }
}

pub fn record(b: &mut Builder, mut s: Statement, word: &'static str, required: &[&str]) -> Result<()> {
    let id = b.element(word, Role::Item, Icon::None, &mut s)?;
    s.end()?;
    if b.diagram.nodes[id].title.trim().is_empty() {
        return Err(Diagnostic::at(b.diagram.nodes[id].span, format!("a {word} needs a title"))
            .help("write a title or leave it out to use the identifier"));
    }
    let item = Record { id, word, options: s.options };
    for k in required {
        item.required(&b.diagram, k)?;
    }
    b.diagram.records.push(item);
    Ok(())
}

pub fn column(
    b: &mut Builder,
    mut s: Statement,
    word: &'static str,
    children: &[&str],
    required: &[&str],
) -> Result<()> {
    let block = s.block.take().ok_or_else(|| {
        Diagnostic::at(s.span, format!("the contents of a {word} go between braces"))
            .help("add a block after the title")
    })?;
    for child in &block {
        if !child.words.clone().word().is_some_and(|(key, _)| children.contains(&key.as_str())) {
            return Err(Diagnostic::at(child.span, format!("unexpected statement inside a {word}"))
                .help(format!("use {}", children.join(" or "))));
        }
    }
    let id = b.diagram.nodes.len();
    record(b, s, word, required)?;
    b.inside_block(|b| b.read(block))?;
    for child in &mut b.diagram.nodes[id + 1..] {
        child.holder = Some(id);
    }
    Ok(())
}

pub fn validate(b: &Builder, parent: &str, child: &str) -> Result<()> {
    let d = &b.diagram;
    for r in &d.records {
        if r.word == child && d.nodes[r.id].holder.is_none() {
            return Err(Diagnostic::at(d.nodes[r.id].span, format!("a {child} belongs in a {parent}"))
                .help(format!("move it into a `{parent}` block")));
        }
    }
    if !d.records.iter().any(|r| r.word == parent) {
        return Err(Diagnostic::at(b.header, format!("this diagram needs a {parent}"))
            .help(format!("add `{parent} first {{ ... }}`")));
    }
    Ok(())
}

pub fn named<'a>(d: &'a Diagram, word: &str) -> Vec<&'a Record> {
    d.records.iter().filter(|r| r.word == word).collect()
}

pub fn children<'a>(d: &'a Diagram, parent: &Record) -> impl Iterator<Item = &'a Record> {
    d.records.iter().filter(move |r| d.nodes[r.id].holder == Some(parent.id))
}

/// Resolve a typed reference without relying on declaration order.
pub fn reference<'a>(d: &'a Diagram, r: &Record, key: &str, target: &str) -> Result<Option<&'a Record>> {
    let Some((name, span)) = r.options.value(key) else { return Ok(None) };
    d.records
        .iter()
        .find(|candidate| candidate.word == target && d.nodes[candidate.id].name == name)
        .map(Some)
        .ok_or_else(|| {
            Diagnostic::at(span, format!("the reference `{name}` needs a `{target}` declaration"))
                .help(format!("declare `{target} {name}` or change the reference"))
        })
}

/// One labelled assignment per ordered pair of records.
pub struct Assignment<'a> {
    pub from: &'a Record,
    pub to: &'a Record,
    pub label: &'a str,
    pub span: crate::diagnostic::Span,
}
pub fn assignments(d: &Diagram) -> Result<Vec<Assignment<'_>>> {
    use crate::model::Endpoint;
    let mut seen = std::collections::BTreeSet::new();
    let mut entries = Vec::new();
    for edge in d.edges() {
        let (Endpoint::Node(a), Endpoint::Node(b)) = (edge.from, edge.to) else {
            unreachable!("record assignments do not use groups")
        };
        if edge.dashed {
            return Err(Diagnostic::at(edge.span, "assignments require a solid arrow").help("replace `..>` with `->`"));
        }
        if edge.both_ways || edge.label.as_ref().is_none_or(|s| s.trim().is_empty()) {
            return Err(
                Diagnostic::at(edge.span, "this link needs a direction and a label").help("write `a -> b \"label\"`")
            );
        }
        if !seen.insert((a, b)) {
            return Err(Diagnostic::at(edge.span, "duplicate assignment").help("write one label for this pair"));
        }
        entries.push(Assignment {
            from: &d.records[a],
            to: &d.records[b],
            label: edge.label.as_deref().unwrap(),
            span: edge.span,
        });
    }
    Ok(entries)
}
