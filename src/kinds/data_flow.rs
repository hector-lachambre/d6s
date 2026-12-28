//! Each task occupies one cell of a stage-by-owner grid. Links carry a declared format.
use std::collections::BTreeMap;

use super::Kind;
use super::shared::boards::{self, Record, Records};
use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, Link, MARGIN};
use crate::drawing::text::{Fonts, LABEL, NAME};
use crate::drawing::theme::Theme;
use crate::language::grammar::*;
use crate::language::source::Choice;
use crate::model::{Diagram, Edge, Endpoint, Node, NodeId};

pub static KIND: Kind = Kind {
    name: "data-flow",
    help: "Data transformations by owner and stage, with named input and output formats",
    page: include_str!("../../docs/kinds/data-flow.md"),
    grammar: Grammar {
        options: &[SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[
            own("lane", "lane analyst", "Owner of a row", &[], |b, s| boards::record(b, s, "lane", &[])),
            own("stage", "stage ingest { ... }", "One column of work", &[], |b, s| {
                boards::column(b, s, "stage", &["task"], &[])
            }),
            own(
                "task",
                "task clean [lane: analyst, tool: \"SQL\", output: \"Table\"]",
                "A transformation in a stage",
                &[
                    Choice::name("lane", "analyst", "Lane containing this task"),
                    Choice::text("tool", "Tool or service"),
                    Choice::text("input", "Input format"),
                    Choice::text("output", "Output format"),
                    HIGHLIGHT,
                ],
                |b, s| boards::record(b, s, "task", &["lane", "tool"]),
            ),
        ]],
        finish: |b| {
            let diagram = &mut b.diagram;
            let records = std::mem::take(diagram.content.get_mut::<Records>());
            records.check_nesting(diagram, "stage", "task")?;
            diagram.content.set(records);
            Ok(())
        },
        check: |d| boards::resolve(d, DataFlow::read),
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

struct DataFlow {
    lanes: Vec<NodeId>,
    stages: Vec<NodeId>,
    tasks: BTreeMap<NodeId, Task>,
    transfers: Vec<(NodeId, NodeId)>,
}

struct Task {
    stage: usize,
    lane: usize,
    tool: String,
    input: String,
    output: String,
}

impl DataFlow {
    fn read(diagram: &Diagram, records: &Records) -> Result<Self> {
        let (lanes, stages) = (records.ids("lane"), records.ids("stage"));
        let mut tasks = BTreeMap::new();
        for (rank, &stage) in stages.iter().enumerate() {
            let mut is_taken = vec![false; lanes.len()];
            for record in records.children(diagram, records.get(stage)) {
                let task = Task::read(diagram, records, record, rank, &lanes)?;
                let span = diagram.nodes[record.id].span;
                if std::mem::replace(&mut is_taken[task.lane], true) {
                    return Err(
                        Diagnostic::at(span, "two tasks occupy the same cell").help("choose another lane or stage")
                    );
                }
                if task.input.is_empty() && task.output.is_empty() {
                    return Err(Diagnostic::at(span, "a task needs an input or output").help("declare the data format"));
                }
                tasks.insert(record.id, task);
            }
            if !is_taken.contains(&true) {
                return Err(Diagnostic::at(diagram.nodes[stage].span, "a stage needs a task")
                    .help("add a task in a named lane"));
            }
        }
        let mut transfers = Vec::new();
        for edge in diagram.edges() {
            let transfer = transfer(edge, &tasks)?;
            if transfers.iter().any(|&(from, to)| transfer == (from, to) || transfer == (to, from)) {
                return Err(not_a_transfer(edge));
            }
            check_formats(edge, &tasks[&transfer.0], &tasks[&transfer.1])?;
            transfers.push(transfer);
        }
        Ok(Self { lanes, stages, tasks, transfers })
    }
}

impl Task {
    fn read(diagram: &Diagram, records: &Records, record: &Record, stage: usize, lanes: &[NodeId]) -> Result<Self> {
        let owner = records.reference(diagram, record, "lane", "lane")?.expect("a task has a lane");
        let lane = lanes.iter().position(|&lane| lane == owner.id).expect("its lane is one of them");
        let format = |key| record.text(key).trim().to_owned();
        Ok(Self { stage, lane, tool: record.text("tool"), input: format("input"), output: format("output") })
    }

    /// What it reads and what it writes.
    fn formats(&self) -> String {
        match (self.input.as_str(), self.output.as_str()) {
            ("", output) => format!("→ {output}"),
            (input, "") => format!("{input} →"),
            (input, output) => format!("{input} → {output}"),
        }
    }
}

/// The two tasks of a link, in neighbouring cells.
fn transfer(edge: &Edge, tasks: &BTreeMap<NodeId, Task>) -> Result<(NodeId, NodeId)> {
    let (Endpoint::Node(from), Endpoint::Node(to)) = (edge.from, edge.to) else { unreachable!("no groups") };
    let Some((source, target)) = tasks.get(&from).zip(tasks.get(&to)) else {
        return Err(Diagnostic::at(edge.span, "link tasks directly").help("replace each endpoint with a task"));
    };
    let distance = source.stage.abs_diff(target.stage) + source.lane.abs_diff(target.lane);
    let is_plain = !edge.both_ways && !edge.dashed && edge.label.is_none();
    if !is_plain || target.stage < source.stage || distance != 1 {
        return Err(not_a_transfer(edge));
    }
    Ok((from, to))
}

fn not_a_transfer(edge: &Edge) -> Diagnostic {
    Diagnostic::at(edge.span, "use one forward or vertical transfer between neighbouring cells")
        .help("link adjacent tasks with `a -> b`")
}

fn check_formats(edge: &Edge, source: &Task, target: &Task) -> Result<()> {
    if source.output.is_empty() || source.output != target.input {
        return Err(Diagnostic::at(edge.span, "the output and input formats must match")
            .help("use the same label for the two ends of the transfer"));
    }
    Ok(())
}

const NARROWEST_CARD: f64 = 190.0;
const CARD_HEIGHT: f64 = 128.0;
const CARD_PADDING: f64 = 38.0;
const FORMATS_PADDING: f64 = 46.0;
const CARD_GAP: f64 = 62.0;
const NARROWEST_LANE_TITLE: f64 = 94.0;
const LANE_HEIGHT: f64 = 174.0;
const LANE_STEP: f64 = 184.0;
/// From the top of the content to the middle of the first lane.
const FIRST_LANE: f64 = 154.0;

struct Sheet<'a> {
    diagram: &'a Diagram,
    flow: &'a DataFlow,
    width: f64,
    top: f64,
    left: f64,
    pitch: f64,
    card: f64,
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let flow: &DataFlow = diagram.content.get();
    let title = |node: NodeId| fonts.width(&diagram.nodes[node].title, NAME);
    let card = card_width(diagram, flow, fonts);
    let gutter = flow.lanes.iter().map(|&lane| title(lane)).fold(NARROWEST_LANE_TITLE, f64::max) + 40.0;
    let count = flow.stages.len() as f64;
    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, gutter + (card + CARD_GAP) * count);
    let pitch = (width - 2.0 * MARGIN - gutter) / count;
    let sheet = Sheet { diagram, flow, width, top, left: MARGIN + gutter, pitch, card };
    sheet.draw_grid(&mut canvas);
    for (&node, task) in &flow.tasks {
        sheet.draw_task(&mut canvas, &diagram.nodes[node], task);
    }
    for (from, to) in &flow.transfers {
        sheet.draw_transfer(&mut canvas, &flow.tasks[from], &flow.tasks[to]);
    }
    let height = sheet.lane(flow.lanes.len() - 1) + LANE_HEIGHT / 2.0 + MARGIN;
    Ok(canvas.finish(diagram, Size { width, height }))
}

fn card_width(diagram: &Diagram, flow: &DataFlow, fonts: &Fonts) -> f64 {
    let title = |node: NodeId| fonts.width(&diagram.nodes[node].title, NAME) + CARD_PADDING;
    let tasks = flow.tasks.iter().map(|(&node, task)| {
        let tool = fonts.width(&task.tool, LABEL) + CARD_PADDING;
        title(node).max(tool).max(fonts.width(&task.formats(), LABEL) + FORMATS_PADDING)
    });
    tasks.chain(flow.stages.iter().map(|&stage| title(stage))).fold(NARROWEST_CARD, f64::max)
}

impl Sheet<'_> {
    /// The middle of a stage, across the page.
    fn stage(&self, rank: usize) -> f64 {
        self.left + self.pitch * (rank as f64 + 0.5)
    }

    /// The middle of a lane, down the page.
    fn lane(&self, rank: usize) -> f64 {
        self.top + FIRST_LANE + rank as f64 * LANE_STEP
    }

    fn center(&self, task: &Task) -> Point {
        Point::new(self.stage(task.stage), self.lane(task.lane))
    }

    fn draw_grid(&self, canvas: &mut Canvas) {
        let theme = canvas.theme;
        for (rank, &stage) in self.flow.stages.iter().enumerate() {
            let at = Point::new(self.stage(rank), self.top + 38.0);
            canvas.text(&self.diagram.nodes[stage].title, at, NAME, &theme.ink, Anchor::Middle);
        }
        for (rank, &lane) in self.flow.lanes.iter().enumerate() {
            let middle = self.lane(rank);
            let area = Rect::new(MARGIN, middle - LANE_HEIGHT / 2.0, self.width - 2.0 * MARGIN, LANE_HEIGHT);
            canvas.rect(area, 9.0, theme.group(rank % 2), None);
            let at = Point::new(MARGIN + 20.0, middle + NAME.drop());
            canvas.text(&self.diagram.nodes[lane].title, at, NAME, &theme.ink, Anchor::Start);
        }
    }

    fn draw_task(&self, canvas: &mut Canvas, node: &Node, task: &Task) {
        let theme = canvas.theme;
        let Point { x, y } = self.center(task);
        let (fill, ink, secondary, tag, tag_ink) = if node.highlighted {
            let on = &theme.on_accent;
            (&theme.accent, on, &theme.on_accent_secondary, on, &theme.accent)
        } else {
            (&theme.surface, &theme.ink, &theme.secondary, &theme.shape, &theme.ink)
        };
        let card = Rect::centered(Point::new(x, y), self.card, CARD_HEIGHT);
        canvas.rect(card, 10.0, fill, Some((&theme.outline, 1.5)));
        canvas.text(&node.title, Point::new(x, y - 27.0), NAME, ink, Anchor::Middle);
        canvas.text(&task.tool, Point::new(x, y + 2.0), LABEL, secondary, Anchor::Middle);
        let formats = task.formats();
        let middle = Point::new(x, y + 36.0);
        let width = canvas.fonts.width(&formats, LABEL) + 28.0;
        canvas.rect(Rect::centered(middle, width, 34.0), 6.0, tag, None);
        canvas.text(&formats, Point::new(x, middle.y + LABEL.drop()), LABEL, tag_ink, Anchor::Middle);
    }

    /// Links the facing sides of two neighbours.
    fn draw_transfer(&self, canvas: &mut Canvas, source: &Task, target: &Task) {
        let (from, to) = (self.center(source), self.center(target));
        let (x, y) = if source.lane == target.lane {
            (self.card / 2.0, 0.0)
        } else {
            (0.0, (to.y - from.y).signum() * CARD_HEIGHT / 2.0)
        };
        let ends = [Point::new(from.x + x, from.y + y), Point::new(to.x - x, to.y - y)];
        canvas.link(&Link::angular(&ends, 0.0, false, false));
    }
}
