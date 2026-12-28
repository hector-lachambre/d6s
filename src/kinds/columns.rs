//! Draw ordinary layers as columns and cross-cutting layers as full-width rows.
use super::{View, caption::Caption};
use crate::diagnostic::Result;
use crate::geometry::{Point, Rect, Size};
use crate::model::Diagram;
use crate::svg::{Anchor, Canvas, MARGIN, num};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

pub static VIEW: View =
    View { aliases: &["high-level"], ..View::new("columns", include_str!("../../docs/views/columns.md"), render) };

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let labels: Vec<_> = d.nodes.iter().map(|n| Caption::new(n, f, 180.0)).collect();
    let mut parts = vec![Vec::new(); d.groups.len()];
    for (id, node) in d.nodes.iter().enumerate() {
        parts[node.parent.unwrap()].push(id);
    }
    let (columns, across): (Vec<_>, Vec<_>) = (0..d.groups.len()).partition(|&id| d.groups[id].frame.is_none());
    let titles: Vec<_> =
        d.groups.iter().map(|g| g.number.map_or_else(|| g.title.clone(), |n| format!("{n}. {}", g.title))).collect();
    let descriptions: Vec<_> =
        d.groups.iter().map(|g| f.wrap(g.description.as_deref().unwrap_or(""), LABEL, 204.0)).collect();
    let title_width = |i: usize| f.width(&titles[i], NAME).max(f.widest(&descriptions[i], LABEL));
    let title_h = |i: usize| 68.0 + descriptions[i].len() as f64 * LABEL.line_height;
    let col_h = columns.iter().map(|&i| title_h(i)).fold(0.0, f64::max);
    let pitch = columns
        .iter()
        .map(|&i| (title_width(i) + 66.0).max(parts[i].iter().map(|&id| labels[id].width + 52.0).fold(204.0, f64::max)))
        .fold(0.0, f64::max);
    let shared = across
        .iter()
        .map(|&i| title_width(i) + 60.0 + parts[i].iter().map(|&id| labels[id].width + 54.0).sum::<f64>())
        .fold(0.0, f64::max);
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, (pitch * columns.len() as f64).max(shared));
    let content = width - 2.0 * MARGIN;
    let pitch = content / columns.len() as f64;
    let block_h = |i: usize| parts[i].iter().map(|&id| labels[id].height + 58.0).sum::<f64>();
    let body = columns.iter().map(|&i| block_h(i)).fold(0.0, f64::max);
    let title = |c: &mut Canvas, i: usize, p: Point| {
        let active = d.groups[i].highlighted;
        let baseline = p.y + 7.0 - descriptions[i].len() as f64 * LABEL.line_height / 2.0;
        c.text(&titles[i], Point::new(p.x, baseline), NAME, if active { &t.on_accent } else { &t.ink }, Anchor::Middle);
        c.lines(
            &descriptions[i],
            Point::new(p.x, baseline + 30.0),
            LABEL,
            if active { &t.on_accent_secondary } else { &t.secondary },
            Anchor::Middle,
        );
    };
    let card = |c: &mut Canvas, id: usize, area: Rect| {
        let active = d.nodes[id].highlighted;
        c.rect(area, 10.0, if active { &t.accent } else { &t.surface }, Some((&t.outline, 1.5)));
        labels[id].draw(c, area.center(), active);
    };
    for (j, &i) in columns.iter().enumerate() {
        let x = MARGIN + j as f64 * pitch;
        let w = num(pitch - 28.0);
        let h = num(col_h / 2.0);
        let path = format!("M{} {}h{w}l18 {h}-18 {h}h-{w}l18-{h}Z", num(x), num(top));
        c.path(&path, if d.groups[i].highlighted { &t.accent } else { &t.shape }, None);
        title(&mut c, i, Point::new(x + pitch / 2.0, top + col_h / 2.0));
        let mut y = top + col_h + 22.0 + (body - block_h(i)) / 2.0;
        for &id in &parts[i] {
            let h = labels[id].height + 42.0;
            card(&mut c, id, Rect::new(x + 8.0, y, pitch - 16.0, h));
            y += h + 16.0;
        }
    }
    let mut y = top + col_h + body + 22.0;
    for i in across {
        let h = parts[i].iter().map(|&id| labels[id].height + 68.0).fold(title_h(i), f64::max);
        c.rect(
            Rect::new(MARGIN, y, content, h),
            12.0,
            if d.groups[i].highlighted { &t.accent } else { t.group(0) },
            None,
        );
        let gutter = title_width(i) + 48.0;
        title(&mut c, i, Point::new(MARGIN + gutter / 2.0, y + h / 2.0));
        let free = content - gutter - 12.0 - parts[i].iter().map(|&id| labels[id].width).sum::<f64>();
        let mut left = MARGIN + gutter;
        for &id in &parts[i] {
            let w = labels[id].width + free / parts[i].len() as f64;
            card(&mut c, id, Rect::new(left + 6.0, y + 14.0, w - 12.0, h - 28.0));
            left += w;
        }
        y += h + 16.0;
    }
    Ok(c.finish(d, Size { width, height: y + MARGIN - 16.0 }))
}
