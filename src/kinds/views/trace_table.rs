//! A table with a column per stage, retaining the identifiers and gaps of each trace.
use crate::diagnostic::Result;
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, MARGIN};
use crate::drawing::text::{Fonts, LABEL, NAME};
use crate::drawing::theme::Theme;
use crate::kinds::View;
use crate::kinds::traceability::{Path, Traces};
use crate::model::{Diagram, NodeId};

pub static VIEW: View = View {
    aliases: &["requirement-traceability", "requirements"],
    ..View::new("table", include_str!("../../../docs/views/table.md"), render)
};

const DESCRIPTION_LIMIT: f64 = 212.0;
const NARROWEST_COLUMN: f64 = 130.0;
const COLUMN_GAP: f64 = 44.0;
const HEADER: f64 = 66.0;
/// The box around the word that stands for a missing item.
const BADGE_PADDING: f64 = 10.0;

impl Path {
    /// The trace itself, then its item in each stage.
    fn row(&self) -> impl Iterator<Item = Option<NodeId>> + '_ {
        std::iter::once(Some(self.trace)).chain(self.cells.iter().copied())
    }
}

struct Table<'a> {
    diagram: &'a Diagram,
    /// The title of each node on its lines, under its identifier.
    titles: Vec<Vec<String>>,
    /// The left side of each column.
    columns: Vec<f64>,
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let traces: &Traces = diagram.content.get();
    let stages = traces.stages.iter().map(|&stage| diagram.nodes[stage].title.as_str());
    let heads: Vec<_> = std::iter::once(diagram.language.words().trace_label).chain(stages).collect();
    let titles: Vec<_> = diagram.nodes.iter().map(|node| fonts.wrap(&node.title, LABEL, DESCRIPTION_LIMIT)).collect();
    let widths = widths(diagram, traces, &heads, &titles, fonts);
    let content: f64 = widths.iter().sum();

    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, content + COLUMN_GAP * heads.len() as f64);
    let gap = (width - 2.0 * MARGIN - content) / heads.len() as f64;
    let columns = widths.iter().scan(MARGIN + gap / 2.0, |next, width| {
        let left = *next;
        *next += width + gap;
        Some(left)
    });
    let table = Table { diagram, titles, columns: columns.collect() };
    canvas.rect(Rect::new(MARGIN, top, width - 2.0 * MARGIN, HEADER), 9.0, &theme.shape, None);
    for (&left, title) in table.columns.iter().zip(heads) {
        canvas.text(title, Point::new(left, top + 41.0), NAME, &theme.ink, Anchor::Start);
    }
    let mut y = top + HEADER;
    for (rank, path) in traces.paths.iter().enumerate() {
        if rank > 0 {
            canvas.gap(Point::new(MARGIN, y), Point::new(width - MARGIN, y), &theme.frame, 1.5);
        }
        y = table.draw_row(&mut canvas, path, y);
    }
    Ok(canvas.finish(diagram, Size { width, height: y + MARGIN - 12.0 }))
}

fn widths(diagram: &Diagram, traces: &Traces, heads: &[&str], titles: &[Vec<String>], fonts: &Fonts) -> Vec<f64> {
    let badge = fonts.width(diagram.language.words().missing, LABEL) + 2.0 * BADGE_PADDING;
    let mut widths: Vec<_> =
        heads.iter().map(|head| fonts.width(head, NAME).max(badge).max(NARROWEST_COLUMN)).collect();
    for path in &traces.paths {
        for (width, cell) in widths.iter_mut().zip(path.row()) {
            if let Some(node) = cell {
                let name = fonts.width(&diagram.nodes[node].name, NAME);
                *width = width.max(name).max(fonts.widest(&titles[node], LABEL));
            }
        }
    }
    widths
}

impl Table<'_> {
    /// Draws a trace from `top` down, and returns the top of the next one.
    fn draw_row(&self, canvas: &mut Canvas, path: &Path, top: f64) -> f64 {
        let theme = canvas.theme;
        let lines = path.row().flatten().map(|node| self.titles[node].len()).max().unwrap_or(0);
        let height = lines as f64 * LABEL.line_height + 78.0;
        if self.diagram.nodes[path.trace].highlighted {
            canvas.rect(Rect::new(MARGIN, top + 5.0, 5.0, height - 10.0), 2.5, &theme.accent, None);
        }
        for ((column, cell), &left) in path.row().enumerate().zip(&self.columns) {
            let Some(node) = cell else {
                self.draw_missing(canvas, Point::new(left, top + height / 2.0));
                continue;
            };
            let ink = if column == 0 { &theme.accent } else { &theme.ink };
            canvas.text(&self.diagram.nodes[node].name, Point::new(left, top + 39.0), NAME, ink, Anchor::Start);
            canvas.lines(&self.titles[node], Point::new(left, top + 69.0), LABEL, &theme.secondary, Anchor::Start);
        }
        top + height
    }

    fn draw_missing(&self, canvas: &mut Canvas, at: Point) {
        let theme = canvas.theme;
        let word = self.diagram.language.words().missing;
        let width = canvas.fonts.width(word, LABEL) + 2.0 * BADGE_PADDING;
        let badge = Rect::new(at.x - BADGE_PADDING, at.y - 20.0, width, 40.0);
        canvas.rect(badge, 7.0, theme.group(0), Some((&theme.frame, 1.5)));
        canvas.text(word, Point::new(at.x, at.y + LABEL.drop()), LABEL, &theme.secondary, Anchor::Start);
    }
}
