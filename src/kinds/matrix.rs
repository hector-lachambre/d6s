//! Free-form labels in a row by column matrix. Each directed link supplies one cell.
use super::{Kind, View, boards};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::{Diagram, Edge, Endpoint};
use crate::source::Choice;
use crate::svg::{Anchor, Canvas, MARGIN};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;
use std::collections::BTreeMap;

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
        link: Some((crate::parser::link, &[ICON])),
        finish: |b| {
            for axis in ["row", "column"] {
                if boards::named(&b.diagram, axis).is_empty() {
                    return Err(Diagnostic::at(b.header, format!("a matrix needs a {axis}"))
                        .help("declare both axes before assigning cells"));
                }
            }
            Ok(())
        },
        check: |d| assignments(d).map(|_| ()),
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

static BADGES: View = View::new("badges", include_str!("../../docs/views/badges.md"), |d, t, f| draw(d, t, f, true));

fn assignments(d: &Diagram) -> Result<BTreeMap<(usize, usize), &Edge>> {
    let mut cells = BTreeMap::new();
    for edge in d.edges() {
        let (Endpoint::Node(row), Endpoint::Node(col)) = (edge.from, edge.to) else { unreachable!() };
        if d.records[row].word != "row" || d.records[col].word != "column" || edge.both_ways {
            return Err(Diagnostic::at(edge.span, "a cell connects a row to a column")
                .help("write `tests -> release \"Owner\"`"));
        }
        if edge.dashed {
            return Err(Diagnostic::at(edge.span, "assignments require a solid arrow").help("replace `..>` with `->`"));
        }
        if edge.label.as_ref().is_none_or(|s| s.trim().is_empty()) && edge.icon.is_none() {
            return Err(Diagnostic::at(edge.span, "a cell needs a label or an icon")
                .help("add a label in quotes or an option such as `[icon: check]`"));
        }
        if cells.insert((row, col), edge).is_some() {
            return Err(Diagnostic::at(edge.span, "duplicate assignment").help("write one value for this pair"));
        }
    }
    Ok(cells)
}

struct Label<'a> {
    icon: Option<&'a str>,
    lines: Vec<String>,
    width: f64,
    height: f64,
    style: crate::text::Style,
}

impl<'a> Label<'a> {
    fn new(f: &Fonts, title: &str, icon: Option<&'a str>, style: crate::text::Style, limit: f64) -> Self {
        let lines = f.wrap(title, style, limit);
        let mut width = f.widest(&lines, style);
        let mut height = lines.len() as f64 * style.line_height;
        if icon.is_some() {
            width += if lines.is_empty() { 24.0 } else { 34.0 };
            height = height.max(24.0);
        }
        Self { icon, lines, width, height, style }
    }

    fn draw(&self, c: &mut Canvas, left: f64, mid: f64, ink: &str) {
        let mut x = left;
        if let Some(icon) = self.icon {
            c.icon(icon, Point::new(x + 12.0, mid), 24.0, ink);
            x += 34.0;
        }
        let baseline = mid + self.style.line_height * (0.77 - self.lines.len() as f64 / 2.0);
        c.lines(&self.lines, Point::new(x, baseline), self.style, ink, Anchor::Start);
    }
}

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    draw(d, t, f, false)
}

fn draw(d: &Diagram, t: &Theme, f: &Fonts, badges: bool) -> Result<String> {
    let rows = boards::named(d, "row");
    let cols = boards::named(d, "column");
    let heading = |r: &&boards::Record, limit| {
        let node = &d.nodes[r.id];
        Label::new(f, &node.title, node.icon.as_deref(), NAME, limit)
    };
    let heads: Vec<_> = cols.iter().map(|r| heading(r, 162.0)).collect();
    let names: Vec<_> = rows.iter().map(|r| heading(r, 218.0)).collect();
    let labels: BTreeMap<_, _> = assignments(d)?
        .into_iter()
        .map(|(key, e)| (key, Label::new(f, e.label.as_deref().unwrap_or(""), e.icon.as_deref(), LABEL, 168.0)))
        .collect();
    let gutter = names.iter().map(|l| l.width).fold(140.0, f64::max) + 40.0;
    let col = heads.iter().chain(labels.values()).map(|l| l.width).fold(114.0, f64::max) + 52.0;
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, gutter + col * cols.len() as f64);
    let step = (width - 2.0 * MARGIN - gutter) / cols.len() as f64;
    let x = |i: usize| MARGIN + gutter + step * (i as f64 + 0.5);
    let head_h = heads.iter().map(|l| l.height).fold(0.0, f64::max) + 34.0;
    let mut y = top + head_h;
    for (j, name) in heads.iter().enumerate() {
        let active = d.nodes[cols[j].id].highlighted;
        let ink = if active { &t.accent } else { &t.ink };
        name.draw(&mut c, x(j) - name.width / 2.0, top + head_h / 2.0, ink);
        if active {
            c.gap(Point::new(x(j) - step / 2.0 + 4.0, y - 4.0), Point::new(x(j) + step / 2.0 - 4.0, y - 4.0), ink, 3.0);
        }
    }
    for (i, row) in rows.iter().enumerate() {
        let name = &names[i];
        let h =
            cols.iter().filter_map(|col| labels.get(&(row.id, col.id))).map(|l| l.height).fold(name.height, f64::max)
                + 42.0;
        let mid = y + h / 2.0;
        if badges {
            c.gap(Point::new(MARGIN, y), Point::new(width - MARGIN, y), &t.frame, 1.4);
        }
        name.draw(&mut c, MARGIN, mid, &t.ink);
        for (j, col) in cols.iter().enumerate() {
            let center = Point::new(x(j), mid);
            let area = Rect::centered(center, step - 8.0, h - 8.0);
            if let Some(label) = labels.get(&(row.id, col.id)) {
                let (bg, ink) =
                    if d.nodes[col.id].highlighted { (&t.accent, &t.on_accent) } else { (&t.shape, &t.ink) };
                if badges {
                    c.rect(Rect::centered(center, label.width + 32.0, label.height + 18.0), 18.0, bg, None);
                } else {
                    c.rect(area, 7.0, bg, None);
                }
                label.draw(&mut c, x(j) - label.width / 2.0, mid, ink);
            } else {
                if !badges {
                    c.rect(area, 7.0, &t.canvas, Some((&t.frame, 1.4)));
                }
                c.gap(Point::new(x(j) - 9.0, mid), Point::new(x(j) + 9.0, mid), &t.secondary, 2.0);
            }
        }
        y += h;
    }
    Ok(c.finish(d, Size { width, height: y + MARGIN }))
}
