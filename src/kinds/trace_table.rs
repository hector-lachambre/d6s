//! A table with a column per stage, retaining the identifiers and gaps of each trace.
use super::{View, boards, traceability};
use crate::diagnostic::Result;
use crate::geometry::{Point, Rect, Size};
use crate::model::Diagram;
use crate::svg::{Anchor, Canvas, MARGIN};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

pub static VIEW: View = View::new("table", include_str!("../../docs/views/table.md"), render);

impl traceability::Path {
    fn with_trace(&self) -> impl Iterator<Item = Option<usize>> + '_ {
        std::iter::once(Some(self.id)).chain(self.cells.iter().copied())
    }
}

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let words = d.language.words();
    let stages = boards::named(d, "stage");
    let paths = traceability::paths(d)?;
    let heads: Vec<_> =
        std::iter::once(words.trace_label).chain(stages.iter().map(|s| d.nodes[s.id].title.as_str())).collect();
    let labels: Vec<_> = d.nodes.iter().map(|n| f.wrap(&n.title, LABEL, 212.0)).collect();
    let mut widths: Vec<_> =
        heads.iter().map(|s| f.width(s, NAME).max(f.width(words.missing, LABEL) + 20.0).max(130.0)).collect();
    for p in &paths {
        for (i, cell) in p.with_trace().enumerate() {
            if let Some(id) = cell {
                widths[i] = widths[i].max(f.width(&d.nodes[id].name, NAME)).max(f.widest(&labels[id], LABEL));
            }
        }
    }
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, widths.iter().sum::<f64>() + 44.0 * heads.len() as f64);
    let extra = (width - 2.0 * MARGIN - widths.iter().sum::<f64>()) / heads.len() as f64;
    let offsets: Vec<_> = widths
        .iter()
        .scan(MARGIN + extra / 2.0, |x, w| {
            let at = *x;
            *x += w + extra;
            Some(at)
        })
        .collect();
    c.rect(Rect::new(MARGIN, top, width - 2.0 * MARGIN, 66.0), 9.0, &t.shape, None);
    for (x, title) in offsets.iter().zip(heads) {
        c.text(title, Point::new(*x, top + 41.0), NAME, &t.ink, Anchor::Start);
    }
    let mut y = top + 66.0;
    for (j, path) in paths.iter().enumerate() {
        let h = path.with_trace().flatten().map(|id| labels[id].len()).max().unwrap() as f64 * LABEL.line_height + 78.0;
        if j > 0 {
            c.gap(Point::new(MARGIN, y), Point::new(width - MARGIN, y), &t.frame, 1.5);
        }
        if d.nodes[path.id].highlighted {
            c.rect(Rect::new(MARGIN, y + 5.0, 5.0, h - 10.0), 2.5, &t.accent, None);
        }
        for (i, cell) in path.with_trace().enumerate() {
            let x = offsets[i];
            if let Some(id) = cell {
                c.text(
                    &d.nodes[id].name,
                    Point::new(x, y + 39.0),
                    NAME,
                    if i == 0 { &t.accent } else { &t.ink },
                    Anchor::Start,
                );
                c.lines(&labels[id], Point::new(x, y + 69.0), LABEL, &t.secondary, Anchor::Start);
            } else {
                c.rect(
                    Rect::new(x - 10.0, y + h / 2.0 - 20.0, f.width(words.missing, LABEL) + 20.0, 40.0),
                    7.0,
                    t.group(0),
                    Some((&t.frame, 1.5)),
                );
                c.text(words.missing, Point::new(x, y + h / 2.0 + 6.0), LABEL, &t.secondary, Anchor::Start);
            }
        }
        y += h;
    }
    Ok(c.finish(d, Size { width, height: y + MARGIN - 12.0 }))
}
