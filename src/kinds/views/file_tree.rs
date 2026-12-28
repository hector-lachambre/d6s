//! An indented directory listing. The parser stores nodes in depth-first source order.

use crate::diagnostic::Result;
use crate::drawing::geometry::{Point, Rect, Size, ceil8};
use crate::drawing::svg::{Anchor, Canvas, Link, MARGIN, num};
use crate::drawing::text::{DESCRIPTION, Fonts, GROUP_TITLE, Style, Weight};
use crate::drawing::theme::Theme;
use crate::kinds::View;
use crate::kinds::shared::nesting::Nesting;
use crate::model::{Diagram, Node, NodeId};

pub static VIEW: View = View::new("file-tree", include_str!("../../../docs/views/file-tree.md"), render);

const INDENT: f64 = 40.0;
const ICON: f64 = 24.0;
const ROW_HEIGHT: f64 = 40.0;
const COLUMN_GAP: f64 = 48.0;
const HIGHLIGHT_PAD: f64 = 8.0;
const HIGHLIGHT_HEIGHT: f64 = 34.0;

fn name_style(folder: bool) -> Style {
    if folder { GROUP_TITLE } else { Style { weight: Weight::Medium, ..GROUP_TITLE } }
}

struct Row<'a> {
    node: &'a Node,
    icon: Option<&'a str>,
    folder: bool,
    details: Vec<String>,
    width: f64,
    x: f64,
    y: f64,
}

impl Row<'_> {
    fn name_x(&self) -> f64 {
        let inset = match (self.icon, self.node.highlighted) {
            (Some(_), _) => ICON + 16.0,
            (None, true) => HIGHLIGHT_PAD,
            (None, false) => 0.0,
        };
        self.x + inset
    }

    /// Includes the highlight padding when measuring the page and the start of a leader.
    fn right(&self) -> f64 {
        self.name_x() + self.width + if self.node.highlighted { HIGHLIGHT_PAD } else { 0.0 }
    }

    /// The last arm rounds off the vertical guide. Earlier arms meet it squarely.
    fn branches(&self, canvas: &mut Canvas, top: f64, children: &[NodeId], rows: &[Self]) {
        let Some((&last, siblings)) = children.split_last() else { return };
        let x = MARGIN + self.x + ICON / 2.0;
        let end = MARGIN + self.x + INDENT - 8.0;
        let y = top + rows[last].y;
        let start = if self.node.highlighted && self.icon.is_none() { HIGHLIGHT_HEIGHT / 2.0 + 5.0 } else { 16.0 };
        let points = [Point::new(x, top + self.y + start), Point::new(x, y), Point::new(end, y)];
        let color = &canvas.theme.lifeline;
        canvas.link_in(&Link::plain(&points, 8.0, 0.0), color, 2.0);
        for &id in siblings {
            let at = top + rows[id].y;
            canvas.gap(Point::new(x, at), Point::new(end, at), color, 2.0);
        }
    }

    fn draw(&self, canvas: &mut Canvas, top: f64, column: f64) {
        let theme = canvas.theme;
        let y = top + self.y;
        let name = MARGIN + self.name_x();
        let ink = if self.node.highlighted {
            let area = Rect::new(
                name - HIGHLIGHT_PAD,
                y - HIGHLIGHT_HEIGHT / 2.0,
                self.width + 2.0 * HIGHLIGHT_PAD,
                HIGHLIGHT_HEIGHT,
            );
            canvas.rect(area, 7.0, &theme.accent, None);
            &theme.on_accent
        } else {
            &theme.ink
        };
        if let Some(icon) = self.icon {
            let color = if self.folder || self.node.highlighted { &theme.accent } else { &theme.symbol };
            canvas.icon(icon, Point::new(MARGIN + self.x + ICON / 2.0, y), ICON, color);
        }
        let style = name_style(self.folder);
        canvas.text(&self.node.title, Point::new(name, y + 7.0), style, ink, Anchor::Start);
        if self.details.is_empty() {
            return;
        }
        // A leader keeps the eye on the same row across a wide gap.
        let right = MARGIN + self.right();
        if column - right > 5.0 * ROW_HEIGHT {
            let path = format!("M{} {}H{}", num(column - 16.0), num(y), num(right + 16.0));
            canvas.dashes(&path, &theme.lifeline, 1.8, (0.5, 6.5));
        }
        canvas.lines(&self.details, Point::new(column, y + 7.0), DESCRIPTION, &theme.secondary, Anchor::Start);
    }
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let tree = Nesting::new(&diagram.nodes);
    let mut rows = Vec::with_capacity(tree.nodes.len());
    let mut height = 0.0;
    for (id, node) in tree.nodes.iter().enumerate() {
        let folder = !tree.is_leaf(id) || node.title.ends_with('/');
        let default = if folder { "folder" } else { "file" };
        let icon = node.icon.as_deref().or((!node.icon_hidden).then_some(default));
        let details = fonts.wrap(node.description.as_deref().unwrap_or_default(), DESCRIPTION, 340.0);
        let width = fonts.width(&node.title, name_style(folder));
        let x = tree.depths[id] as f64 * INDENT;
        let y = height + ROW_HEIGHT / 2.0;
        let row = Row { node, icon, folder, details, width, x, y };
        height += ROW_HEIGHT + DESCRIPTION.rise(row.details.len());
        rows.push(row);
    }

    // Only annotated entries set the column. Other names can use the full width of the page.
    let annotated = rows.iter().filter(|row| !row.details.is_empty());
    let column = annotated.clone().map(|row| row.name_x() + row.width + COLUMN_GAP).fold(0.0, f64::max);
    let notes = annotated.map(|row| fonts.widest(&row.details, DESCRIPTION)).fold(0.0, f64::max);
    let content = rows.iter().map(Row::right).fold(column + notes, f64::max);
    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, content);
    for (row, children) in rows.iter().zip(&tree.children) {
        row.branches(&mut canvas, top, children, &rows);
        row.draw(&mut canvas, top, MARGIN + column);
    }
    Ok(canvas.finish(diagram, Size { width, height: ceil8(top + height + MARGIN) }))
}
