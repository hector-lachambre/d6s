//! Equally spaced observations, with direct labels ordered by the last measurement.
use super::{Kind, scale::Scale, series};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::Diagram;
use crate::svg::{Anchor, Canvas, MARGIN, num};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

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

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let series::Table { axes, series } = d.content.get();
    let labels: Vec<_> = axes.iter().map(|&id| f.wrap(&d.nodes[id].title, LABEL, 124.0)).collect();
    let names: Vec<_> = series.iter().map(|(id, _)| f.wrap(&d.nodes[*id].title, NAME, 208.0)).collect();
    let scale = Scale::new(d, *series.iter().flat_map(|(_, v)| v).max().unwrap());
    let first = labels.iter().map(|n| f.widest(n, LABEL)).fold(0.0, f64::max);
    let gutter = (f.widest(&scale.ticks, LABEL) + 28.0).max(first / 2.0);
    let tail = names
        .iter()
        .map(|n| f.widest(n, NAME))
        .chain(series.iter().map(|(_, v)| f.width(&d.written(*v.last().unwrap()), LABEL)))
        .fold(0.0, f64::max)
        + 76.0;
    let tail = tail.max(first / 2.0);
    let intervals = (axes.len() - 1) as f64;
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, gutter + ((first + 32.0) * intervals).max(800.0) + tail);
    let rows: Vec<_> = names.iter().map(|n| n.len() as f64 * NAME.line_height + 48.0).collect();
    let height = rows.iter().sum::<f64>().max(432.0);
    let area = Rect::new(MARGIN + gutter, top + 14.0, width - 2.0 * MARGIN - gutter - tail, height);
    scale.grid(&mut c, area);
    let x = |i: usize| area.x + area.width * i as f64 / intervals;
    let y = |v| area.bottom() - area.height * scale.fraction(v);
    let mut bottom = area.bottom();
    for (i, l) in labels.iter().enumerate() {
        bottom = bottom.max(c.lines(l, Point::new(x(i), area.bottom() + 40.0), LABEL, &t.secondary, Anchor::Middle));
    }

    // Pack the end labels in two passes so ties cannot push text outside the plot.
    let mut order: Vec<_> = (0..series.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(series[i].1.last().unwrap()));
    let mut at = vec![0.0; series.len()];
    let mut limit = area.y;
    for &i in &order {
        at[i] = y(*series[i].1.last().unwrap()).max(limit + rows[i] / 2.0);
        limit = at[i] + rows[i] / 2.0;
    }
    limit = area.bottom();
    for &i in order.iter().rev() {
        at[i] = at[i].min(limit - rows[i] / 2.0);
        limit = at[i] - rows[i] / 2.0;
    }
    order.sort_by_key(|&i| (d.nodes[series[i].0].highlighted, i));
    let mut markers = Vec::new();
    for (rank, i) in order.into_iter().enumerate() {
        let (id, values) = &series[i];
        let node = &d.nodes[*id];
        let ink = if node.highlighted {
            &t.accent
        } else if rank % 2 == 0 {
            &t.ink
        } else {
            &t.secondary
        };
        let points: Vec<_> = values.iter().enumerate().map(|(j, &v)| Point::new(x(j), y(v))).collect();
        let data = points.iter().map(|p| format!("{} {}", num(p.x), num(p.y))).collect::<Vec<_>>().join("L");
        let path = format!("M{data}");
        let marked = node.highlighted || series.len() == 1;
        if marked {
            c.veil(&format!("{path}V{}H{}Z", num(area.bottom()), num(area.x)), (ink, 0.07), None, &node.title);
        }
        let last = points.last().unwrap();
        let lead = format!("M{} {}l44 {}h16", num(last.x), num(last.y), num(at[i] - last.y));
        for (p, w) in [(&path, if marked { 5.0 } else { 3.5 }), (&lead, 2.0)] {
            if marked || rank == 0 {
                c.path(p, "none", Some((ink, w)));
            } else {
                c.dashes(p, ink, w, [(12.0, 7.0), (2.0, 7.0), (24.0, 7.0), (6.0, 5.0)][rank - 1]);
            }
        }
        markers.push((points, ink, marked));
        let left = area.right() + 76.0;
        let next = c.lines(&names[i], Point::new(left, at[i] - rows[i] / 2.0 + 32.0), NAME, ink, Anchor::Start);
        c.text(&d.written(*values.last().unwrap()), Point::new(left, next), LABEL, ink, Anchor::Start);
    }
    // Put every marker above every line and fill. Points that touch share their tooltip.
    for (points, ink, marked) in markers {
        for (j, p) in points.into_iter().enumerate() {
            let names = series
                .iter()
                .filter(|(_, v)| (y(v[j]) - p.y).abs() <= 16.0)
                .map(|(id, v)| format!("{}: {}", d.nodes[*id].title, d.written(v[j])))
                .collect::<Vec<_>>();
            let title = format!("{} · {}", d.nodes[axes[j]].title, names.join(" · "));
            let size = if marked { 16.0 } else { 9.0 };
            c.explained(Some(&title), |c| {
                c.ellipse(Rect::centered(p, size, size), ink);
                if marked {
                    c.ellipse(Rect::centered(p, 7.0, 7.0), &t.canvas);
                }
            });
        }
    }
    Ok(c.finish(d, Size { width, height: bottom + MARGIN - 16.0 }))
}
