//! Group boundary connections by service, store or queue.
use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, Link, MARGIN};
use crate::drawing::text::{Fonts, LABEL, NAME};
use crate::drawing::theme::Theme;
use crate::kinds::View;
use crate::kinds::shared::caption::Caption;
use crate::model::{Diagram, Edge, Endpoint, NodeId, Role};

pub static VIEW: View = View {
    aliases: &["dp-integration"],
    check: |d| rows(d).map(|_| ()),
    ..View::new("integration", include_str!("../../../docs/views/integration.md"), render)
};

/// An element of the system, with the outside ones that send to it and those it sends to.
struct Row<'a> {
    center: NodeId,
    sides: [Vec<(NodeId, &'a Edge)>; 2],
}

fn rows(diagram: &Diagram) -> Result<Vec<Row<'_>>> {
    if let Some(group) = diagram.groups.first() {
        return Err(Diagnostic::at(group.span, "the integration view groups endpoints by interface")
            .help("omit the view to keep explicit groups"));
    }
    let is_inside = |id: NodeId| !matches!(diagram.nodes[id].role, Role::External | Role::Person);
    let mut rows: Vec<_> = (0..diagram.nodes.len())
        .filter(|&id| is_inside(id))
        .map(|center| Row { center, sides: Default::default() })
        .collect();
    let mut is_linked = vec![false; diagram.nodes.len()];
    for edge in diagram.edges() {
        let (Endpoint::Node(from), Endpoint::Node(to)) = (edge.from, edge.to) else { unreachable!("no groups") };
        let (center, outside, side) = match (is_inside(from), is_inside(to)) {
            (false, true) => (to, from, 0),
            (true, false) => (from, to, 1),
            _ => {
                return Err(Diagnostic::at(edge.span, "this link does not cross the system boundary")
                    .help("connect a person or external system to a service, store or queue, or omit the view"));
            }
        };
        is_linked[from] = true;
        is_linked[to] = true;
        let row = rows.iter_mut().find(|row| row.center == center).expect("each inside element has a row");
        row.sides[side].push((outside, edge));
    }
    if let Some(id) = is_linked.iter().position(|&is_linked| !is_linked) {
        return Err(Diagnostic::at(diagram.nodes[id].span, "missing interface connection")
            .help("connect this endpoint or omit the view"));
    }
    Ok(rows)
}

const TEXT_LIMIT: f64 = 194.0;
const NARROWEST_SIDE: f64 = 150.0;
const SIDE_PADDING: f64 = 44.0;
const CORE_PADDING: f64 = 56.0;
const SHORTEST_LINK: f64 = 74.0;
const ROW_GAP: f64 = 18.0;
/// Between the frame of the system and its elements.
const INSET: f64 = 14.0;
/// From the top of the content to the first element, for the headings.
const HEADINGS: f64 = 54.0;

/// The system in the middle, and what is outside on one side or on both.
struct Sheet<'a> {
    diagram: &'a Diagram,
    captions: Vec<Caption<'a>>,
    /// The left of the system, and its width.
    left: f64,
    core: f64,
    /// Width of the elements outside, and of the links to them.
    side: f64,
    link: f64,
    /// Height for an element outside.
    step: f64,
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let rows = rows(diagram)?;
    let headings = diagram.language.words().integration;
    let captions = Caption::all(diagram, fonts, TEXT_LIMIT);
    let [before, inside, after] = headings.map(|heading| fonts.width(heading, NAME));
    let centers = rows.iter().map(|row| captions[row.center].width);
    let core = centers.fold(inside, f64::max) + CORE_PADDING;
    let outside = rows.iter().flat_map(|row| row.sides.iter().flatten()).map(|&(id, _)| captions[id].width);
    let side = outside.fold(before.max(after).max(NARROWEST_SIDE), f64::max) + SIDE_PADDING;
    let link = diagram.edges().map(|edge| fonts.width(&protocol(edge), LABEL)).fold(SHORTEST_LINK, f64::max) + 50.0;
    let step = captions.iter().map(|caption| caption.height).fold(42.0, f64::max) + 60.0;
    let [has_before, has_after] = [0, 1].map(|side| rows.iter().any(|row| !row.sides[side].is_empty()));
    let content = core + (side + link) * f64::from(u8::from(has_before) + u8::from(has_after));

    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, content);
    let left = (width - content) / 2.0 + if has_before { side + link } else { 0.0 };
    let middles = [
        has_before.then_some(left - link - side / 2.0),
        Some(left + core / 2.0),
        has_after.then_some(left + core + link + side / 2.0),
    ];
    for (heading, x) in headings.iter().zip(middles) {
        if let Some(x) = x {
            canvas.text(heading, Point::new(x, top + 22.0), NAME, &theme.ink, Anchor::Middle);
        }
    }
    let sheet = Sheet { diagram, captions, left, core, side, link, step };
    let height = rows.iter().map(|row| sheet.height(row) + ROW_GAP).sum::<f64>() - ROW_GAP;
    let system = Rect::new(left, top + HEADINGS, core, height).inflate(INSET);
    canvas.rect(system, 15.0, theme.group(0), Some((&theme.frame, 1.5)));
    let mut y = top + HEADINGS;
    for row in &rows {
        sheet.draw_row(&mut canvas, row, y);
        y += sheet.height(row) + ROW_GAP;
    }
    Ok(canvas.finish(diagram, Size { width, height: system.bottom() + MARGIN }))
}

/// The number and the label of a link.
fn protocol(edge: &Edge) -> String {
    let label = edge.label.as_deref().unwrap_or("");
    edge.number.map_or_else(|| label.to_owned(), |number| format!("{number} {label}"))
}

impl Sheet<'_> {
    fn height(&self, row: &Row) -> f64 {
        row.sides[0].len().max(row.sides[1].len()) as f64 * self.step
    }

    fn draw_row(&self, canvas: &mut Canvas, row: &Row, top: f64) {
        let theme = canvas.theme;
        let highlighted = self.diagram.nodes[row.center].highlighted;
        let area = Rect::new(self.left, top, self.core, self.height(row));
        canvas.rect(area, 10.0, if highlighted { &theme.accent } else { &theme.shape }, None);
        self.captions[row.center].draw(canvas, area.center(), highlighted);
        // The middle of the elements outside, and the start of their links.
        let columns = [
            (area.x - self.link - self.side / 2.0, area.x - self.link),
            (area.right() + self.link + self.side / 2.0, area.right()),
        ];
        for (outside, (x, start)) in row.sides.iter().zip(columns) {
            for (i, &(id, edge)) in outside.iter().enumerate() {
                let y = area.center().y + (i as f64 + 0.5 - outside.len() as f64 / 2.0) * self.step;
                self.draw_outside(canvas, id, Point::new(x, y));
                self.draw_link(canvas, edge, Point::new(start, y));
            }
        }
    }

    fn draw_outside(&self, canvas: &mut Canvas, id: NodeId, center: Point) {
        let theme = canvas.theme;
        let highlighted = self.diagram.nodes[id].highlighted;
        let area = Rect::centered(center, self.side, self.step - 22.0);
        let fill = if highlighted { &theme.accent } else { &theme.surface };
        canvas.rect(area, 9.0, fill, Some((&theme.outline, 1.8)));
        self.captions[id].draw(canvas, center, highlighted);
    }

    fn draw_link(&self, canvas: &mut Canvas, edge: &Edge, start: Point) {
        let label = protocol(edge);
        if !label.is_empty() {
            let at = Point::new(start.x + self.link / 2.0, start.y - 8.0);
            canvas.text(&label, at, LABEL, &canvas.theme.secondary, Anchor::Middle);
        }
        let ends = [start.x, start.x + self.link].map(|x| Point::new(x, start.y + 8.0));
        canvas.link(&Link::angular(&ends, 0.0, edge.dashed, edge.both_ways));
    }
}
