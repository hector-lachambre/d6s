//! Measure subtrees from the leaves up, then draw the parent's frame before the children.
use super::{View, caption::Caption, nesting::Nesting};
use crate::diagnostic::Result;
use crate::geometry::{Point, Rect, Size};
use crate::model::Diagram;
use crate::svg::{Canvas, MARGIN};
use crate::text::Fonts;
use crate::theme::Theme;

pub static VIEW: View = View::new("nested", include_str!("../../docs/views/nested.md"), render);

const INSET: f64 = 26.0;
const GAP: f64 = 16.0;

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let tree = Nesting::new(&d.nodes);
    let labels: Vec<_> = d.nodes.iter().map(|n| Caption::new(n, f, 320.0)).collect();
    let mut places = vec![Rect::new(0.0, 0.0, 0.0, 0.0); labels.len()];
    let mut stacked = vec![false; labels.len()];
    for (i, children) in tree.children.iter().enumerate().rev() {
        let mut w = (labels[i].width + 2.0 * INSET).max(204.0);
        let mut h = labels[i].height + 2.0 * INSET;
        if !children.is_empty() {
            let gaps = (children.len() - 1) as f64 * GAP;
            let across = children.iter().map(|&id| places[id].width).sum::<f64>() + gaps;
            stacked[i] = across > 1280.0;
            let (inner, depth) = if stacked[i] {
                (
                    children.iter().map(|&id| places[id].width).fold(0.0, f64::max),
                    children.iter().map(|&id| places[id].height).sum::<f64>() + gaps,
                )
            } else {
                (across, children.iter().map(|&id| places[id].height).fold(0.0, f64::max))
            };
            w = w.max(inner + 2.0 * INSET);
            h += depth + INSET;
        }
        places[i].width = w;
        places[i].height = h;
    }
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, places[0].width);
    places[0].x = MARGIN;
    places[0].y = top;
    places[0].width = width - 2.0 * MARGIN;
    for (i, children) in tree.children.iter().enumerate() {
        let area = places[i];
        let active = d.nodes[i].highlighted;
        let fill = if active {
            t.accent.as_str()
        } else if children.is_empty() {
            &t.surface
        } else {
            t.group(tree.depths[i] % 2)
        };
        let pen = if active { &t.accent } else { &t.outline };
        c.rect(area, 14.0, fill, Some((pen, 1.8)));
        let caption = Point::new(area.x + INSET + labels[i].width / 2.0, area.y + INSET + labels[i].height / 2.0);
        labels[i].draw(&mut c, caption, active);
        if children.is_empty() {
            continue;
        }
        let mut x = area.x + INSET;
        let mut y = area.y + 2.0 * INSET + labels[i].height;
        let extra = (area.width - 2.0 * INSET + GAP - children.iter().map(|&id| places[id].width + GAP).sum::<f64>())
            / children.len() as f64;
        for &id in children {
            let child = &mut places[id];
            child.x = x;
            child.y = y;
            if stacked[i] {
                child.width = area.width - 2.0 * INSET;
                y += child.height + GAP;
            } else {
                child.width += extra;
                x += child.width + GAP;
            }
        }
    }
    Ok(c.finish(d, Size { width, height: places[0].bottom() + MARGIN }))
}
