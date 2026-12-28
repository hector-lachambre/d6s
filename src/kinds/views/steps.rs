//! A linear workflow in link order, independent of declaration order.
use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, Link, MARGIN};
use crate::drawing::text::{Fonts, LABEL, NAME};
use crate::drawing::theme::Theme;
use crate::kinds::View;
use crate::model::{Diagram, Edge, Endpoint, Node, Role};

pub static VIEW: View = View {
    check: |d| {
        if let Some(g) = d.groups.first() {
            return Err(Diagnostic::at(g.span, "the steps view has no groups").help("omit the view to keep the groups"));
        }
        sequence(d).map(|_| ())
    },
    ..View::new("steps", include_str!("../../../docs/views/steps.md"), render)
};

pub(in crate::kinds) struct Step<'a> {
    pub node: &'a Node,
    pub next: Option<&'a Edge>,
}

/// The elements in the order of their links.
pub(in crate::kinds) fn sequence(diagram: &Diagram) -> Result<Vec<Step<'_>>> {
    let broken = || {
        Diagnostic::new("this view needs one continuous sequence")
            .help("connect the steps with one-way arrows or omit the view to keep branches and cycles")
    };
    if let Some(node) = diagram.nodes.iter().find(|node| !matches!(node.role, Role::Step | Role::Event)) {
        return Err(
            Diagnostic::at(node.span, "this view follows steps and events").help("omit the view to keep other shapes")
        );
    }
    let mut next = vec![None; diagram.nodes.len()];
    let mut has_previous = vec![false; diagram.nodes.len()];
    for edge in diagram.edges() {
        let (Endpoint::Node(from), Endpoint::Node(to)) = (edge.from, edge.to) else { return Err(broken()) };
        if edge.both_ways || has_previous[to] || next[from].is_some() {
            return Err(Diagnostic { span: Some(edge.span), ..broken() });
        }
        has_previous[to] = true;
        next[from] = Some((to, edge));
    }
    let first = has_previous.iter().position(|&has_previous| !has_previous).ok_or_else(broken)?;
    // Each element has at most one link in, so the way from the first one never comes back.
    let path = std::iter::successors(Some(first), |&id| next[id].map(|(id, _)| id));
    let steps: Vec<_> =
        path.map(|id| Step { node: &diagram.nodes[id], next: next[id].map(|(_, edge)| edge) }).collect();
    if steps.len() < diagram.nodes.len() {
        return Err(broken());
    }
    Ok(steps)
}

/// The number of a step, from 01.
pub(in crate::kinds) fn numeral(step: usize) -> String {
    format!("{:02}", step + 1)
}

const NARROWEST_COLUMN: f64 = 164.0;
const COLUMN_GAP: f64 = 42.0;
/// Room for the icons over the line, when a step has one.
const ICONS: f64 = 78.0;
const ICON_SIZE: f64 = 52.0;
const DISC: f64 = 58.0;
const HIGHLIGHTED_DISC: f64 = 68.0;

/// A step in its column, under its number.
struct Column<'a> {
    step: &'a Step<'a>,
    number: String,
    title: Vec<String>,
    details: Vec<String>,
    diameter: f64,
}

impl<'a> Column<'a> {
    fn new(rank: usize, step: &'a Step, fonts: &Fonts) -> Self {
        let node = step.node;
        let number = numeral(rank);
        let smallest = if node.highlighted { HIGHLIGHTED_DISC } else { DISC };
        Self {
            step,
            title: fonts.wrap(&node.title, NAME, 208.0),
            details: fonts.wrap(node.description.as_deref().unwrap_or(""), LABEL, 188.0),
            diameter: smallest.max(fonts.width(&number, NAME) + 22.0),
            number,
        }
    }

    /// Width of its texts, and of the label of the link that leaves it.
    fn width(&self, fonts: &Fonts) -> f64 {
        let label = self.step.next.and_then(|edge| edge.label.as_deref());
        let label = label.map_or(0.0, |label| fonts.width(label, LABEL) + 64.0);
        fonts.widest(&self.title, NAME).max(fonts.widest(&self.details, LABEL)).max(label)
    }

    /// Draws the step around the middle of its number, and returns the bottom of its texts.
    fn draw(&self, canvas: &mut Canvas, Point { x, y }: Point) -> f64 {
        let theme = canvas.theme;
        let (fill, ink) =
            if self.step.node.highlighted { (&theme.accent, &theme.on_accent) } else { (&theme.shape, &theme.ink) };
        canvas.ellipse(Rect::centered(Point::new(x, y), self.diameter, self.diameter), fill);
        canvas.text(&self.number, Point::new(x, y + NAME.drop()), NAME, ink, Anchor::Middle);
        let next = canvas.lines(&self.title, Point::new(x, y + 79.0), NAME, &theme.ink, Anchor::Middle);
        canvas.lines(&self.details, Point::new(x, next + 7.0), LABEL, &theme.secondary, Anchor::Middle)
    }

    fn draw_icon(&self, canvas: &mut Canvas, center: Point) {
        let theme = canvas.theme;
        let node = self.step.node;
        if let Some(icon) = &node.icon {
            let ink = if node.highlighted { &theme.accent } else { &theme.symbol };
            canvas.icon(icon, center, ICON_SIZE, ink);
        }
    }
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let steps = sequence(diagram)?;
    let columns: Vec<_> = steps.iter().enumerate().map(|(rank, step)| Column::new(rank, step, fonts)).collect();
    let widest = columns.iter().map(|column| column.width(fonts)).fold(NARROWEST_COLUMN, f64::max);
    // Balance the rows so a final step never sits alone when there is room to pair it.
    let pitch = widest + COLUMN_GAP;
    let capacity = (1360.0 / pitch).floor().max(1.0) as usize;
    let count = columns.len().div_ceil(columns.len().div_ceil(capacity));
    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, pitch * count as f64);
    let spacing = (width - 2.0 * MARGIN) / count as f64;
    let mut previous_y = top;
    let mut bottom = top;
    for (row, group) in columns.chunks(count).enumerate() {
        let icons = group.iter().any(|column| column.step.node.icon.is_some());
        let y = bottom + 38.0 + if icons { ICONS } else { 0.0 };
        let center = |i: usize| Point::new(MARGIN + (i as f64 + 0.5) * spacing, y);
        let first = row * count;
        if first > 0 {
            let previous = &columns[first - 1];
            let edge = previous.step.next.expect("consecutive rows are linked");
            let from = Point::new(center(count - 1).x + previous.diameter / 2.0, previous_y);
            let to = Point::new(center(0).x - group[0].diameter / 2.0, y);
            let turn = bottom - 42.0;
            let (left, right) = (MARGIN / 2.0, width - MARGIN / 2.0);
            let route = [
                from,
                Point::new(right, from.y),
                Point::new(right, turn),
                Point::new(left, turn),
                Point::new(left, y),
                to,
            ];
            canvas.link_in(&Link::angular(&route, 16.0, edge.dashed, false), &theme.link, 1.8);
            if let Some(label) = &edge.label {
                canvas.text(label, Point::new(width / 2.0, turn - 12.0), LABEL, &theme.secondary, Anchor::Middle);
            }
        }
        let icon_y = bottom + 30.0;
        for (i, column) in group.iter().enumerate() {
            let at = center(i);
            column.draw_icon(&mut canvas, Point::new(at.x, icon_y));
            if let (Some(next), Some(edge)) = (group.get(i + 1), column.step.next) {
                let start = Point::new(at.x + column.diameter / 2.0, y);
                let end = Point::new(center(i + 1).x - next.diameter / 2.0, y);
                canvas.link(&Link::angular(&[start, end], 0.0, edge.dashed, false));
                if let Some(label) = &edge.label {
                    let middle = Point::new((at.x + center(i + 1).x) / 2.0, y - 12.0);
                    canvas.text(label, middle, LABEL, &theme.secondary, Anchor::Middle);
                }
            }
            bottom = bottom.max(column.draw(&mut canvas, at));
        }
        previous_y = y;
        if first + group.len() < columns.len() {
            bottom += 82.0;
        }
    }
    Ok(canvas.finish(diagram, Size { width, height: bottom + MARGIN - 14.0 }))
}
