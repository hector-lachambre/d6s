//! A rectangular table on one continuous colour scale.
use super::{Kind, series};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::Diagram;
use crate::svg::{Anchor, Canvas, MARGIN};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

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
            let table = &b.diagram.table;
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

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let series::Table { axes, series } = &d.table;
    let cols: Vec<_> = axes.iter().map(|&id| f.wrap(&d.nodes[id].title, LABEL, 128.0)).collect();
    let rows: Vec<_> = series.iter().map(|(id, _)| f.wrap(&d.nodes[*id].title, NAME, 220.0)).collect();
    let maximum = series.iter().flat_map(|(_, v)| v).max().copied().unwrap();
    let labels: Vec<Vec<_>> =
        series.iter().map(|(_, v)| v.iter().map(|q| q.write(d.language.words())).collect()).collect();
    let gutter = rows.iter().map(|r| f.widest(r, NAME)).fold(0.0, f64::max) + 28.0;
    let col_width =
        cols.iter().map(|c| f.widest(c, LABEL)).chain(labels.iter().map(|l| f.widest(l, NAME))).fold(80.0, f64::max)
            + 32.0;
    let header = cols.iter().map(Vec::len).max().unwrap() as f64 * LABEL.line_height + 16.0;
    let unit = d.unit.as_deref().unwrap_or("");
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(
        d,
        (gutter + col_width * axes.len() as f64)
            .max(920.0)
            .max(f.width(unit, LABEL) + f.width(&maximum.write(d.language.words()), LABEL) + 320.0),
    );
    let left = MARGIN + gutter;
    let step = (width - left - MARGIN) / axes.len() as f64;
    let x = |i: usize| left + i as f64 * step;
    let mut y = top + header;
    for (i, col) in cols.iter().enumerate() {
        c.lines(
            col,
            Point::new(x(i) + step / 2.0, y - 18.0 - (col.len() - 1) as f64 * LABEL.line_height),
            LABEL,
            &t.secondary,
            Anchor::Middle,
        );
    }
    for (j, (_, values)) in series.iter().enumerate() {
        let h = (rows[j].len() as f64 * NAME.line_height + 32.0).max(76.0);
        let middle = y + h / 2.0;
        c.lines(
            &rows[j],
            Point::new(left - 28.0, middle + 8.0 - (rows[j].len() - 1) as f64 * 14.0),
            NAME,
            &t.ink,
            Anchor::End,
        );
        for (i, v) in values.iter().enumerate() {
            let ratio = if maximum.is_zero() { 0.0 } else { v.value() / maximum.value() };
            let (fill, ink) = t.heat(ratio);
            c.rect(Rect::new(x(i) + 3.0, y + 3.0, step - 6.0, h - 6.0), 4.0, &fill, None);
            c.text(&labels[j][i], Point::new(x(i) + step / 2.0, middle + 8.0), NAME, ink, Anchor::Middle);
        }
        y += h;
    }
    if maximum.is_zero() && !unit.is_empty() {
        c.text(unit, Point::new(MARGIN, y + 46.0), LABEL, &t.secondary, Anchor::Start);
    }
    if !maximum.is_zero() {
        let label = d.written(maximum);
        let end = width - MARGIN;
        let start = end - f.width(&label, LABEL) - 208.0;
        for i in 0..12 {
            c.rect(Rect::new(start + i as f64 * 16.0, y + 32.0, 15.0, 16.0), 1.0, &t.heat(i as f64 / 11.0).0, None);
        }
        c.text("0", Point::new(start - 16.0, y + 46.0), LABEL, &t.secondary, Anchor::End);
        c.text(&label, Point::new(end, y + 46.0), LABEL, &t.secondary, Anchor::End);
    }
    if !maximum.is_zero() || !unit.is_empty() {
        y += 50.0;
    }
    Ok(c.finish(d, Size { width, height: y + MARGIN }))
}
