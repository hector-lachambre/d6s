//! Processing stages with an aligned row for each shared capability.
use super::{Kind, boards};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::Diagram;
use crate::svg::{Anchor, Canvas, MARGIN, num};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

pub static KIND: Kind = Kind {
    name: "layers",
    help: "Platform stages and shared capabilities across the stack",
    page: include_str!("../../docs/views/high-level.md"),
    grammar: Grammar {
        options: &[super::layers::VIEW, SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[
            own("stage", "stage source { ... }", "One stage in the platform", &[], |b, s| {
                boards::column(b, s, "stage", &["component"], &[])
            }),
            own(
                "component",
                "component storage [icon: store]",
                "A component in one stage",
                &[HIGHLIGHT, ICON, DESCRIPTION],
                |b, s| boards::record(b, s, "component", &[]),
            ),
            own(
                "capability",
                "capability security [icon: shield]",
                "A capability used across stages",
                &[ICON, DESCRIPTION],
                |b, s| boards::record(b, s, "capability", &[]),
            ),
        ]],
        link: None,
        finish: |b| {
            boards::validate(b, "stage", "component")?;
            for stage in boards::named(&b.diagram, "stage") {
                if boards::children(&b.diagram, stage).next().is_none() {
                    return Err(Diagnostic::at(b.diagram.nodes[stage.id].span, "a stage needs a component")
                        .help("declare a component inside the stage"));
                }
            }
            Ok(())
        },
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};
fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let stages = boards::named(d, "stage");
    let shared = boards::named(d, "capability");
    let mut col = 150.0_f64;
    let mut minimum = 0.0_f64;
    let mut label = 0.0_f64;
    let mut count = 0;
    for r in &d.records {
        let n = &d.nodes[r.id];
        let name = f.width(&n.title, NAME);
        let desc = f.width(n.description.as_deref().unwrap_or(""), LABEL);
        if r.word == "capability" {
            minimum = minimum.max(desc);
            label = label.max(name);
        } else {
            col = col.max(name).max(desc);
        }
        if r.word == "stage" {
            count = count.max(boards::children(d, r).count());
        }
    }
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, ((col + 54.0) * stages.len() as f64).max(minimum + label + 156.0));
    let pitch = (width - 2.0 * MARGIN) / stages.len() as f64;
    for (i, r) in stages.iter().enumerate() {
        let x = MARGIN + i as f64 * pitch;
        let p = num(pitch - 26.0);
        let data = format!("M{} {}h{p}l18 31-18 31h-{p}l18-31Z", num(x), num(top));
        c.path(&data, &t.shape, None);
        let center = x + pitch / 2.0;
        c.text(&d.nodes[r.id].title, Point::new(center, top + 39.0), NAME, &t.ink, Anchor::Middle);
        let items: Vec<_> = boards::children(d, r).collect();
        let start = top + 86.0 + (count - items.len()) as f64 * 70.0;
        for (j, m) in items.iter().enumerate() {
            let n = &d.nodes[m.id];
            let y = start + j as f64 * 140.0 + 62.0;
            let (bg, ink, sub) = if n.highlighted {
                (&t.accent, &t.on_accent, &t.on_accent_secondary)
            } else {
                (&t.surface, &t.ink, &t.secondary)
            };
            c.rect(Rect::centered(Point::new(center, y), pitch - 16.0, 124.0), 11.0, bg, Some((&t.outline, 1.6)));
            let shift = if n.description.is_some() { 14.0 } else { 0.0 };
            let mut baseline = y + 8.0 - shift;
            if let Some(icon) = &n.icon {
                c.icon(icon, Point::new(center, y - 20.0 - shift), 34.0, ink);
                baseline += 24.0;
            }
            c.text(&n.title, Point::new(center, baseline), NAME, ink, Anchor::Middle);
            if let Some(s) = &n.description {
                c.text(s, Point::new(center, baseline + 28.0), LABEL, sub, Anchor::Middle);
            }
        }
    }
    let mut y = top + 100.0 + count as f64 * 140.0;
    for r in shared {
        let n = &d.nodes[r.id];
        c.rect(Rect::new(MARGIN, y, width - 2.0 * MARGIN, 70.0), 8.0, t.group(0), None);
        if let Some(icon) = &n.icon {
            c.icon(icon, Point::new(MARGIN + 36.0, y + 35.0), 30.0, &t.symbol);
        }
        c.text(&n.title, Point::new(MARGIN + 70.0, y + 43.0), NAME, &t.ink, Anchor::Start);
        if let Some(detail) = &n.description {
            c.text(detail, Point::new(MARGIN + label + 112.0, y + 41.0), LABEL, &t.secondary, Anchor::Start);
        }
        y += 80.0;
    }
    Ok(c.finish(d, Size { width, height: y + MARGIN - 10.0 }))
}
