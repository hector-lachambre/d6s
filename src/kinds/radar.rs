//! Profiles compared on the same axes, beside the table of their scores.

use std::f64::consts::TAU;

use super::Kind;
use super::shared::series::{self, Pen};
use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, MARGIN, num, polyline};
use crate::drawing::text::{Fonts, LABEL, NAME};
use crate::drawing::theme::Theme;
use crate::language::grammar::*;
use crate::model::Diagram;

pub static KIND: Kind = Kind {
    name: "radar",
    help: "Profiles compared on a common scale across several axes",
    page: include_str!("../../docs/kinds/radar.md"),
    grammar: Grammar {
        aliases: &["radarchart", "spider", "spiderchart"],
        options: &[SUBTITLE, LANGUAGE, THEME],
        keywords: &[&[
            own("axis", "axis speed \"Speed\"", "A measure from 0 to 100, clockwise from the top", &[], |b, s| {
                series::axis(b, s, "axis")
            }),
            Keyword {
                measures: Some("axis"),
                ..own(
                    "series",
                    "series local [speed: 70, cost: 90, quality: 80]",
                    "One score on every axis",
                    &[HIGHLIGHT],
                    |b, s| series::row(b, s, "series", true),
                )
            },
        ]],
        link: None,
        finish: |builder| {
            let radar = builder.diagram.content.get_mut::<series::Table>();
            if !(3..=5).contains(&radar.axes.len()) {
                return Err(Diagnostic::at(builder.header, "a radar chart needs 3 to 5 axes")
                    .help("declare each one with `axis speed`"));
            }
            if !(1..=5).contains(&radar.series.len()) {
                return Err(Diagnostic::at(builder.header, "a radar chart needs 1 to 5 series")
                    .help("write one series per profile, with a value on each axis"));
            }
            Ok(())
        },
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

const AXIS_LIMIT: f64 = 168.0;
const NAME_LIMIT: f64 = 120.0;
const SMALLEST_RADIUS: f64 = 214.0;
/// Between the end of an axis and its name.
const AXIS_GAP: f64 = 24.0;
const NARROWEST_COLUMN: f64 = 62.0;
const COLUMN_GAP: f64 = 32.0;
const ROW_PADDING: f64 = 32.0;
const RANGE: &str = "0–100";
const PATTERNS: [(f64, f64); 4] = [(12.0, 8.0), (2.0, 7.0), (22.0, 7.0), (6.0, 5.0)];

/// The axes around their center.
struct Web {
    /// The name of each axis, and the way it goes for a length of one.
    labels: Vec<Vec<String>>,
    directions: Vec<Point>,
    radius: f64,
    center: Point,
}

/// The scores under the name of each series, which keep overlapping and zero ones readable.
struct Scores {
    names: Vec<Vec<String>>,
    values: Vec<Vec<String>>,
    /// Width of the names of the axes, then of each series.
    heading: f64,
    columns: Vec<f64>,
    /// Height of the names of the series, then of each axis.
    header: f64,
    rows: Vec<f64>,
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let table: &series::Table = diagram.content.get();
    let mut web = Web::new(diagram, table, fonts);
    let scores = Scores::new(diagram, table, &web.labels, fonts);
    let side = web.side(fonts);
    let below = web.directions.iter().map(|way| way.y * web.radius).fold(0.0, f64::max);
    let plot = web.radius + below + 2.0 * (AXIS_GAP + web.tallest());
    let height = scores.height().max(plot);

    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, 2.0 * side + 32.0 + scores.width());
    web.center = Point::new(MARGIN + side, top + height / 2.0 + (web.radius - below) / 2.0);
    web.draw(&mut canvas);
    let corner = Point::new(width - MARGIN - scores.width(), top + (height - scores.height()) / 2.0);
    scores.draw_axes(&mut canvas, &web.labels, corner);
    for (rank, i) in table.drawing_order(diagram).into_iter().enumerate() {
        let (id, profile) = &table.series[i];
        let node = &diagram.nodes[*id];
        let pen = Pen::new(theme, rank, node.highlighted, PATTERNS);
        let points: Vec<_> = profile.iter().enumerate().map(|(axis, score)| web.at(axis, score.value())).collect();
        let outline = format!("{}Z", polyline(&points));
        let key = Point::new(scores.column(i, corner.x), corner.y + 6.0);
        let is_marked = node.highlighted || table.series.len() == 1;
        if is_marked {
            canvas.veil(&outline, (pen.ink, 0.12), None, &node.title);
        }
        // The line pattern is repeated above the scores.
        let sample = format!("M{} {}h48", num(key.x - 24.0), num(key.y));
        for path in [&outline, &sample] {
            pen.stroke(&mut canvas, path, if node.highlighted { 5.0 } else { 3.0 });
        }
        if is_marked {
            for point in points.into_iter().chain([key]) {
                canvas.ellipse(Rect::centered(point, 14.0, 14.0), pen.ink);
            }
        }
        scores.draw_column(&mut canvas, i, Point::new(key.x, corner.y), pen.ink);
    }
    Ok(canvas.finish(diagram, Size { width, height: top + height + MARGIN }))
}

impl Web {
    fn new(diagram: &Diagram, table: &series::Table, fonts: &Fonts) -> Self {
        let labels = table.axes.iter().map(|&axis| fonts.wrap(&diagram.nodes[axis].title, NAME, AXIS_LIMIT));
        let count = table.axes.len();
        let directions = (0..count).map(|axis| {
            let (sin, cos) = (TAU * axis as f64 / count as f64).sin_cos();
            Point::new(sin, -cos)
        });
        let mut web =
            Self { labels: labels.collect(), directions: directions.collect(), radius: 0.0, center: Point::default() };
        web.radius = SMALLEST_RADIUS.max(web.tallest() * 1.5);
        web
    }

    /// Height of the longest name of an axis.
    fn tallest(&self) -> f64 {
        self.labels.iter().map(Vec::len).max().unwrap_or(0) as f64 * NAME.line_height
    }

    /// Room on each side of the center, names included.
    fn side(&self, fonts: &Fonts) -> f64 {
        let axes = self.directions.iter().zip(&self.labels);
        axes.map(|(way, label)| way.x.abs() * self.radius + AXIS_GAP + fonts.widest(label, NAME)).fold(0.0, f64::max)
    }

    fn at(&self, axis: usize, score: f64) -> Point {
        let way = self.directions[axis];
        Point::new(
            self.center.x + way.x * self.radius * score / 100.0,
            self.center.y + way.y * self.radius * score / 100.0,
        )
    }

    fn draw(&self, canvas: &mut Canvas) {
        let theme = canvas.theme;
        for level in 1..=5 {
            let points: Vec<_> = (0..self.directions.len()).map(|axis| self.at(axis, f64::from(level * 20))).collect();
            let ink = if level == 5 { &theme.outline } else { &theme.frame };
            canvas.path(&format!("{}Z", polyline(&points)), "none", Some((ink, 1.5)));
        }
        for (axis, (way, label)) in self.directions.iter().zip(&self.labels).enumerate() {
            let tip = self.at(axis, 100.0);
            canvas.gap(self.center, tip, &theme.frame, 1.5);
            let height = label.len() as f64 * NAME.line_height;
            let (anchor, x, top) = if way.x.abs() < 0.01 {
                let top = if way.y < 0.0 { tip.y - AXIS_GAP - height } else { tip.y + AXIS_GAP };
                (Anchor::Middle, tip.x, top)
            } else {
                let top = if way.y > 0.4 { tip.y + 16.0 } else { tip.y - height / 2.0 };
                (if way.x < 0.0 { Anchor::End } else { Anchor::Start }, tip.x + way.x.signum() * 20.0, top)
            };
            canvas.lines(label, Point::new(x, top + 21.0), NAME, &theme.ink, anchor);
        }
    }
}

impl Scores {
    fn new(diagram: &Diagram, table: &series::Table, axes: &[Vec<String>], fonts: &Fonts) -> Self {
        let words = diagram.language.words();
        let names: Vec<_> =
            table.series.iter().map(|(id, _)| fonts.wrap(&diagram.nodes[*id].title, LABEL, NAME_LIMIT)).collect();
        let values: Vec<Vec<_>> =
            table.series.iter().map(|(_, profile)| profile.iter().map(|score| score.write(words)).collect()).collect();
        let columns = names.iter().zip(&values).map(|(name, scores)| {
            COLUMN_GAP + fonts.widest(name, LABEL).max(fonts.widest(scores, NAME)).max(NARROWEST_COLUMN)
        });
        let widest = axes.iter().map(|lines| fonts.widest(lines, NAME)).fold(0.0, f64::max);
        let lines = names.iter().map(Vec::len).max().unwrap_or(0);
        Self {
            heading: widest.max(fonts.width(RANGE, LABEL)) + 24.0,
            columns: columns.collect(),
            header: 44.0 + lines as f64 * LABEL.line_height,
            rows: axes.iter().map(|lines| lines.len() as f64 * NAME.line_height + ROW_PADDING).collect(),
            names,
            values,
        }
    }

    fn width(&self) -> f64 {
        self.heading + self.columns.iter().sum::<f64>()
    }

    fn height(&self) -> f64 {
        self.header + self.rows.iter().sum::<f64>()
    }

    /// The middle of the scores of a series.
    fn column(&self, series: usize, left: f64) -> f64 {
        left + self.heading + self.columns[..series].iter().sum::<f64>() + self.columns[series] / 2.0
    }

    fn draw_axes(&self, canvas: &mut Canvas, axes: &[Vec<String>], corner: Point) {
        let theme = canvas.theme;
        let mut y = corner.y + self.header;
        canvas.text(RANGE, Point::new(corner.x, y - 20.0), LABEL, &theme.secondary, Anchor::Start);
        for (axis, &row) in axes.iter().zip(&self.rows) {
            canvas.gap(Point::new(corner.x, y), Point::new(corner.x + self.width(), y), &theme.frame, 1.0);
            canvas.lines(axis, Point::new(corner.x, y + 38.0), NAME, &theme.ink, Anchor::Start);
            y += row;
        }
    }

    fn draw_column(&self, canvas: &mut Canvas, series: usize, top: Point, ink: &str) {
        canvas.lines(&self.names[series], Point::new(top.x, top.y + 38.0), LABEL, ink, Anchor::Middle);
        let mut y = top.y + self.header;
        for (score, &row) in self.values[series].iter().zip(&self.rows) {
            canvas.text(score, Point::new(top.x, y + row / 2.0 + NAME.drop()), NAME, ink, Anchor::Middle);
            y += row;
        }
    }
}
