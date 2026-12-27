//! Allocate a contiguous interval to each reporting subtree.
use super::{View, caption::Caption, nesting::Nesting};
use crate::diagnostic::Result;
use crate::geometry::{Point, Rect, Size};
use crate::model::Diagram;
use crate::svg::{Canvas, MARGIN};
use crate::text::Fonts;
use crate::theme::Theme;
pub static VIEW: View = View::new("org-chart", include_str!("../../docs/views/org-chart.md"), render);

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let tree = Nesting::new(&d.nodes);
    let labels: Vec<_> = d.nodes.iter().map(|n| Caption::new(n, f, 218.0)).collect();
    let card = labels.iter().map(|l| l.width).fold(160.0, f64::max) + 44.0;
    let h = labels.iter().map(|l| l.height).fold(40.0, f64::max) + 44.0;
    let gap = |children: &[usize]| if children.iter().all(|&id| tree.children[id].is_empty()) { 20.0 } else { 58.0 };
    let mut sizes = vec![card; d.nodes.len()];
    for (i, children) in tree.children.iter().enumerate().rev() {
        if !children.is_empty() {
            sizes[i] = children.iter().map(|&j| sizes[j]).sum::<f64>() + gap(children) * (children.len() - 1) as f64;
        }
    }
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, sizes[0]);
    let mut x = vec![width / 2.0; d.nodes.len()];
    for (i, children) in tree.children.iter().enumerate() {
        let y = top + tree.depths[i] as f64 * (h + 78.0);
        let mut left = x[i] - sizes[i] / 2.0;
        let bus = y + h + 39.0;
        if let (Some(&first), Some(&last)) = (children.first(), children.last()) {
            c.gap(Point::new(x[i], y + h), Point::new(x[i], bus), &t.link, 2.4);
            for &j in children {
                x[j] = left + sizes[j] / 2.0;
                left += sizes[j] + gap(children);
                c.gap(Point::new(x[j], bus), Point::new(x[j], bus + 39.0), &t.link, 2.4);
            }
            if first != last {
                c.gap(Point::new(x[first] - 1.2, bus), Point::new(x[last] + 1.2, bus), &t.link, 2.4);
            }
        }
        let node = &d.nodes[i];
        let area = Rect::new(x[i] - card / 2.0, y, card, h);
        let fill = if node.highlighted {
            &t.accent
        } else if children.is_empty() {
            &t.surface
        } else {
            &t.shape
        };
        c.rect(area, 10.0, fill, Some((&t.outline, 1.6)));
        labels[i].draw(&mut c, area.center(), node.highlighted);
    }
    Ok(c.finish(d, Size { width, height: top + (h + 78.0) * tree.levels() as f64 - 78.0 + MARGIN }))
}
