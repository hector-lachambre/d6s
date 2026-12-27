//! One storage cylinder per tier, with operational metadata aligned below it.
use super::{Kind, boards};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::Diagram;
use crate::source::Choice;
use crate::svg::{Anchor, Canvas, Link, MARGIN, num};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;
const FIELDS: [&str; 4] = ["tool", "format", "writer", "example"];
pub static KIND: Kind = Kind {
    name: "layers",
    help: "Data quality tiers with storage, format, ownership and example records",
    page: include_str!("../../docs/views/medallion.md"),
    grammar: Grammar {
        options: &[super::layers::VIEW, SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[own(
            "tier",
            "tier raw [storage: \"Raw\", tool: \"Import\", format: \"CSV\", writer: \"Ops\", example: \"Logs\"]",
            "A storage tier",
            &[
                Choice::text("storage", "Storage location"),
                Choice::text("tool", "Tool or job"),
                Choice::text("format", "File or table format"),
                Choice::text("writer", "Owner of writes"),
                Choice::text("example", "Example of the data at this stage"),
                HIGHLIGHT,
            ],
            |b, s| boards::record(b, s, "tier", &["storage", "tool", "format", "writer", "example"]),
        )]],
        link: None,
        finish: |b| {
            if (3..=6).contains(&b.diagram.records.len()) {
                Ok(())
            } else {
                Err(Diagnostic::at(b.header, "a medallion architecture needs three to six tiers")
                    .help("write tiers from raw to refined data"))
            }
        },
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};
fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let fields = d.language.words().tiers;
    let gutter = fields.iter().map(|s| f.width(s, NAME)).fold(0.0, f64::max) + 42.0;
    let mut col = 156.0_f64;
    for r in &d.records {
        col = col.max(f.width(&d.nodes[r.id].title, NAME)).max(f.width(&r.text("storage"), LABEL));
        for key in FIELDS {
            col = col.max(f.widest(&f.wrap(&r.text(key), LABEL, 202.0), LABEL));
        }
    }
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, gutter + (col + 96.0) * d.records.len() as f64);
    let pitch = (width - 2.0 * MARGIN - gutter) / d.records.len() as f64;
    let x = |i: usize| MARGIN + gutter + (i as f64 + 0.5) * pitch;
    let radius = (pitch - 60.0) / 2.0;
    for (i, r) in d.records.iter().enumerate() {
        let n = &d.nodes[r.id];
        let (bg, fg, pen) =
            if n.highlighted { (&t.accent, &t.on_accent, &t.accent) } else { (&t.shape, &t.ink, &t.outline) };
        let (left, right) = (x(i) - radius, x(i) + radius);
        let y = top + 16.0;
        let a = num(radius);
        c.path(
            &format!(
                "M{} {}a{a} 16 0 0 1 {} 0v110a{a} 16 0 0 1 -{} 0Z",
                num(left),
                num(y),
                num(2.0 * radius),
                num(2.0 * radius)
            ),
            bg,
            Some((pen, 1.8)),
        );
        c.path(
            &format!("M{} {}a{a} 16 0 0 0 {} 0", num(left), num(y), num(2.0 * radius)),
            "none",
            Some((if n.highlighted { fg } else { pen }, 1.6)),
        );
        c.text(&n.title, Point::new(x(i), y + 57.0), NAME, fg, Anchor::Middle);
        c.text(&r.text("storage"), Point::new(x(i), y + 87.0), LABEL, fg, Anchor::Middle);
        if i + 1 < d.records.len() {
            c.link(&Link::angular(
                &[Point::new(right, y + 56.0), Point::new(right + 60.0, y + 56.0)],
                0.0,
                false,
                false,
            ));
        }
    }
    let mut y = top + 176.0;
    for (key, caption) in FIELDS.iter().zip(fields) {
        let cells: Vec<_> = d.records.iter().map(|r| f.wrap(&r.text(key), LABEL, 202.0)).collect();
        let h = cells.iter().map(Vec::len).max().unwrap() as f64 * LABEL.line_height + 48.0;
        c.gap(Point::new(MARGIN, y), Point::new(width - MARGIN, y), &t.frame, 1.5);
        c.text(caption, Point::new(MARGIN, y + h / 2.0 + 8.0), NAME, &t.ink, Anchor::Start);
        for (i, l) in cells.iter().enumerate() {
            if d.nodes[d.records[i].id].highlighted {
                c.rect(Rect::new(x(i) - pitch / 2.0 + 12.0, y + 6.0, pitch - 24.0, h - 12.0), 7.0, t.group(0), None);
            }
            c.lines(
                l,
                Point::new(x(i), y + h / 2.0 + 6.0 - (l.len() - 1) as f64 * LABEL.line_height / 2.0),
                LABEL,
                &t.ink,
                Anchor::Middle,
            );
        }
        y += h;
    }
    Ok(c.finish(d, Size { width, height: y + MARGIN - 8.0 }))
}
