//! `d6s`, a deterministic diagram compiler.
//!
//! The source says what the diagram holds and, when it matters, how it is composed. The compiler
//! owns everything that is measured: sizes, spacing, routes, labels. The same source always gives the
//! same bytes. A composition can be kept in a lock, so that it outlives a change of wording.

pub mod diagnostic;
mod drawing;
mod elements;
mod graph;
mod kinds;
mod language;
mod model;
mod page;
mod quantity;
mod time;
#[cfg(target_arch = "wasm32")]
mod wasm;
mod words;

use std::path::Path;

pub use diagnostic::{Diagnostic, Result};
#[cfg(not(target_arch = "wasm32"))]
pub use drawing::png::to_png;
pub use language::diff::{Difference, Version, diff};
pub use language::editor;

use drawing::icons;
use drawing::text::Fonts;
use drawing::theme::Theme;
use elements::delta;
use elements::shapes::Content;
use graph::Drawing;
use kinds::Kind;
use language::{lock, parser};
use model::Diagram;

#[derive(Debug, Clone, Default)]
pub struct Options {
    /// Overrides the theme named in the source.
    pub theme: Option<String>,
    /// The lock written by a previous compilation. Ignored once the structure has changed.
    pub lock: Option<String>,
}

/// A finished drawing, and what its author should know about it.
#[derive(Debug, Clone)]
pub struct Compiled {
    pub svg: String,
    pub warnings: Vec<Diagnostic>,
    /// The composition to keep for the next time, when the compiler had to look for one.
    pub lock: Option<String>,
}

/// Compiles a source to a standalone SVG. Theme and icon files are looked up from `base`.
pub fn compile(source: &str, base: &Path, options: &Options) -> Result<Compiled> {
    compile_with_theme(source, base, options, false).map(|result| result.drawing)
}

/// Compile both SVGs using one composition. Fixed layouts without interactive support return no second drawing.
pub fn compile_interactive(source: &str, base: &Path, options: &Options) -> Result<(Compiled, Option<String>)> {
    compile_with_theme(source, base, options, true).map(|result| (result.drawing, result.interactive))
}

struct Output {
    drawing: Compiled,
    interactive: Option<String>,
    #[cfg(target_arch = "wasm32")]
    theme: Theme,
}

fn compile_with_theme(source: &str, base: &Path, options: &Options, interactive: bool) -> Result<Output> {
    let (diagram, theme, fonts) = read(source, base, options.theme.as_deref())?;
    let (svg, lock, interactive) = match diagram.renderer() {
        Some(render) => {
            let svg = render(&diagram, &theme, &fonts)?;
            let extra = diagram.kind.interactive.filter(|_| interactive && diagram.view.is_none());
            (svg, None, extra.map(|draw| draw(&diagram, &theme, &fonts)).transpose()?)
        }
        None => {
            let Composition { contents, drawing, lock } = compose(source, &diagram, &fonts, options)?;
            let draw = |active| graph::render(&diagram, &drawing, &contents, &theme, &fonts, active);
            (draw(false), lock, interactive.then(|| draw(true)))
        }
    };
    Ok(Output {
        drawing: Compiled { svg, warnings: warnings(&diagram), lock },
        interactive,
        #[cfg(target_arch = "wasm32")]
        theme,
    })
}

/// What can be said about a source without composing it, which takes no time: everything but what a `grid` makes impossible
/// or what has no room.
pub fn check(source: &str, base: &Path) -> Vec<Diagnostic> {
    read(source, base, None).map_or_else(|error| vec![error], |(diagram, ..)| warnings(&diagram))
}

fn read(source: &str, base: &Path, theme: Option<&str>) -> Result<(Diagram, Theme, Fonts)> {
    let mut diagram = parser::parse(source)?;
    for (icon, span) in diagram.icons_mut().filter(|(icon, _)| icons::is_file(icon)) {
        *icon = icons::embed(icon, base, span)?;
    }
    let fonts = Fonts::new();
    let theme = Theme::load(theme.or(diagram.theme.as_deref()).unwrap_or("light"), base)?;
    Ok((diagram, theme, fonts))
}

fn warnings(diagram: &Diagram) -> Vec<Diagnostic> {
    [(diagram.kind.warnings)(diagram), delta::warnings(diagram)].concat()
}

/// A first source to change, for this kind of diagram.
pub fn starter(kind: &str) -> Result<&'static str> {
    Kind::find(kind).map(Kind::starter)
}

/// A starter for a named view, using the same view registry as the parser.
pub fn starter_view(kind: &str, view: &str) -> Result<&'static str> {
    let family = Kind::find(kind)?;
    family.view(view).map(|v| family.example(v.page)).ok_or_else(|| {
        let options: Vec<_> = family.views.iter().map(|v| format!("`{}`", v.name)).collect();
        Diagnostic::new(format!("`{kind}` has no view named `{view}`")).help(if options.is_empty() {
            "omit --view".to_owned()
        } else {
            format!("choose from {}", options.join(", "))
        })
    })
}

/// Icon names: the built-in ones, or those of the AWS set that hold `search`.
pub fn icon_names(aws: bool, search: &str) -> Vec<String> {
    if aws {
        icons::aws_matches(search).into_iter().map(|name| format!("aws/{name}")).collect()
    } else {
        icons::line_names().filter(|name| name.contains(search)).map(str::to_owned).collect()
    }
}

/// The composition the compiler chose, written as a `grid` block ready to paste in the source.
pub fn grid(source: &str, options: &Options) -> Result<String> {
    let diagram = parser::parse(source)?;
    if let Some(view) = diagram.view.filter(|view| view.is_fixed()) {
        return Err(Diagnostic::new(format!("the `{}` view has a fixed layout", view.name))
            .help("omit the view to use the default layout"));
    }
    if !diagram.kind.grammar.has_grid() {
        return Err(Diagnostic::new(format!("`{}` has no grid", diagram.kind.name))
            .help("the order of the source decides where everything goes"));
    }
    let composition = compose(source, &diagram, &Fonts::new(), options)?;
    Ok(write_grid(&diagram, &composition.drawing))
}

struct Composition {
    contents: Vec<Content>,
    drawing: Drawing,
    lock: Option<String>,
}

/// Draws the composition of the source or of the lock, or looks for one.
fn compose(source: &str, diagram: &Diagram, fonts: &Fonts, options: &Options) -> Result<Composition> {
    let is_free = diagram.grid.is_none();
    if let Some(grid) = options.lock.as_deref().filter(|_| is_free).and_then(|lock| lock::read(lock, diagram)) {
        // A damaged lock, or texts that no longer fit, are no reason to fail: look for a composition again.
        let kept = parser::parse(&format!("{source}\n{grid}")).and_then(|diagram| graph::lay_out(&diagram, fonts));
        if let Ok((contents, drawing)) = kept {
            return Ok(Composition { contents, drawing, lock: None });
        }
    }
    let (contents, drawing) = graph::lay_out(diagram, fonts)?;
    let lock = is_free.then(|| lock::write(diagram, &write_grid(diagram, &drawing)));
    Ok(Composition { contents, drawing, lock })
}

fn write_grid(diagram: &Diagram, drawing: &Drawing) -> String {
    let columns = drawing.cells.iter().map(|c| c.right).max().unwrap_or(0) + 1;
    let rows = drawing.cells.iter().map(|c| c.bottom).max().unwrap_or(0) + 1;
    let name_at = |x: usize, y: usize| {
        let node =
            drawing.cells.iter().position(|c| (c.left..=c.right).contains(&x) && (c.top..=c.bottom).contains(&y));
        node.map_or(".", |node| diagram.nodes[node].name.as_str())
    };
    let widths: Vec<usize> =
        (0..columns).map(|x| (0..rows).map(|y| name_at(x, y).chars().count()).max().unwrap_or(1)).collect();
    let mut out = String::from("grid {\n");
    for y in 0..rows {
        let row: Vec<String> =
            widths.iter().enumerate().map(|(x, &width)| format!("{:width$}", name_at(x, y))).collect();
        out.push_str(&format!("  {}\n", row.join("  ").trim_end()));
    }
    out.push_str("}\n");
    out
}
