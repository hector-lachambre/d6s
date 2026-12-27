//! Equal stage columns, measured once for all rows, with notation-specific relationships.
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::model::Diagram;
use crate::parser::Builder;
use crate::svg::{Anchor, Canvas, Link, MARGIN, num};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Journey,
    Blueprint,
    Events,
}

pub fn validate(b: &mut Builder) -> Result<()> {
    if b.diagram.records.len() < 2 {
        return Err(
            Diagnostic::at(b.header, "write at least two stages").help("add a `stage` for each moment in the process")
        );
    }
    Ok(())
}

pub fn render(d: &Diagram, t: &Theme, f: &Fonts, layout: Layout) -> Result<String> {
    let w = d.language.words();
    let (keys, heads): (&[&str], &[&str]) = match layout {
        Layout::Journey => (&["action", "touchpoint"], &w.journey[1..]),
        Layout::Blueprint => (&["customer", "frontstage", "backstage", "support"], &w.service),
        Layout::Events => (&["command", "event", "view"], &w.event_model),
    };
    let stages = &d.records;
    let cols = stages.len();
    let labels: Vec<_> = stages.iter().map(|r| f.wrap(&d.nodes[r.id].title, NAME, 220.0)).collect();
    let mut col = labels.iter().map(|l| f.widest(l, NAME)).fold(172.0, f64::max);
    let mut rows = Vec::new();
    for (&key, &title) in keys.iter().zip(heads) {
        if stages.iter().all(|r| r.text(key).trim().is_empty()) {
            continue;
        }
        let cells: Vec<_> = stages.iter().map(|r| f.wrap(&r.text(key), LABEL, 188.0)).collect();
        for cell in &cells {
            col = col.max(f.widest(cell, LABEL));
        }
        rows.push((title, cells));
    }
    let extra = match layout {
        Layout::Journey => f.width(w.journey[0], NAME) + 32.0,
        Layout::Blueprint => f.width(w.visibility, LABEL),
        Layout::Events => 0.0,
    };
    let gutter = rows.iter().map(|(title, _)| f.width(title, NAME)).fold(extra, f64::max) + 28.0;
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, gutter + ((col + 56.0) * cols as f64).max(740.0));
    let pitch = (width - 2.0 * MARGIN - gutter) / cols as f64;
    let left = MARGIN + gutter;
    let x = |i: usize| left + (i as f64 + 0.5) * pitch;
    let selected = |i: usize| d.nodes[stages[i].id].highlighted;
    let height = labels.iter().map(Vec::len).max().unwrap() as f64 * NAME.line_height + 36.0;
    for (i, label) in labels.iter().enumerate() {
        let (bg, fg) = if selected(i) { (&t.accent, &t.on_accent) } else { (&t.shape, &t.ink) };
        c.rect(Rect::new(x(i) - pitch / 2.0 + 6.0, top, pitch - 12.0, height), 9.0, bg, None);
        c.lines(
            label,
            Point::new(x(i), top + height / 2.0 + 8.0 - (label.len() - 1) as f64 * NAME.line_height / 2.0),
            NAME,
            fg,
            Anchor::Middle,
        );
    }
    let mut y = top + height + 20.0;
    if layout == Layout::Journey {
        let at = |score: f64| y + 20.0 + (5.0 - score) * 38.0;
        c.text(w.journey[0], Point::new(MARGIN, at(3.0) + 8.0), NAME, &t.ink, Anchor::Start);
        for score in [1, 3, 5] {
            let level = at(score as f64);
            c.text(&score.to_string(), Point::new(left - 14.0, level + 6.0), LABEL, &t.secondary, Anchor::End);
            c.gap(Point::new(left + 6.0, level), Point::new(width - MARGIN - 6.0, level), &t.frame, 1.5);
        }
        let points: Vec<_> = stages
            .iter()
            .enumerate()
            .map(|(i, r)| Point::new(x(i), at(r.options.number("feeling").unwrap().0)))
            .collect();
        for (i, p) in points.iter().enumerate().filter(|(i, _)| selected(*i)) {
            c.dashes(&format!("M{} {}V{}", num(x(i)), num(y - 20.0), num(p.y)), &t.accent, 2.0, (5.0, 6.0));
        }
        let data = points.iter().map(|p| format!("{} {}", num(p.x), num(p.y))).collect::<Vec<_>>().join("L");
        c.path(&format!("M{data}"), "none", Some((&t.symbol, 4.0)));
        for (i, &p) in points.iter().enumerate() {
            let color = if selected(i) { &t.accent } else { &t.symbol };
            let size = if selected(i) { 29.0 } else { 21.0 };
            c.ellipse(Rect::centered(p, size, size), color);
            c.ellipse(Rect::centered(p, 9.0, 9.0), &t.canvas);
        }
        y += 212.0;
    }
    for (j, (title, cells)) in rows.iter().enumerate() {
        if layout == Layout::Blueprint && j == 2 {
            c.text(w.visibility, Point::new(MARGIN, y + 22.0), LABEL, &t.secondary, Anchor::Start);
            c.dashes(
                &format!("M{} {}H{}", num(left + 6.0), num(y + 16.0), num(width - MARGIN - 6.0)),
                &t.link,
                2.5,
                (12.0, 8.0),
            );
            y += 40.0;
        }
        let height = cells.iter().map(Vec::len).max().unwrap().max(1) as f64 * LABEL.line_height + 48.0;
        let middle = y + height / 2.0;
        c.text(title, Point::new(MARGIN, middle + 8.0), NAME, &t.ink, Anchor::Start);
        for (i, lines) in cells.iter().enumerate() {
            if lines.is_empty() {
                continue;
            }
            let inner = Rect::new(x(i) - pitch / 2.0 + 6.0, y, pitch - 12.0, height);
            match layout {
                Layout::Events => {
                    let bg = if j == 1 { &t.shape } else { &t.surface };
                    c.rect(inner, if j == 1 { (height / 2.0).min(36.0) } else { 8.0 }, bg, Some((&t.outline, 1.5)));
                    if j == 2 {
                        c.rect(Rect::new(inner.x + 6.0, inner.y + 6.0, 5.0, inner.height - 12.0), 2.5, &t.symbol, None);
                    }
                    if j > 0 {
                        c.link(&Link::angular(&[Point::new(x(i), y - 44.0), Point::new(x(i), y)], 0.0, false, false));
                    }
                }
                Layout::Blueprint if j >= 2 => c.rect(inner, 6.0, t.group(j - 1), None),
                _ => c.gap(Point::new(inner.x, y), Point::new(inner.right(), y), &t.frame, 1.5),
            }
            c.lines(
                lines,
                Point::new(x(i), middle + 6.0 - (lines.len() - 1) as f64 * LABEL.line_height / 2.0),
                LABEL,
                &t.ink,
                Anchor::Middle,
            );
        }
        y += height;
        if j + 1 < rows.len() {
            y += if layout == Layout::Events { 44.0 } else { 10.0 };
        }
    }
    Ok(c.finish(d, Size { width, height: y + MARGIN }))
}
