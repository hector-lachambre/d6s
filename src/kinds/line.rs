//! Equally spaced observations, with direct labels ordered by the last measurement.
use super::Kind;
use super::shared::scale::Scale;
use super::shared::series::{self, Pen};
use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, MARGIN, num, polyline};
use crate::drawing::text::{Fonts, LABEL, NAME};
use crate::drawing::theme::Theme;
use crate::language::grammar::*;
use crate::model::{Diagram, NodeId};
use crate::quantity::Quantity;

pub static KIND: Kind = Kind {
    name: "line",
    help: "Trends over evenly spaced periods",
    page: include_str!("../../docs/kinds/line.md"),
    grammar: Grammar {
        aliases: &["linechart", "linegraph"],
        options: &[SUBTITLE, LANGUAGE, THEME, UNIT],
        keywords: &[&[
            own("period", "period jan \"January\"", "One position on the horizontal axis", &[], |b, s| {
                series::axis(b, s, "period")
            }),
            Keyword {
                measures: Some("period"),
                ..own("series", "series coast [jan: 24, feb: 36]", "One value per period", &[HIGHLIGHT], |b, s| {
                    series::row(b, s, "series", false)
                })
            },
        ]],
        link: None,
        finish: |b| {
            let table = b.diagram.content.get_mut::<series::Table>();
            if table.axes.len() < 2 {
                return Err(Diagnostic::at(b.header, "a line needs at least two periods")
                    .help("add `period jan` and `period feb`"));
            }
            if !(1..=5).contains(&table.series.len()) {
                return Err(
                    Diagnostic::at(b.header, "a line chart needs 1 to 5 series").help("write one series per line")
                );
            }
            Ok(())
        },
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

const PERIOD_LIMIT: f64 = 124.0;
const NAME_LIMIT: f64 = 208.0;
const NARROWEST_PLOT: f64 = 800.0;
const LOWEST_PLOT: f64 = 432.0;
/// Between the end of a line and its name.
const LEAD: f64 = 76.0;
/// Two points of a period closer than this share their tooltip.
const TOUCHING: f64 = 16.0;
const PATTERNS: [(f64, f64); 4] = [(12.0, 7.0), (2.0, 7.0), (24.0, 7.0), (6.0, 5.0)];

struct Plot<'a> {
    diagram: &'a Diagram,
    table: &'a series::Table,
    area: Rect,
    scale: Scale,
}

/// The points of a series, drawn above every line.
struct Dots<'a> {
    points: Vec<Point>,
    pen: Pen<'a>,
    is_marked: bool,
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let table: &series::Table = diagram.content.get();
    let series::Table { axes, series } = table;
    let title = |id: NodeId| &diagram.nodes[id].title;
    let periods: Vec<_> = axes.iter().map(|&id| fonts.wrap(title(id), LABEL, PERIOD_LIMIT)).collect();
    let names: Vec<_> = series.iter().map(|(id, _)| fonts.wrap(title(*id), NAME, NAME_LIMIT)).collect();
    let largest = series.iter().flat_map(|(_, values)| values).max().expect("a line chart has values");
    let scale = Scale::new(diagram, *largest);
    let period = periods.iter().map(|lines| fonts.widest(lines, LABEL)).fold(0.0, f64::max);
    let gutter = (fonts.widest(&scale.ticks, LABEL) + 28.0).max(period / 2.0);
    let ends = series.iter().map(|(_, values)| fonts.width(&diagram.written(last(values)), LABEL));
    let widest_end = names.iter().map(|lines| fonts.widest(lines, NAME)).chain(ends).fold(0.0, f64::max);
    let tail = (widest_end + LEAD).max(period / 2.0);
    let rows: Vec<_> = names.iter().map(|lines| lines.len() as f64 * NAME.line_height + 48.0).collect();

    let mut canvas = Canvas::new(theme, fonts);
    let plot = ((period + 32.0) * (axes.len() - 1) as f64).max(NARROWEST_PLOT);
    let (width, top) = canvas.header(diagram, gutter + plot + tail);
    let height = rows.iter().sum::<f64>().max(LOWEST_PLOT);
    let area = Rect::new(MARGIN + gutter, top + 14.0, width - 2.0 * MARGIN - gutter - tail, height);
    let plot = Plot { diagram, table, area, scale };
    plot.scale.grid(&mut canvas, area);
    let mut bottom = area.bottom();
    for (i, lines) in periods.iter().enumerate() {
        let at = Point::new(plot.x(i), area.bottom() + 40.0);
        bottom = bottom.max(canvas.lines(lines, at, LABEL, &theme.secondary, Anchor::Middle));
    }
    let places = plot.name_places(&rows);
    let mut dots = Vec::new();
    for (rank, i) in table.drawing_order(diagram).into_iter().enumerate() {
        let pen = Pen::new(theme, rank, diagram.nodes[series[i].0].highlighted, PATTERNS);
        dots.push(plot.draw_line(&mut canvas, i, pen, places[i]));
        let left = area.right() + LEAD;
        let first = Point::new(left, places[i] - rows[i] / 2.0 + 32.0);
        let next = canvas.lines(&names[i], first, NAME, pen.ink, Anchor::Start);
        let end = diagram.written(last(&series[i].1));
        canvas.text(&end, Point::new(left, next), LABEL, pen.ink, Anchor::Start);
    }
    for dots in dots {
        plot.draw_dots(&mut canvas, &dots);
    }
    Ok(canvas.finish(diagram, Size { width, height: bottom + MARGIN - 16.0 }))
}

fn last(values: &[Quantity]) -> Quantity {
    *values.last().expect("a series has a value for each period")
}

impl Plot<'_> {
    fn x(&self, period: usize) -> f64 {
        self.area.x + self.area.width * period as f64 / (self.table.axes.len() - 1) as f64
    }

    fn y(&self, value: Quantity) -> f64 {
        self.area.bottom() - self.area.height * self.scale.fraction(value)
    }

    /// The middle of the name of each series: beside the end of its line, or as close as the other names allow. The first
    /// pass goes down and the second one up, so that no name leaves the plot.
    fn name_places(&self, rows: &[f64]) -> Vec<f64> {
        let series = &self.table.series;
        let mut order: Vec<_> = (0..series.len()).collect();
        order.sort_by_key(|&i| std::cmp::Reverse(last(&series[i].1)));
        let mut places = vec![0.0; series.len()];
        let mut limit = self.area.y;
        for &i in &order {
            places[i] = self.y(last(&series[i].1)).max(limit + rows[i] / 2.0);
            limit = places[i] + rows[i] / 2.0;
        }
        limit = self.area.bottom();
        for &i in order.iter().rev() {
            places[i] = places[i].min(limit - rows[i] / 2.0);
            limit = places[i] - rows[i] / 2.0;
        }
        places
    }

    /// Draws a series up to its name, and returns its points.
    fn draw_line<'a>(&self, canvas: &mut Canvas, series: usize, pen: Pen<'a>, name: f64) -> Dots<'a> {
        let (id, values) = &self.table.series[series];
        let node = &self.diagram.nodes[*id];
        let is_marked = node.highlighted || self.table.series.len() == 1;
        let points: Vec<_> =
            values.iter().enumerate().map(|(period, &value)| Point::new(self.x(period), self.y(value))).collect();
        let line = polyline(&points);
        if is_marked {
            let surface = format!("{line}V{}H{}Z", num(self.area.bottom()), num(self.area.x));
            canvas.veil(&surface, (pen.ink, 0.07), None, &node.title);
        }
        pen.stroke(canvas, &line, if is_marked { 5.0 } else { 3.5 });
        let end = points[points.len() - 1];
        let lead = format!("M{} {}l44 {}h16", num(end.x), num(end.y), num(name - end.y));
        pen.stroke(canvas, &lead, 2.0);
        Dots { points, pen, is_marked }
    }

    fn draw_dots(&self, canvas: &mut Canvas, dots: &Dots) {
        let Self { diagram, table, .. } = self;
        let hole = &canvas.theme.canvas;
        let size = if dots.is_marked { 16.0 } else { 9.0 };
        for (period, &at) in dots.points.iter().enumerate() {
            let touching = table.series.iter().filter(|(_, values)| (self.y(values[period]) - at.y).abs() <= TOUCHING);
            let values: Vec<_> = touching
                .map(|(id, values)| format!("{}: {}", diagram.nodes[*id].title, diagram.written(values[period])))
                .collect();
            let title = format!("{} · {}", diagram.nodes[table.axes[period]].title, values.join(" · "));
            canvas.explained(Some(&title), |canvas| {
                canvas.ellipse(Rect::centered(at, size, size), dots.pen.ink);
                if dots.is_marked {
                    canvas.ellipse(Rect::centered(at, 7.0, 7.0), hole);
                }
            });
        }
    }
}
