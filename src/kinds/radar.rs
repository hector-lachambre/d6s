//! Profiles compared on the same axes. The table keeps overlapping and zero scores readable.

use std::f64::consts::TAU;

use super::Kind;
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::{Diagram, NodeId, Role};
use crate::parser::Builder;
use crate::quantity::Quantity;
use crate::source::Statement;
use crate::svg::{Anchor, Canvas, MARGIN, num};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

pub static KIND: Kind = Kind {
    name: "radar",
    help: "Profiles compared on a common scale across several axes",
    page: include_str!("../../docs/kinds/radar.md"),
    grammar: Grammar {
        aliases: &["radarchart", "spider", "spiderchart"],
        options: &[SUBTITLE, LANGUAGE, THEME],
        keywords: &[&[
            own("axis", "axis speed \"Speed\"", "A measure from 0 to 100, clockwise from the top", &[], axis),
            Keyword {
                measures: Some("axis"),
                ..own(
                    "series",
                    "series local [speed: 70, cost: 90, quality: 80]",
                    "One score on every axis",
                    &[HIGHLIGHT],
                    series,
                )
            },
        ]],
        link: None,
        finish: |builder| {
            let radar = &builder.diagram.radar;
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

#[derive(Debug, Clone, Default)]
pub struct Radar {
    axes: Vec<NodeId>,
    series: Vec<(NodeId, Vec<Quantity>)>,
}

fn axis(builder: &mut Builder, mut statement: Statement) -> Result<()> {
    let id = builder.element("axis", Role::Item, Icon::None, &mut statement)?;
    statement.end()?;
    let node = &builder.diagram.nodes[id];
    if node.name == HIGHLIGHT.name {
        return Err(Diagnostic::at(node.span, "`highlight` is a series option").help("give this axis another name"));
    }
    builder.diagram.radar.axes.push(id);
    Ok(())
}

fn series(builder: &mut Builder, mut statement: Statement) -> Result<()> {
    // A measure named "icon" or "changed" is a score, not a node option.
    let options = std::mem::take(&mut statement.options);
    let id = builder.element("series", Role::Item, Icon::None, &mut statement)?;
    builder.diagram.nodes[id].highlighted = builder.highlight(&options)?;
    statement.end()?;
    let node = &builder.diagram.nodes[id];
    let mut scores = Vec::new();
    for axis in &builder.measures {
        let Some((word, span)) = options.value(axis) else {
            return Err(Diagnostic::at(node.span, format!("`{}` has no score for `{axis}`", node.name))
                .help(format!("add `{axis}: 50` to its options")));
        };
        let score = Quantity::parse(&word, span)?;
        if score.value() > 100.0 {
            return Err(Diagnostic::at(span, "a score goes from 0 to 100").help("use the same scale on every axis"));
        }
        scores.push(score);
    }
    builder.diagram.radar.series.push((id, scores));
    Ok(())
}

fn polygon(points: &[Point]) -> String {
    let pairs: Vec<_> = points.iter().map(|p| format!("{} {}", num(p.x), num(p.y))).collect();
    format!("M{}Z", pairs.join("L"))
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let Radar { axes, series } = &diagram.radar;
    let labels: Vec<_> = axes.iter().map(|&id| fonts.wrap(&diagram.nodes[id].title, NAME, 168.0)).collect();
    let names: Vec<_> = series.iter().map(|(id, _)| fonts.wrap(&diagram.nodes[*id].title, LABEL, 120.0)).collect();
    let values: Vec<Vec<_>> =
        series.iter().map(|(_, scores)| scores.iter().map(|s| s.write(diagram.language.words())).collect()).collect();
    let widest = labels.iter().map(|lines| fonts.widest(lines, NAME)).fold(0.0, f64::max);
    let tallest = labels.iter().map(|l| l.len()).max().unwrap() as f64 * NAME.line_height;
    let radius = 214.0_f64.max(tallest * 1.5);
    let directions: Vec<_> = (0..axes.len())
        .map(|i| {
            let (sin, cos) = (TAU * i as f64 / axes.len() as f64).sin_cos();
            Point::new(sin, -cos)
        })
        .collect();
    let side = directions
        .iter()
        .zip(&labels)
        .map(|(d, label)| d.x.abs() * radius + 24.0 + fonts.widest(label, NAME))
        .fold(0.0, f64::max);
    let below = directions.iter().map(|d| d.y * radius).fold(0.0, f64::max);
    let plot_height = radius + below + 2.0 * (24.0 + tallest);
    let cols: Vec<_> = names
        .iter()
        .zip(&values)
        .map(|(name, scores)| 32.0 + fonts.widest(name, LABEL).max(fonts.widest(scores, NAME)).max(62.0))
        .collect();
    let header = 44.0 + names.iter().map(|lines| lines.len()).max().unwrap() as f64 * LABEL.line_height;
    let heading = widest.max(fonts.width("0–100", LABEL)) + 24.0;
    let table_width = heading + cols.iter().sum::<f64>();
    let rows: Vec<_> = labels.iter().map(|lines| lines.len() as f64 * NAME.line_height + 32.0).collect();
    let table_height = header + rows.iter().sum::<f64>();
    let height = table_height.max(plot_height);
    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, 2.0 * side + 32.0 + table_width);
    let center = Point::new(MARGIN + side, top + height / 2.0 + (radius - below) / 2.0);
    let point = |i: usize, score: f64| {
        Point::new(
            center.x + directions[i].x * radius * score / 100.0,
            center.y + directions[i].y * radius * score / 100.0,
        )
    };
    for level in 1..=5 {
        let points: Vec<_> = (0..axes.len()).map(|i| point(i, f64::from(level * 20))).collect();
        let stroke = if level == 5 { &theme.outline } else { &theme.frame };
        canvas.path(&polygon(&points), "none", Some((stroke, 1.5)));
    }
    for (i, d) in directions.iter().enumerate() {
        let tip = point(i, 100.0);
        canvas.gap(center, tip, &theme.frame, 1.5);
        let h = labels[i].len() as f64 * NAME.line_height;
        let (anchor, x, y) = if d.x.abs() < 0.01 {
            (Anchor::Middle, tip.x, if d.y < 0.0 { tip.y - 24.0 - h } else { tip.y + 24.0 })
        } else {
            let y = if d.y > 0.4 { tip.y + 16.0 } else { tip.y - h / 2.0 };
            (if d.x < 0.0 { Anchor::End } else { Anchor::Start }, tip.x + d.x.signum() * 20.0, y)
        };
        canvas.lines(&labels[i], Point::new(x, y + 21.0), NAME, &theme.ink, anchor);
    }

    // Repeat the line pattern in each column header, so colour is never the only key.
    let left = width - MARGIN - table_width;
    let table_top = top + (height - table_height) / 2.0;
    let mut y = table_top + header;
    canvas.text("0–100", Point::new(left, y - 20.0), LABEL, &theme.secondary, Anchor::Start);
    let mut centers = Vec::new();
    for (label, &row) in labels.iter().zip(&rows) {
        canvas.gap(Point::new(left, y), Point::new(width - MARGIN, y), &theme.frame, 1.0);
        centers.push(y + row / 2.0);
        canvas.lines(label, Point::new(left, y + 38.0), NAME, &theme.ink, Anchor::Start);
        y += row;
    }
    let highlighted = |i: usize| diagram.nodes[series[i].0].highlighted;
    let mut order: Vec<_> = (0..series.len()).collect();
    order.sort_by_key(|&i| highlighted(i));
    for (rank, i) in order.into_iter().enumerate() {
        let focus = highlighted(i);
        let color = if focus {
            &theme.accent
        } else if rank % 2 == 0 {
            &theme.ink
        } else {
            &theme.secondary
        };
        let points: Vec<_> = series[i].1.iter().enumerate().map(|(index, score)| point(index, score.value())).collect();
        let data = polygon(&points);
        let x = left + heading + cols[..i].iter().sum::<f64>() + cols[i] / 2.0;
        let key = format!("M{} {}h48", num(x - 24.0), num(table_top + 6.0));
        let marked = focus || series.len() == 1;
        if marked {
            canvas.veil(&data, (color, 0.12), None, &diagram.nodes[series[i].0].title);
        }
        for path in [&data, &key] {
            if focus || rank == 0 {
                canvas.path(path, "none", Some((color, if focus { 5.0 } else { 3.0 })));
            } else {
                canvas.dashes(path, color, 3.0, [(12.0, 8.0), (2.0, 7.0), (22.0, 7.0), (6.0, 5.0)][rank - 1]);
            }
        }
        if marked {
            for p in points.into_iter().chain([Point::new(x, table_top + 6.0)]) {
                canvas.ellipse(Rect::centered(p, 14.0, 14.0), color);
            }
        }
        canvas.lines(&names[i], Point::new(x, table_top + 38.0), LABEL, color, Anchor::Middle);
        for (score, &y) in values[i].iter().zip(&centers) {
            canvas.text(score, Point::new(x, y + 8.0), NAME, color, Anchor::Middle);
        }
    }
    Ok(canvas.finish(diagram, Size { width, height: top + height + MARGIN }))
}
