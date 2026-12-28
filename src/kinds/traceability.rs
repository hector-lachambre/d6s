//! A trace may skip stages. Draw a connector only between adjacent records.
use super::Kind;
use super::shared::boards::{self, Record, Records};
use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, Link, MARGIN};
use crate::drawing::text::{Fonts, LABEL, NAME};
use crate::drawing::theme::Theme;
use crate::language::grammar::*;
use crate::language::source::Choice;
use crate::model::{Diagram, Node, NodeId};
use std::collections::BTreeMap;

const VIEW: Choice<'static> = Choice::one_of("view", &["table"], "Choose a layout for the same data");

pub static KIND: Kind = Kind {
    views: &[&super::views::trace_table::VIEW],
    name: "traceability",
    help: "Linked records across stages, with missing links shown explicitly",
    page: include_str!("../../docs/kinds/traceability.md"),
    grammar: Grammar {
        options: &[VIEW, SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[
            own("stage", "stage source { ... }", "One column of related records", &[], |b, s| {
                boards::column(b, s, "stage", &["item"], &[])
            }),
            own("item", "item feed", "An identifiable record in a stage", &[], |b, s| {
                boards::record(b, s, "item", &[])
            }),
            own("trace", "trace sales [items: feed, report]", "One path through the declared stages", TRACE, |b, s| {
                boards::record(b, s, "trace", &["items"])
            }),
        ]],
        link: None,
        finish: |b| boards::resolve(&mut b.diagram, Traces::read),
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

const TRACE: &[Choice] =
    &[HIGHLIGHT, Choice::names("items", "feed, report", "Records in stage order, omitting missing stages")];

pub(super) struct Traces {
    pub stages: Vec<NodeId>,
    pub items: Vec<NodeId>,
    pub paths: Vec<Path>,
}

/// A trace, and its item in each stage.
pub(super) struct Path {
    pub trace: NodeId,
    pub cells: Vec<Option<NodeId>>,
}

impl Traces {
    fn read(diagram: &Diagram, records: &Records) -> Result<Self> {
        records.check_nesting(diagram, "stage", "item")?;
        let stages = records.named("stage");
        if stages.len() < 2 {
            return Err(Diagnostic::new("traceability needs at least two stages").help("give each stage its own block"));
        }
        // The rank of the stage of each item, by name.
        let mut places = BTreeMap::new();
        for (rank, stage) in stages.iter().enumerate() {
            let items = records.children(diagram, stage);
            places.extend(items.map(|item| (diagram.nodes[item.id].name.as_str(), (rank, item.id))));
        }
        let traces = records.named("trace").into_iter();
        let paths = traces.map(|trace| Path::read(trace, &places, stages.len())).collect::<Result<Vec<_>>>()?;
        if paths.is_empty() {
            return Err(Diagnostic::new("there are no traces").help("write `trace sales [items: feed, report]`"));
        }
        let items = records.ids("item");
        let is_used = |item: NodeId| paths.iter().any(|path| path.cells.contains(&Some(item)));
        if let Some(&item) = items.iter().find(|&&item| !is_used(item)) {
            return Err(Diagnostic::at(diagram.nodes[item].span, "unreferenced trace item")
                .help("include the item in a trace or remove it"));
        }
        Ok(Self { stages: records.ids("stage"), items, paths })
    }
}

impl Path {
    fn read(trace: &Record, places: &BTreeMap<&str, (usize, NodeId)>, stages: usize) -> Result<Self> {
        let mut cells = vec![None; stages];
        let mut next = 0;
        for (name, span) in trace.options.names("items", TRACE) {
            let &(stage, item) = places.get(name.as_str()).ok_or_else(|| {
                Diagnostic::at(span, format!("unknown trace item `{name}`")).help("declare an item inside a stage")
            })?;
            if stage < next {
                return Err(Diagnostic::at(span, "expected one item per stage in stage order")
                    .help("omit a missing stage or use a separate trace for an alternative"));
            }
            next = stage + 1;
            cells[stage] = Some(item);
        }
        Ok(Self { trace: trace.id, cells })
    }
}

const TEXT_LIMIT: f64 = 182.0;
const NARROWEST_ITEM: f64 = 134.0;
const NARROWEST_TRACE: f64 = 112.0;
/// Room beside the texts of an item, and between two items.
const ITEM_PADDING: f64 = 42.0;
const ITEM_GAP: f64 = 48.0;
const ITEM_INSET: f64 = 19.0;
const ROW_GAP: f64 = 20.0;

struct Sheet<'a> {
    diagram: &'a Diagram,
    /// The title of each node on its lines.
    labels: Vec<Vec<String>>,
    /// The left side of the first stage, and the distance to the next one.
    left: f64,
    step: f64,
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let traces: &Traces = diagram.content.get();
    let labels: Vec<_> = diagram.nodes.iter().map(|node| fonts.wrap(&node.title, NAME, TEXT_LIMIT)).collect();
    let widest = |nodes: &mut dyn Iterator<Item = NodeId>, least| {
        nodes.map(|node| fonts.widest(&labels[node], NAME)).fold(least, f64::max)
    };
    let names = traces.items.iter().map(|&item| fonts.width(&diagram.nodes[item].name, LABEL));
    let least = names.fold(fonts.width(diagram.language.words().missing, LABEL).max(NARROWEST_ITEM), f64::max);
    let item = widest(&mut traces.stages.iter().chain(&traces.items).copied(), least) + ITEM_PADDING;
    let gutter = widest(&mut traces.paths.iter().map(|path| path.trace), NARROWEST_TRACE) + ITEM_PADDING;

    let count = traces.stages.len() as f64;
    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, gutter + (item + ITEM_GAP) * count - ITEM_GAP);
    let step = (width - 2.0 * MARGIN - gutter + ITEM_GAP) / count;
    let sheet = Sheet { diagram, labels, left: MARGIN + gutter, step };
    let mut y = sheet.draw_stages(&mut canvas, &traces.stages, top);
    for path in &traces.paths {
        y = sheet.draw_path(&mut canvas, path, y) + ROW_GAP;
    }
    Ok(canvas.finish(diagram, Size { width, height: y + MARGIN - ROW_GAP }))
}

impl Sheet<'_> {
    fn stage(&self, rank: usize) -> f64 {
        self.left + rank as f64 * self.step
    }

    /// Draws the title of each stage from `top` down, and returns the top of the first trace.
    fn draw_stages(&self, canvas: &mut Canvas, stages: &[NodeId], top: f64) -> f64 {
        let lines = stages.iter().map(|&stage| self.labels[stage].len()).max().unwrap_or(0);
        let bottom = top + lines as f64 * NAME.line_height + ROW_GAP;
        for (rank, &stage) in stages.iter().enumerate() {
            let title = &self.labels[stage];
            let first = Point::new(self.stage(rank), bottom - ROW_GAP - NAME.rise(title.len()));
            canvas.lines(title, first, NAME, &canvas.theme.secondary, Anchor::Start);
        }
        bottom
    }

    /// Draws a trace and its items from `top` down, and returns its bottom.
    fn draw_path(&self, canvas: &mut Canvas, path: &Path, top: f64) -> f64 {
        let theme = canvas.theme;
        let height = |node: NodeId, around: f64| self.labels[node].len() as f64 * NAME.line_height + around;
        let items = path.cells.iter().flatten().map(|&item| height(item, 68.0));
        let height = items.fold(height(path.trace, 36.0), f64::max);
        let middle = top + height / 2.0;
        let highlighted = self.diagram.nodes[path.trace].highlighted;
        let ink = if highlighted { &theme.accent } else { &theme.ink };
        canvas.centered(&self.labels[path.trace], Point::new(MARGIN, middle), NAME, ink, Anchor::Start);
        for (rank, cell) in path.cells.iter().enumerate() {
            let area = Rect::new(self.stage(rank), top, self.step - ITEM_GAP, height);
            let Some(item) = *cell else {
                let at = Point::new(area.center().x, middle + LABEL.drop());
                let missing = self.diagram.language.words().missing;
                canvas.text(missing, at, LABEL, &theme.secondary, Anchor::Middle);
                continue;
            };
            // A line across a missing stage would claim a link that nothing records.
            if rank > 0 && path.cells[rank - 1].is_some() {
                let link = [Point::new(area.x - ITEM_GAP, middle), Point::new(area.x, middle)];
                canvas.link_in(&Link::angular(&link, 0.0, false, false), ink, 2.0);
            }
            self.draw_item(canvas, item, area, highlighted);
        }
        top + height
    }

    fn draw_item(&self, canvas: &mut Canvas, item: NodeId, area: Rect, highlighted: bool) {
        let theme = canvas.theme;
        let (fill, outline, secondary) = if highlighted {
            (&theme.shape, &theme.accent, &theme.accent)
        } else {
            (&theme.surface, &theme.frame, &theme.secondary)
        };
        canvas.rect(area, 9.0, fill, Some((outline, 1.6)));
        let node = &self.diagram.nodes[item];
        let title = &self.labels[item];
        let left = area.x + ITEM_INSET;
        if has_own_name(node) {
            canvas.text(&node.name, Point::new(left, area.y + 31.0), LABEL, secondary, Anchor::Start);
            canvas.lines(title, Point::new(left, area.y + 64.0), NAME, &theme.ink, Anchor::Start);
        } else {
            canvas.centered(title, Point::new(left, area.center().y), NAME, &theme.ink, Anchor::Start);
        }
    }
}

/// Whether its identifier says more than its title.
fn has_own_name(node: &Node) -> bool {
    let is_title = |name: &str| name.eq_ignore_ascii_case(&node.title);
    !is_title(&node.name) && !is_title(&node.name.replace('-', " "))
}
