//! Measure subtrees from the leaves up, then draw the parent's frame before the children.
use crate::diagnostic::Result;
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Canvas, MARGIN};
use crate::drawing::text::Fonts;
use crate::drawing::theme::Theme;
use crate::kinds::View;
use crate::kinds::shared::caption::Caption;
use crate::kinds::shared::nesting::Nesting;
use crate::model::{Diagram, NodeId};

pub static VIEW: View = View::new("nested", include_str!("../../../docs/views/nested.md"), render);

const TEXT_LIMIT: f64 = 320.0;
const NARROWEST: f64 = 204.0;
const INSET: f64 = 26.0;
const GAP: f64 = 16.0;
/// Children wider than this together are under each other.
const WIDEST_ROW: f64 = 1280.0;

/// The size of an element with everything it holds.
#[derive(Clone, Copy, Default)]
struct Measure {
    size: Size,
    is_stacked: bool,
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let tree = Nesting::new(&diagram.nodes);
    let captions = Caption::all(diagram, fonts, TEXT_LIMIT);
    let measures = measures(&tree, &captions);
    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, measures[0].size.width);
    // A parent comes before its children, which its frame would cover otherwise.
    let mut areas = vec![Rect::default(); captions.len()];
    areas[0] = Rect::new(MARGIN, top, width - 2.0 * MARGIN, measures[0].size.height);
    for (id, children) in tree.children.iter().enumerate() {
        let (area, caption) = (areas[id], &captions[id]);
        let highlighted = diagram.nodes[id].highlighted;
        let (fill, outline) = if highlighted {
            (theme.accent.as_str(), &theme.accent)
        } else if children.is_empty() {
            (theme.surface.as_str(), &theme.outline)
        } else {
            (theme.group(tree.depths[id] % 2), &theme.outline)
        };
        canvas.rect(area, 14.0, fill, Some((outline, 1.8)));
        let center = Point::new(area.x + INSET + caption.width / 2.0, area.y + INSET + caption.height / 2.0);
        caption.draw(&mut canvas, center, highlighted);
        let top = area.y + 2.0 * INSET + caption.height;
        let room = Rect::new(area.x + INSET, top, area.width - 2.0 * INSET, area.bottom() - top);
        place(children, &measures, measures[id].is_stacked, room, &mut areas);
    }
    Ok(canvas.finish(diagram, Size { width, height: areas[0].bottom() + MARGIN }))
}

/// Measures the elements from the last one to the first, since a child comes after its parent.
fn measures(tree: &Nesting, captions: &[Caption]) -> Vec<Measure> {
    let mut measures = vec![Measure::default(); captions.len()];
    for (id, children) in tree.children.iter().enumerate().rev() {
        let caption = &captions[id];
        let mut size =
            Size { width: (caption.width + 2.0 * INSET).max(NARROWEST), height: caption.height + 2.0 * INSET };
        let sizes = || children.iter().map(|&child| measures[child].size);
        let gaps = children.len().saturating_sub(1) as f64 * GAP;
        let across = sizes().map(|size| size.width).sum::<f64>() + gaps;
        let is_stacked = across > WIDEST_ROW;
        if !children.is_empty() {
            let (width, height) = if is_stacked {
                (
                    sizes().map(|size| size.width).fold(0.0, f64::max),
                    sizes().map(|size| size.height).sum::<f64>() + gaps,
                )
            } else {
                (across, sizes().map(|size| size.height).fold(0.0, f64::max))
            };
            size.width = size.width.max(width + 2.0 * INSET);
            size.height += height + INSET;
        }
        measures[id] = Measure { size, is_stacked };
    }
    measures
}

/// Places the children in the room of their parent: under each other over its width, or in a row that shares what is left.
fn place(children: &[NodeId], measures: &[Measure], is_stacked: bool, room: Rect, areas: &mut [Rect]) {
    let taken = children.iter().map(|&child| measures[child].size.width + GAP).sum::<f64>();
    let share = (room.width + GAP - taken) / children.len() as f64;
    let (mut x, mut y) = (room.x, room.y);
    for &child in children {
        let Size { width, height } = measures[child].size;
        let width = if is_stacked { room.width } else { width + share };
        areas[child] = Rect::new(x, y, width, height);
        if is_stacked {
            y += height + GAP;
        } else {
            x += width + GAP;
        }
    }
}
