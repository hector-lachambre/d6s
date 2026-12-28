//! A rectangular table on one continuous colour scale.
use super::Kind;
use super::shared::series;
use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, MARGIN};
use crate::drawing::text::{Fonts, LABEL, NAME};
use crate::drawing::theme::Theme;
use crate::language::grammar::*;
use crate::model::{Diagram, NodeId};

pub static KIND: Kind = Kind {
    name: "heatmap",
    help: "Values at the intersection of rows and columns",
    page: include_str!("../../docs/kinds/heatmap.md"),
    grammar: Grammar {
        aliases: &["heatmapchart"],
        options: &[SUBTITLE, LANGUAGE, THEME, UNIT],
        keywords: &[&[
            own("column", "column mon \"Monday\"", "A column in reading order", &[], |b, s| {
                series::axis(b, s, "column")
            }),
            Keyword {
                measures: Some("column"),
                ..own("row", "row morning [mon: 40]", "One value per column", &[], |b, s| {
                    series::row(b, s, "row", false)
                })
            },
        ]],
        link: None,
        finish: |b| {
            let table = b.diagram.content.get_mut::<series::Table>();
            if table.axes.is_empty() || table.series.is_empty() {
                return Err(Diagnostic::at(b.header, "a heatmap needs columns and rows")
                    .help("add `column mon` and `row morning [mon: 40]`"));
            }
            Ok(())
        },
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

const COLUMN_LIMIT: f64 = 128.0;
const ROW_LIMIT: f64 = 220.0;
const NARROWEST_CONTENT: f64 = 920.0;
const LOWEST_ROW: f64 = 76.0;
/// Between the name of a row and its cells.
const ROW_GAP: f64 = 28.0;
/// Between a cell and the edges of its row and of its column.
const INSET: f64 = 3.0;
/// The legend: its height, and its shades.
const LEGEND: f64 = 50.0;
const SHADES: u8 = 12;
const SHADE_WIDTH: f64 = 16.0;

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let series::Table { axes, series } = diagram.content.get();
    let words = diagram.language.words();
    let title = |id: NodeId| &diagram.nodes[id].title;
    let columns: Vec<_> = axes.iter().map(|&id| fonts.wrap(title(id), LABEL, COLUMN_LIMIT)).collect();
    let rows: Vec<_> = series.iter().map(|(id, _)| fonts.wrap(title(*id), NAME, ROW_LIMIT)).collect();
    let labels: Vec<Vec<_>> =
        series.iter().map(|(_, values)| values.iter().map(|value| value.write(words)).collect()).collect();
    let maximum = *series.iter().flat_map(|(_, values)| values).max().expect("a heatmap has values");
    let gutter = rows.iter().map(|lines| fonts.widest(lines, NAME)).fold(0.0, f64::max) + ROW_GAP;
    let widest_column = columns.iter().map(|lines| fonts.widest(lines, LABEL));
    let widest_label = labels.iter().map(|row| fonts.widest(row, NAME));
    let column = widest_column.chain(widest_label).fold(80.0, f64::max) + 32.0;
    let unit = diagram.unit.as_deref().unwrap_or("");
    let legend = fonts.width(unit, LABEL) + fonts.width(&maximum.write(words), LABEL) + 320.0;

    let mut canvas = Canvas::new(theme, fonts);
    let content = (gutter + column * axes.len() as f64).max(NARROWEST_CONTENT).max(legend);
    let (width, top) = canvas.header(diagram, content);
    let left = MARGIN + gutter;
    let step = (width - left - MARGIN) / axes.len() as f64;
    let middle = |column: usize| left + (column as f64 * step) + step / 2.0;
    let mut y = top + columns.iter().map(Vec::len).max().unwrap_or(0) as f64 * LABEL.line_height + 16.0;
    for (i, lines) in columns.iter().enumerate() {
        let first = Point::new(middle(i), y - 18.0 - LABEL.rise(lines.len()));
        canvas.lines(lines, first, LABEL, &theme.secondary, Anchor::Middle);
    }
    for ((name, labels), (_, values)) in rows.iter().zip(&labels).zip(series) {
        let height = (name.len() as f64 * NAME.line_height + 32.0).max(LOWEST_ROW);
        let center = y + height / 2.0;
        canvas.centered(name, Point::new(left - ROW_GAP, center), NAME, &theme.ink, Anchor::End);
        for (i, (value, label)) in values.iter().zip(labels).enumerate() {
            let ratio = if maximum.is_zero() { 0.0 } else { value.value() / maximum.value() };
            let (fill, ink) = theme.heat(ratio);
            let cell = Rect::new(left + i as f64 * step, y, step, height).inflate(-INSET);
            canvas.rect(cell, 4.0, &fill, None);
            canvas.text(label, Point::new(middle(i), center + NAME.drop()), NAME, ink, Anchor::Middle);
        }
        y += height;
    }
    if !maximum.is_zero() {
        draw_legend(&mut canvas, &diagram.written(maximum), Point::new(width - MARGIN, y));
        y += LEGEND;
    } else if !unit.is_empty() {
        canvas.text(unit, Point::new(MARGIN, y + 46.0), LABEL, &theme.secondary, Anchor::Start);
        y += LEGEND;
    }
    Ok(canvas.finish(diagram, Size { width, height: y + MARGIN }))
}

/// Draws the scale of the colors, from zero to the largest value, on the left of this corner.
fn draw_legend(canvas: &mut Canvas, largest: &str, corner: Point) {
    let theme = canvas.theme;
    let start = corner.x - canvas.fonts.width(largest, LABEL) - 208.0;
    for i in 0..SHADES {
        let area = Rect::new(start + f64::from(i) * SHADE_WIDTH, corner.y + 32.0, SHADE_WIDTH - 1.0, 16.0);
        canvas.rect(area, 1.0, &theme.heat(f64::from(i) / f64::from(SHADES - 1)).0, None);
    }
    let y = corner.y + 46.0;
    canvas.text("0", Point::new(start - 16.0, y), LABEL, &theme.secondary, Anchor::End);
    canvas.text(largest, Point::new(corner.x, y), LABEL, &theme.secondary, Anchor::End);
}
