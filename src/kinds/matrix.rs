//! Free-form labels in a row by column matrix. Each directed link supplies one cell.
use std::collections::BTreeMap;

use super::shared::boards::{self, Records};
use super::{Kind, View};
use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, MARGIN};
use crate::drawing::text::{Fonts, LABEL, NAME, Style};
use crate::drawing::theme::Theme;
use crate::language::grammar::*;
use crate::language::source::Choice;
use crate::model::{Diagram, Endpoint, NodeId};

const VIEW: Choice<'static> = Choice::one_of("view", &["badges"], "Choose a layout for the same data");

pub static KIND: Kind = Kind {
    views: &[&BADGES],
    name: "matrix",
    help: "Relationships between rows and columns, including responsibilities and compatibility",
    page: include_str!("../../docs/kinds/matrix.md"),
    grammar: Grammar {
        options: &[VIEW, SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[
            own("column", "column release", "A column heading", &[ICON, HIGHLIGHT], |b, s| {
                boards::record(b, s, "column", &[])
            }),
            own("row", "row tests", "A row heading", &[ICON], |b, s| boards::record(b, s, "row", &[])),
        ]],
        link: Some((crate::language::parser::link, &[ICON])),
        finish: |b| {
            let records = b.diagram.content.get_mut::<Records>();
            for axis in ["row", "column"] {
                if records.named(axis).is_empty() {
                    return Err(Diagnostic::new(format!("a matrix needs a {axis}"))
                        .help("declare both axes before assigning cells"));
                }
            }
            Ok(())
        },
        check: |d| boards::resolve(d, Matrix::read),
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

static BADGES: View = View {
    aliases: &["dp-security-matrix", "access"],
    ..View::new("badges", include_str!("../../docs/views/badges.md"), |d, t, f| draw(d, t, f, true))
};

struct Matrix {
    rows: Vec<NodeId>,
    columns: Vec<NodeId>,
    /// The rank of the link that fills each cell, by row and column.
    cells: BTreeMap<(NodeId, NodeId), usize>,
}

impl Matrix {
    fn read(diagram: &Diagram, records: &Records) -> Result<Self> {
        let mut cells = BTreeMap::new();
        for (link, edge) in diagram.edges().enumerate() {
            let (Endpoint::Node(row), Endpoint::Node(column)) = (edge.from, edge.to) else {
                unreachable!("a matrix has no groups")
            };
            let is_cell = records.get(row).word == "row" && records.get(column).word == "column";
            if !is_cell || edge.both_ways {
                return Err(Diagnostic::at(edge.span, "a cell connects a row to a column")
                    .help("write `tests -> release \"Owner\"`"));
            }
            if edge.dashed {
                return Err(
                    Diagnostic::at(edge.span, "assignments require a solid arrow").help("replace `..>` with `->`")
                );
            }
            if edge.label.as_deref().unwrap_or_default().trim().is_empty() && edge.icon.is_none() {
                return Err(Diagnostic::at(edge.span, "a cell needs a label or an icon")
                    .help("add a label in quotes or an option such as `[icon: check]`"));
            }
            if cells.insert((row, column), link).is_some() {
                return Err(Diagnostic::at(edge.span, "duplicate assignment").help("write one value for this pair"));
            }
        }
        Ok(Self { rows: records.ids("row"), columns: records.ids("column"), cells })
    }
}

const COLUMN_LIMIT: f64 = 162.0;
const ROW_LIMIT: f64 = 218.0;
const CELL_LIMIT: f64 = 168.0;
const NARROWEST_COLUMN: f64 = 114.0;
const NARROWEST_ROW_TITLE: f64 = 140.0;
const ICON_SIZE: f64 = 24.0;
/// Between an icon and its text.
const ICON_GAP: f64 = 10.0;

/// A text on its lines, after its icon.
struct Label<'a> {
    icon: Option<&'a str>,
    lines: Vec<String>,
    width: f64,
    height: f64,
    style: Style,
}

impl<'a> Label<'a> {
    fn new(fonts: &Fonts, text: &str, icon: Option<&'a str>, style: Style, limit: f64) -> Self {
        let lines = fonts.wrap(text, style, limit);
        let mut width = fonts.widest(&lines, style);
        let mut height = lines.len() as f64 * style.line_height;
        if icon.is_some() {
            width += if lines.is_empty() { ICON_SIZE } else { ICON_SIZE + ICON_GAP };
            height = height.max(ICON_SIZE);
        }
        Self { icon, lines, width, height, style }
    }

    fn draw(&self, canvas: &mut Canvas, left: f64, middle: f64, ink: &str) {
        let mut x = left;
        if let Some(icon) = self.icon {
            canvas.icon(icon, Point::new(x + ICON_SIZE / 2.0, middle), ICON_SIZE, ink);
            x += ICON_SIZE + ICON_GAP;
        }
        let first = middle + self.style.line_height * (0.77 - self.lines.len() as f64 / 2.0);
        canvas.lines(&self.lines, Point::new(x, first), self.style, ink, Anchor::Start);
    }
}

struct Table<'a> {
    diagram: &'a Diagram,
    matrix: &'a Matrix,
    has_badges: bool,
    columns: Vec<Label<'a>>,
    rows: Vec<Label<'a>>,
    cells: BTreeMap<(NodeId, NodeId), Label<'a>>,
    width: f64,
    left: f64,
    step: f64,
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    draw(diagram, theme, fonts, false)
}

fn draw(diagram: &Diagram, theme: &Theme, fonts: &Fonts, has_badges: bool) -> Result<String> {
    let matrix: &Matrix = diagram.content.get();
    let heading = |&node: &NodeId, limit| {
        let node = &diagram.nodes[node];
        Label::new(fonts, &node.title, node.icon.as_deref(), NAME, limit)
    };
    let columns: Vec<_> = matrix.columns.iter().map(|column| heading(column, COLUMN_LIMIT)).collect();
    let rows: Vec<_> = matrix.rows.iter().map(|row| heading(row, ROW_LIMIT)).collect();
    let links: Vec<_> = diagram.edges().collect();
    let cell = |link: usize| {
        let edge = links[link];
        Label::new(fonts, edge.label.as_deref().unwrap_or_default(), edge.icon.as_deref(), LABEL, CELL_LIMIT)
    };
    let cells: BTreeMap<_, _> = matrix.cells.iter().map(|(&at, &link)| (at, cell(link))).collect();
    let gutter = rows.iter().map(|label| label.width).fold(NARROWEST_ROW_TITLE, f64::max) + 40.0;
    let widest = columns.iter().chain(cells.values()).map(|label| label.width).fold(NARROWEST_COLUMN, f64::max);
    let column = widest + 52.0;

    let count = columns.len() as f64;
    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, gutter + column * count);
    let step = (width - 2.0 * MARGIN - gutter) / count;
    let table = Table { diagram, matrix, has_badges, columns, rows, cells, width, left: MARGIN + gutter, step };
    let mut y = table.draw_columns(&mut canvas, top);
    for row in 0..table.rows.len() {
        y = table.draw_row(&mut canvas, row, y);
    }
    Ok(canvas.finish(diagram, Size { width, height: y + MARGIN }))
}

impl Table<'_> {
    /// The middle of a column.
    fn column(&self, rank: usize) -> f64 {
        self.left + self.step * (rank as f64 + 0.5)
    }

    fn is_highlighted(&self, column: usize) -> bool {
        self.diagram.nodes[self.matrix.columns[column]].highlighted
    }

    /// Draws the headings from `top` down, and returns the top of the first row.
    fn draw_columns(&self, canvas: &mut Canvas, top: f64) -> f64 {
        let theme = canvas.theme;
        let height = self.columns.iter().map(|label| label.height).fold(0.0, f64::max) + 34.0;
        let bottom = top + height;
        for (rank, label) in self.columns.iter().enumerate() {
            let x = self.column(rank);
            let ink = if self.is_highlighted(rank) { &theme.accent } else { &theme.ink };
            label.draw(canvas, x - label.width / 2.0, top + height / 2.0, ink);
            if self.is_highlighted(rank) {
                let half = self.step / 2.0 - 4.0;
                canvas.gap(Point::new(x - half, bottom - 4.0), Point::new(x + half, bottom - 4.0), ink, 3.0);
            }
        }
        bottom
    }

    /// Draws a row from `top` down, and returns its bottom.
    fn draw_row(&self, canvas: &mut Canvas, rank: usize, top: f64) -> f64 {
        let theme = canvas.theme;
        let (row, title) = (self.matrix.rows[rank], &self.rows[rank]);
        let cells: Vec<_> = self.matrix.columns.iter().map(|&column| self.cells.get(&(row, column))).collect();
        let height = cells.iter().flatten().map(|cell| cell.height).fold(title.height, f64::max) + 42.0;
        let middle = top + height / 2.0;
        if self.has_badges {
            canvas.gap(Point::new(MARGIN, top), Point::new(self.width - MARGIN, top), &theme.frame, 1.4);
        }
        title.draw(canvas, MARGIN, middle, &theme.ink);
        for (column, cell) in cells.into_iter().enumerate() {
            let area = Rect::centered(Point::new(self.column(column), middle), self.step - 8.0, height - 8.0);
            match cell {
                Some(cell) => self.draw_cell(canvas, cell, area, self.is_highlighted(column)),
                None => self.draw_empty(canvas, area),
            }
        }
        top + height
    }

    fn draw_cell(&self, canvas: &mut Canvas, cell: &Label, area: Rect, highlighted: bool) {
        let theme = canvas.theme;
        let center = area.center();
        let (fill, ink) = if highlighted { (&theme.accent, &theme.on_accent) } else { (&theme.shape, &theme.ink) };
        if self.has_badges {
            canvas.rect(Rect::centered(center, cell.width + 32.0, cell.height + 18.0), 18.0, fill, None);
        } else {
            canvas.rect(area, 7.0, fill, None);
        }
        cell.draw(canvas, center.x - cell.width / 2.0, center.y, ink);
    }

    /// Draws a dash, so that nothing looks forgotten.
    fn draw_empty(&self, canvas: &mut Canvas, area: Rect) {
        let theme = canvas.theme;
        if !self.has_badges {
            canvas.rect(area, 7.0, &theme.canvas, Some((&theme.frame, 1.4)));
        }
        let Point { x, y } = area.center();
        canvas.gap(Point::new(x - 9.0, y), Point::new(x + 9.0, y), &theme.secondary, 2.0);
    }
}
