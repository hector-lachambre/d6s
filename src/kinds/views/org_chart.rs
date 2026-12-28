//! Allocate a contiguous interval to each reporting subtree.
use crate::diagnostic::Result;
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Canvas, MARGIN};
use crate::drawing::text::Fonts;
use crate::drawing::theme::Theme;
use crate::kinds::View;
use crate::kinds::shared::caption::Caption;
use crate::kinds::shared::nesting::Nesting;
use crate::model::{Diagram, NodeId};

pub static VIEW: View = View::new("org-chart", include_str!("../../../docs/views/org-chart.md"), render);

const TEXT_LIMIT: f64 = 218.0;
const CARD_PADDING: f64 = 44.0;
/// Between two people of a team, and between two managers of one.
const PEOPLE_GAP: f64 = 20.0;
const TEAM_GAP: f64 = 58.0;
/// Between two levels. The line that joins a team runs halfway.
const LEVEL_GAP: f64 = 78.0;
const LINE_WIDTH: f64 = 2.4;

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let tree = Nesting::new(&diagram.nodes);
    let captions = Caption::all(diagram, fonts, TEXT_LIMIT);
    let card = Size {
        width: captions.iter().map(|caption| caption.width).fold(160.0, f64::max) + CARD_PADDING,
        height: captions.iter().map(|caption| caption.height).fold(40.0, f64::max) + CARD_PADDING,
    };
    let gap = |team: &[NodeId]| {
        if team.iter().all(|&id| tree.children[id].is_empty()) { PEOPLE_GAP } else { TEAM_GAP }
    };
    // Parents come before their children, so widths go up the tree and places go down.
    let mut widths = vec![card.width; diagram.nodes.len()];
    for (id, team) in tree.children.iter().enumerate().rev().filter(|(_, team)| !team.is_empty()) {
        widths[id] = team.iter().map(|&id| widths[id]).sum::<f64>() + gap(team) * (team.len() - 1) as f64;
    }
    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, widths[0]);
    let pitch = card.height + LEVEL_GAP;
    let mut middles = vec![width / 2.0; diagram.nodes.len()];
    for (id, team) in tree.children.iter().enumerate() {
        let mut left = middles[id] - widths[id] / 2.0;
        for &member in team {
            middles[member] = left + widths[member] / 2.0;
            left += widths[member] + gap(team);
        }
        let area =
            Rect::new(middles[id] - card.width / 2.0, top + tree.depths[id] as f64 * pitch, card.width, card.height);
        let team: Vec<_> = team.iter().map(|&member| middles[member]).collect();
        draw_lines(&mut canvas, Point::new(middles[id], area.bottom()), &team);
        let highlighted = diagram.nodes[id].highlighted;
        let fill = if highlighted {
            &theme.accent
        } else if team.is_empty() {
            &theme.surface
        } else {
            &theme.shape
        };
        canvas.rect(area, 10.0, fill, Some((&theme.outline, 1.6)));
        captions[id].draw(&mut canvas, area.center(), highlighted);
    }
    let height = top + pitch * tree.levels() as f64 - LEVEL_GAP + MARGIN;
    Ok(canvas.finish(diagram, Size { width, height }))
}

/// Draws the lines from the bottom of a manager to the middles of their team.
fn draw_lines(canvas: &mut Canvas, from: Point, team: &[f64]) {
    let (&[first, ..], &[.., last]) = (team, team) else { return };
    let ink = &canvas.theme.link;
    let y = from.y + LEVEL_GAP / 2.0;
    canvas.gap(from, Point::new(from.x, y), ink, LINE_WIDTH);
    for &x in team {
        canvas.gap(Point::new(x, y), Point::new(x, y + LEVEL_GAP / 2.0), ink, LINE_WIDTH);
    }
    if team.len() > 1 {
        let half = LINE_WIDTH / 2.0;
        canvas.gap(Point::new(first - half, y), Point::new(last + half, y), ink, LINE_WIDTH);
    }
}
