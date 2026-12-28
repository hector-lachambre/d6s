//! Critical path method. Both passes use exact millionths of the declared unit.
use super::Kind;
use super::shared::boards::{self, Record, Records};
use super::shared::ranks::Ranks;
use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, Link, MARGIN};
use crate::drawing::text::{Fonts, LABEL, NAME};
use crate::drawing::theme::Theme;
use crate::language::grammar::*;
use crate::language::source::Choice;
use crate::model::{Diagram, NodeId};
use crate::quantity::Quantity;

pub static KIND: Kind = Kind {
    name: "schedule-network",
    help: "Critical paths and total float from task durations and dependencies",
    page: include_str!("../../docs/kinds/schedule-network.md"),
    grammar: Grammar {
        options: &[SUBTITLE, LANGUAGE, THEME, UNIT],
        keywords: &[&[own(
            "task",
            "task print [duration: 1.5]",
            "One activity with a positive duration",
            &[Choice::number("duration", "2", "Duration in the shared unit")],
            |b, s| boards::record(b, s, "task", &["duration"]),
        )]],
        check: |d| boards::resolve(d, Schedule::read),
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

struct Schedule {
    ranks: Ranks,
    timings: Vec<Timing>,
    finish: Quantity,
}

/// When a task starts and ends: as soon as it can, then as late as it can without a delay for the whole.
#[derive(Debug, Clone, Copy, Default)]
struct Timing {
    duration: Quantity,
    early_start: Quantity,
    early_finish: Quantity,
    late_start: Quantity,
    late_finish: Quantity,
}

impl Timing {
    fn float(self) -> Quantity {
        self.late_start.abs_diff(self.early_start)
    }

    fn is_critical(self) -> bool {
        self.early_start == self.late_start
    }

    /// Whether the critical path goes from this task to the next one.
    fn is_tight(self, next: Self) -> bool {
        self.is_critical() && next.is_critical() && self.early_finish == next.early_start
    }
}

impl Schedule {
    fn read(diagram: &Diagram, records: &Records) -> Result<Self> {
        let is_unit = |unit: &String| (1..=8).contains(&unit.len()) && unit.bytes().all(|b| b.is_ascii_lowercase());
        if !diagram.unit.as_ref().is_some_and(is_unit) {
            return Err(
                Diagnostic::new("a schedule needs a lowercase time unit").help("write `unit: \"days\"` in the header")
            );
        }
        if !(2..=8).contains(&diagram.nodes.len()) || diagram.edges().count() > 12 {
            return Err(Diagnostic::new("expected two to eight tasks and at most twelve dependencies")
                .help("split a larger schedule into separate networks"));
        }
        let ranks = Ranks::new(diagram, false)?;
        if ranks.rows.len() > 5 {
            return Err(Diagnostic::new("the schedule exceeds five ranks").help("split the schedule into phases"));
        }
        if let Some(task) = ranks.unreachable() {
            return Err(Diagnostic::at(diagram.nodes[task].span, "the schedule must be connected")
                .help("link this task to the rest of the project"));
        }
        let mut timings = vec![Timing::default(); diagram.nodes.len()];
        for &task in ranks.rows.iter().flatten() {
            let duration = duration(records.get(task))?;
            let before = ranks.incoming[task].iter().map(|&previous| timings[previous].early_finish);
            let early_start = before.max().unwrap_or_default();
            let early_finish = [early_start, duration].into_iter().sum();
            timings[task] = Timing { duration, early_start, early_finish, ..Timing::default() };
        }
        let finish = timings.iter().map(|timing| timing.early_finish).max().unwrap_or_default();
        for &task in ranks.rows.iter().rev().flatten() {
            let after = ranks.outgoing[task].iter().map(|&next| timings[next].late_start);
            let late_finish = after.min().unwrap_or(finish);
            let timing = &mut timings[task];
            timing.late_finish = late_finish;
            timing.late_start = late_finish.abs_diff(timing.duration);
        }
        Ok(Self { ranks, timings, finish })
    }
}

fn duration(task: &Record) -> Result<Quantity> {
    let (word, span) = task.options.value("duration").expect("a task has a duration");
    let duration = Quantity::parse(&word, span)?;
    if duration.is_zero() || word.split('.').next().is_some_and(|integer| integer.len() > 9) {
        return Err(Diagnostic::at(span, "expected a positive duration with at most nine integer digits")
            .help("change the unit if necessary"));
    }
    Ok(duration)
}

const NARROWEST_BOX: f64 = 226.0;
const BOX_HEIGHT: f64 = 208.0;
const PADDING: f64 = 19.0;
/// The part of a box that holds the four dates, from its top.
const DATES: [f64; 2] = [84.0, 158.0];
/// Between two boxes of a rank. A multiple of the space between ports, so that links to neighbours stay straight.
const PITCH: f64 = 252.0;
/// Room between two ranks without a link, and what each link adds.
const RANK_GAP: f64 = 78.0;
const LANE: f64 = 18.0;
/// Between the links that go over a rank.
const TRACK: f64 = 24.0;
/// Links leave a little higher and arrive a little lower than their ports, so that two of them never share a line.
const STAGGER: f64 = 3.5;
/// Between a box and the first link after it.
const BOX_MARGIN: f64 = 38.0;

/// The texts of a box.
struct Card {
    duration: String,
    dates: [String; 4],
    float: String,
}

impl Card {
    fn new(timing: &Timing, diagram: &Diagram) -> Self {
        let words = diagram.language.words();
        let date = |sign: &str, date: Quantity| format!("{sign} {}", date.write(words));
        Self {
            duration: format!("DUR {}", diagram.written(timing.duration)),
            dates: [
                date("ES", timing.early_start),
                date("EF", timing.early_finish),
                date("LS", timing.late_start),
                date("LF", timing.late_finish),
            ],
            float: date("TF", timing.float()),
        }
    }

    fn width(&self, title: &str, slack: &str, fonts: &Fonts) -> f64 {
        (fonts.width(title, NAME) + 44.0)
            .max(fonts.width(&self.duration, LABEL) + 44.0)
            .max(2.0 * (fonts.widest(&self.dates, LABEL) + 36.0))
            .max(fonts.width(&self.float, LABEL) + fonts.width(slack, LABEL) + 64.0)
    }

    fn draw(&self, canvas: &mut Canvas, title: &str, area: Rect, (state, is_critical): (&str, bool)) {
        let theme = canvas.theme;
        let outline = if is_critical { (theme.accent.as_str(), 2.6) } else { (theme.outline.as_str(), 1.5) };
        canvas.rect(area, 8.0, &theme.surface, Some(outline));
        let left = area.x + PADDING;
        canvas.text(title, Point::new(left, area.y + 34.0), NAME, &theme.ink, Anchor::Start);
        canvas.text(&self.duration, Point::new(left, area.y + 65.0), LABEL, &theme.secondary, Anchor::Start);
        let [top, bottom] = DATES.map(|y| area.y + y);
        for y in [top, bottom] {
            canvas.gap(Point::new(area.x, y), Point::new(area.right(), y), &theme.frame, 1.5);
        }
        let middle = area.center().x;
        canvas.gap(Point::new(middle, top), Point::new(middle, bottom), &theme.frame, 1.5);
        for (rank, date) in self.dates.iter().enumerate() {
            let (column, line) = ((rank % 2) as f64, (rank / 2) as f64);
            let at = Point::new(left + column * area.width / 2.0, top + 27.0 + line * 31.0);
            canvas.text(date, at, LABEL, &theme.ink, Anchor::Start);
        }
        let last = area.y + 190.0;
        canvas.text(&self.float, Point::new(left, last), LABEL, &theme.ink, Anchor::Start);
        let ink = if is_critical { &theme.accent } else { &theme.secondary };
        canvas.text(state, Point::new(area.right() - PADDING, last), LABEL, ink, Anchor::End);
    }
}

/// The boxes on the page, from left to right.
struct Network {
    ranks: Ranks,
    boxes: Vec<Rect>,
    /// The first line for a link after each rank.
    channels: Vec<f64>,
    /// The first line over every box.
    top: f64,
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let Schedule { ranks, timings, finish } = diagram.content.get();
    let [end, critical, slack] = diagram.language.words().schedule;
    let cards: Vec<_> = timings.iter().map(|timing| Card::new(timing, diagram)).collect();
    let widths = cards.iter().zip(&diagram.nodes).map(|(card, node)| card.width(&node.title, slack, fonts));
    let card = widths.fold(NARROWEST_BOX, f64::max);
    let gaps = gaps(ranks);
    let body = ranks.rows.len() as f64 * card + gaps[..gaps.len() - 1].iter().sum::<f64>();
    let caption = format!("{end} · {}", diagram.written(*finish));

    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, body.max(fonts.width(&caption, NAME)));
    let network = Network::new(ranks.clone(), Point::new((width - body) / 2.0, top), card, &gaps);
    for ((from, to), points) in network.routes() {
        let is_tight = timings[from].is_tight(timings[to]);
        let (ink, weight) = if is_tight { (&theme.accent, 3.8) } else { (&theme.link, 1.8) };
        canvas.link_in(&Link::angular(&points, 10.0, false, false), ink, weight);
    }
    for (task, card) in cards.iter().enumerate() {
        let is_critical = timings[task].is_critical();
        let state = (if is_critical { critical } else { slack }, is_critical);
        card.draw(&mut canvas, &diagram.nodes[task].title, network.boxes[task], state);
    }
    let bottom = network.bottom();
    canvas.text(&caption, Point::new(width - MARGIN, bottom + 56.0), NAME, &theme.accent, Anchor::End);
    Ok(canvas.finish(diagram, Size { width, height: bottom + MARGIN + 62.0 }))
}

/// Room after each rank, for the links that leave it and the long ones that arrive after it.
fn gaps(ranks: &Ranks) -> Vec<f64> {
    let mut gaps = vec![RANK_GAP; ranks.rows.len()];
    for link in ranks.links() {
        gaps[ranks.depth[link.0]] += LANE;
        if ranks.is_long(link) {
            gaps[ranks.depth[link.1] - 1] += LANE;
        }
    }
    gaps
}

impl Network {
    fn new(mut ranks: Ranks, origin: Point, card: f64, gaps: &[f64]) -> Self {
        let long = ranks.links().filter(|&link| ranks.is_long(link)).count();
        let first = origin.y + long as f64 * TRACK;
        let highest = ranks.rows.iter().map(Vec::len).max().unwrap_or(1);
        let mut boxes = vec![Rect::default(); ranks.depth.len()];
        let mut channels = Vec::new();
        let mut left = origin.x;
        for (row, gap) in ranks.rows.iter().zip(gaps) {
            let top = first + (highest - row.len()) as f64 * PITCH / 2.0;
            for (rank, &task) in row.iter().enumerate() {
                boxes[task] = Rect::new(left, top + rank as f64 * PITCH, card, BOX_HEIGHT);
            }
            channels.push(left + card + BOX_MARGIN);
            left += card + gap;
        }
        ranks.sort_links(|task| boxes[task].y);
        Self { ranks, boxes, channels, top: origin.y }
    }

    fn routes(&self) -> Vec<((NodeId, NodeId), Vec<Point>)> {
        let Self { ranks, boxes, .. } = self;
        let mut channels = self.channels.clone();
        let mut lane = |rank: usize| {
            channels[rank] += LANE;
            channels[rank] - LANE
        };
        let mut track = self.top;
        let mut routes = Vec::new();
        for link in ranks.links() {
            let (from, to) = (boxes[link.0], boxes[link.1]);
            let start = Point::new(from.right(), from.center().y + ranks.exit(link) - STAGGER);
            let end = Point::new(to.x, to.center().y + ranks.entry(link) + STAGGER);
            let first = lane(ranks.depth[link.0]);
            let points = if ranks.is_long(link) {
                let last = lane(ranks.depth[link.1] - 1);
                let y = track;
                track += TRACK;
                let turns = [(first, start.y), (first, y), (last, y), (last, end.y)].map(|(x, y)| Point::new(x, y));
                [&[start][..], &turns, &[end]].concat()
            } else if (start.y - end.y).abs() <= 2.0 * STAGGER {
                vec![start, Point::new(end.x, start.y)]
            } else {
                vec![start, Point::new(first, start.y), Point::new(first, end.y), end]
            };
            routes.push((link, points));
        }
        routes
    }

    fn bottom(&self) -> f64 {
        self.boxes.iter().map(|area| area.bottom()).fold(self.top, f64::max)
    }
}
