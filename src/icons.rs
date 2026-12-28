//! The icons: a built-in set drawn with a single stroke, the official set of AWS, and the SVG files of the author.

use std::path::Path;

use base64::{Engine, engine::general_purpose::STANDARD};

use crate::diagnostic::{Diagnostic, Result, Span};
use crate::model::{Diagram, Step};

macro_rules! icons {
    ($($name:literal),* $(,)?) => {
        const LINE_ICONS: &[(&str, &str)] = &[$(($name, include_str!(concat!("../assets/icons/", $name, ".svg")))),*];
    };
}

icons![
    "activity",
    "bell",
    "browser",
    "bucket",
    "calendar",
    "card",
    "chart",
    "chat",
    "check",
    "clock",
    "cloud",
    "cluster",
    "code",
    "dashboard",
    "edit",
    "external",
    "eye",
    "file",
    "folder",
    "font",
    "function",
    "gateway",
    "globe",
    "home",
    "image",
    "key",
    "laptop",
    "location",
    "lock",
    "mail",
    "mesh",
    "mobile",
    "model",
    "network",
    "package",
    "people",
    "person",
    "pipeline",
    "processor",
    "queue",
    "repo",
    "search",
    "server",
    "service",
    "shield",
    "shop",
    "store",
    "trace",
    "truck",
    "warning",
];

/// Words that people try first, and the built-in icon that shows the same.
const SYNONYMS: [(&str, &str); 34] = [
    ("alert", "warning"),
    ("computer", "laptop"),
    ("database", "store"),
    ("date", "calendar"),
    ("db", "store"),
    ("delivery", "truck"),
    ("desktop", "laptop"),
    ("document", "file"),
    ("email", "mail"),
    ("error", "warning"),
    ("gear", "service"),
    ("git", "repo"),
    ("house", "home"),
    ("internet", "globe"),
    ("map", "location"),
    ("message", "chat"),
    ("metrics", "chart"),
    ("money", "card"),
    ("notification", "bell"),
    ("password", "key"),
    ("payment", "card"),
    ("phone", "mobile"),
    ("photo", "image"),
    ("picture", "image"),
    ("pin", "location"),
    ("security", "shield"),
    ("settings", "service"),
    ("statistics", "chart"),
    ("team", "people"),
    ("time", "clock"),
    ("user", "person"),
    ("users", "people"),
    ("web", "globe"),
    ("world", "globe"),
];

/// One `<symbol>` per line, sorted by name. See `assets/aws/import.py`.
const AWS_ICONS: &str = include_str!("../assets/aws/icons.svg");
/// The full name of a service, then its short one, which its icon has.
const AWS_SHORT_NAMES: &str = include_str!("../assets/aws/short-names.txt");
const AWS_PREFIX: &str = "aws/";
const AWS_GROUP_PREFIX: &str = "group-";
/// Ends the name of the version that AWS draws for dark backgrounds.
const AWS_DARK_SUFFIX: &str = "@dark";

pub const FILE_EXTENSION: &str = ".svg";
/// Starts the address of an icon that comes from a file, once it has been read.
const EMBEDDED: &str = "data:image/svg+xml;base64,";

pub enum Icon<'a> {
    /// Strokes on a 24 by 24 grid, painted in the colour of the text around them.
    Line(&'static str),
    /// Shapes with their own colours, on a square grid of this size.
    Colored { shapes: &'static str, size: f64 },
    /// A picture on its own, held by its address: its styles and its identifiers cannot reach the rest of the drawing.
    Embedded(&'a str),
}

/// Whether an author can write this. An address is not a name: it goes in the drawing as it is.
pub fn is_name(name: &str) -> bool {
    is_file(name) || !name.starts_with(EMBEDDED) && find(name).is_some()
}

/// Whether this is the path of a file, and not the name of an icon.
fn is_file(name: &str) -> bool {
    name.ends_with(FILE_EXTENSION)
}

/// The words of a name, without the set or the folder it comes from.
pub fn label(name: &str) -> String {
    let name = name.rsplit('/').next().unwrap_or(name);
    name.strip_suffix(FILE_EXTENSION).unwrap_or(name).replace('-', " ")
}

/// Whether an icon keeps its colours whatever is around it.
pub fn has_own_colors(name: &str) -> bool {
    name.starts_with(AWS_PREFIX) || name.starts_with(EMBEDDED)
}

/// Reads the icons that are files, relative to `base`, and puts their content in the diagram.
pub fn embed_files(diagram: &mut Diagram, base: &Path) -> Result<()> {
    let nodes = diagram.nodes.iter_mut().map(|node| (&mut node.icon, node.span));
    let groups = diagram.groups.iter_mut().map(|group| (&mut group.icon, group.span));
    let edges = diagram.steps.iter_mut().filter_map(|step| match step {
        Step::Message(edge) => Some((&mut edge.icon, edge.span)),
        _ => None,
    });
    for (icon, span) in nodes.chain(groups).chain(edges) {
        if let Some(path) = icon.as_deref().filter(|name| is_file(name)) {
            *icon = Some(embed(path, base, span)?);
        }
    }
    Ok(())
}

fn embed(path: &str, base: &Path, span: Span) -> Result<String> {
    let svg = std::fs::read_to_string(base.join(path)).map_err(|error| {
        Diagnostic::at(span, format!("cannot read the icon `{path}`: {error}"))
            .help("the path of an icon starts from the folder of the source")
    })?;
    // Git can write the end of the lines as Windows does, and the same source must give the same drawing.
    let svg = svg.replace("\r\n", "\n");
    #[cfg(not(target_arch = "wasm32"))]
    if let Err(error) = crate::png::check(&svg) {
        return Err(Diagnostic::at(span, format!("the icon `{path}` is not a valid SVG: {error}")));
    }
    Ok(format!("{EMBEDDED}{}", STANDARD.encode(svg)))
}

pub fn find(name: &str) -> Option<Icon<'_>> {
    if name.starts_with(EMBEDDED) {
        return Some(Icon::Embedded(name));
    }
    match name.strip_prefix(AWS_PREFIX) {
        Some(name) => aws(name),
        None => {
            let (_, svg) = LINE_ICONS.iter().find(|(icon, _)| *icon == name)?;
            Some(Icon::Line(inner(svg, "</svg>")?))
        }
    }
}

/// The icon, in the version made for a dark background when there is one.
pub fn find_on_dark(name: &str) -> Option<Icon<'_>> {
    name.strip_prefix(AWS_PREFIX).and_then(|name| aws(&format!("{name}{AWS_DARK_SUFFIX}"))).or_else(|| find(name))
}

pub fn line_names() -> impl Iterator<Item = &'static str> {
    LINE_ICONS.iter().map(|(name, _)| *name)
}

/// The built-in icon to show what `word` says.
pub fn synonym(word: &str) -> Option<&'static str> {
    SYNONYMS.iter().find(|(known, _)| *known == word).map(|(_, icon)| *icon)
}

/// The icons an element can take, without `aws/`. Those of the groups belong to their frame.
pub fn aws_names() -> impl Iterator<Item = &'static str> {
    AWS_ICONS
        .lines()
        .filter_map(|line| line.strip_prefix("<symbol id=\"")?.split('"').next())
        .filter(|name| !name.starts_with(AWS_GROUP_PREFIX) && !name.ends_with(AWS_DARK_SUFFIX))
}

/// AWS icons whose name holds `text`, or whose service does in full, shortest first.
pub fn aws_matches(text: &str) -> Vec<&'static str> {
    let services = AWS_SHORT_NAMES.lines().filter_map(|line| line.split_once(' '));
    let known: Vec<_> = services.filter(|(full, _)| full.contains(text)).map(|(_, short)| short).collect();
    let mut found: Vec<_> = aws_names().filter(|name| name.contains(text) || known.contains(name)).collect();
    found.sort_by_key(|name| (name.len(), *name));
    found
}

/// The icon whose name is the start of this one: AWS often shortens the names of its services, as `quicksight` to `quick`.
pub fn aws_renamed(old: &str) -> Option<&'static str> {
    const SHORTEST: usize = 4;
    aws_names().filter(|name| name.len() >= SHORTEST && old.starts_with(name)).max_by_key(|name| name.len())
}

fn aws(name: &str) -> Option<Icon<'static>> {
    let opening = format!("<symbol id=\"{name}\" viewBox=\"0 0 ");
    let line = AWS_ICONS.lines().find(|line| line.starts_with(&opening))?;
    let size = line[opening.len()..].split(' ').next()?.parse().ok()?;
    Some(Icon::Colored { shapes: inner(line, "</symbol>")?, size })
}

/// What an element holds, between its opening tag and `closing`.
fn inner(svg: &'static str, closing: &str) -> Option<&'static str> {
    Some(svg[svg.find('>')? + 1..svg.rfind(closing)?].trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_synonym_leads_to_an_icon_and_is_none() {
        for (word, icon) in SYNONYMS {
            assert!(line_names().any(|name| name == icon) && line_names().all(|name| name != word), "{word}");
        }
    }

    #[test]
    fn every_aws_icon_can_be_found() {
        assert!(aws_names().count() > 700);
        assert!(aws_names().step_by(40).all(|name| find(&format!("aws/{name}")).is_some()));
    }

    #[test]
    fn a_service_is_found_by_its_full_name() {
        for line in AWS_SHORT_NAMES.lines() {
            let (full, short) = line.split_once(' ').unwrap();
            assert_eq!(aws_matches(full)[0], short);
        }
        assert_eq!(aws_matches("simple-queue"), ["sqs"]);
    }
}
