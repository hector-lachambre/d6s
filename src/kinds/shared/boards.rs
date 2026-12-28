//! Elements with options of their own, such as the cards of a board. The source is read into records, which the kind turns
//! once into the content it draws.

use crate::diagnostic::{Diagnostic, Result};
use crate::language::grammar::Icon;
use crate::language::parser::Builder;
use crate::language::source::{Options, Statement};
use crate::model::{Diagram, NodeId, Role};

/// An element, the word that declares it and its options.
#[derive(Debug, Clone)]
pub struct Record {
    pub id: NodeId,
    pub word: &'static str,
    pub options: Options,
}

impl Record {
    /// The text of an option, empty when it is missing.
    pub fn text(&self, key: &str) -> String {
        self.options.text(key).unwrap_or_default()
    }
}

/// Every element of the source, in its order: the rank of a record is the identifier of its node.
#[derive(Debug, Clone, Default)]
pub struct Records(Vec<Record>);

impl Records {
    pub fn get(&self, id: NodeId) -> &Record {
        &self.0[id]
    }

    pub fn named(&self, word: &str) -> Vec<&Record> {
        self.0.iter().filter(|record| record.word == word).collect()
    }

    pub fn ids(&self, word: &str) -> Vec<NodeId> {
        self.0.iter().filter(|record| record.word == word).map(|record| record.id).collect()
    }

    pub fn children(&self, diagram: &Diagram, parent: &Record) -> impl Iterator<Item = &Record> {
        self.0.iter().filter(move |record| diagram.nodes[record.id].holder == Some(parent.id))
    }

    /// The record that an option names, wherever it is declared.
    pub fn reference(&self, diagram: &Diagram, record: &Record, key: &str, target: &str) -> Result<Option<&Record>> {
        let Some((name, span)) = record.options.value(key) else { return Ok(None) };
        let named = |candidate: &&Record| candidate.word == target && diagram.nodes[candidate.id].name == name;
        self.0.iter().find(named).map(Some).ok_or_else(|| {
            Diagnostic::at(span, format!("the reference `{name}` needs a `{target}` declaration"))
                .help(format!("declare `{target} {name}` or change the reference"))
        })
    }

    /// Checks that there is a parent, and that each child stands in one.
    pub fn check_nesting(&self, diagram: &Diagram, parent: &str, child: &str) -> Result<()> {
        for record in self.named(child) {
            let node = &diagram.nodes[record.id];
            if node.holder.is_none() {
                return Err(Diagnostic::at(node.span, format!("a {child} belongs in a {parent}"))
                    .help(format!("move it into a `{parent}` block")));
            }
        }
        if self.named(parent).is_empty() {
            return Err(Diagnostic::new(format!("this diagram needs a {parent}"))
                .help(format!("add `{parent} first {{ ... }}`")));
        }
        Ok(())
    }
}

/// Turns the records into the content of the kind.
pub fn resolve<T: Send + Sync + 'static>(
    diagram: &mut Diagram,
    read: impl FnOnce(&Diagram, &Records) -> Result<T>,
) -> Result<()> {
    let records = std::mem::take(diagram.content.get_mut::<Records>());
    let content = read(diagram, &records)?;
    diagram.content.set(content);
    Ok(())
}

/// Reads an element whose `required` options cannot be blank.
pub fn record(
    builder: &mut Builder,
    mut statement: Statement,
    word: &'static str,
    required: &[&'static str],
) -> Result<()> {
    let id = builder.element(word, Role::Item, Icon::None, &mut statement)?;
    statement.end()?;
    let options = statement.options;
    let is_blank = |key: &&&str| options.text(key).is_none_or(|text| text.trim().is_empty());
    if let Some(key) = required.iter().find(is_blank) {
        let choices = builder.grammar.keyword(word).map_or(&[][..], |keyword| keyword.options);
        let example = choices.iter().find(|choice| choice.name == *key).map(|choice| choice.example());
        let node = &builder.diagram.nodes[id];
        return Err(Diagnostic::at(node.span, format!("`{}` needs `{key}`", node.name))
            .help(format!("add `{}`", example.unwrap_or_else(|| (*key).to_owned()))));
    }
    builder.diagram.content.get_mut::<Records>().0.push(Record { id, word, options });
    Ok(())
}

/// Reads an element that holds others between its braces.
pub fn column(
    builder: &mut Builder,
    mut statement: Statement,
    word: &'static str,
    children: &[&str],
    required: &[&'static str],
) -> Result<()> {
    let block = statement.block.take().ok_or_else(|| {
        Diagnostic::at(statement.span, format!("the contents of a {word} go between braces"))
            .help("add a block after the title")
    })?;
    for child in &block {
        if !child.words.clone().word().is_some_and(|(key, _)| children.contains(&key.as_str())) {
            return Err(Diagnostic::at(child.span, format!("unexpected statement inside a {word}"))
                .help(format!("use {}", children.join(" or "))));
        }
    }
    let id = builder.diagram.nodes.len();
    record(builder, statement, word, required)?;
    builder.inside_block(|builder| builder.read(block))?;
    for child in &mut builder.diagram.nodes[id + 1..] {
        child.holder = Some(id);
    }
    Ok(())
}
