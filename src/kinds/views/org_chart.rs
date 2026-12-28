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
    let before = |child| if tree.is_leaf(child) { 12.0 } else { 22.0 };
    let mut heights = vec![card.height; diagram.nodes.len()];
    let mut widths = vec![card.width; diagram.nodes.len()];
    for (id, team) in tree.children.iter().enumerate().rev().filter(|(_, team)| !team.is_empty()) {
        heights[id] += team.iter().map(|&child| heights[child] + before(child)).sum::<f64>();
        widths[id] = team.iter().map(|&id| widths[id]).sum::<f64>() + gap(team) * (team.len() - 1) as f64;
    }
    // Keep small teams on one level. Stack reports when a row of leaves would dominate the page.
    let indent = 24.0;
    let team_width = card.width + indent * tree.levels().saturating_sub(2) as f64;
    let pitch = team_width + PEOPLE_GAP;
    let teams = tree.children[0].len();
    let compact = pitch * teams as f64 - PEOPLE_GAP + team_width - card.width;
    let stack = teams > 0 && widths[0] > 1700.0 && compact < widths[0];
    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, if stack { compact } else { widths[0] });
    let mut centers = vec![Point::new(width / 2.0, top + card.height / 2.0); diagram.nodes.len()];
    let mut bottom = top;
    for (id, team) in tree.children.iter().enumerate() {
        let center = centers[id];
        let area = Rect::centered(center, card.width, card.height);
        bottom = bottom.max(area.bottom());
        if stack && id != 0 {
            // Reserve each child's entire subtree before placing its next sibling.
            let mut y = area.bottom();
            let x = area.x + indent / 2.0;
            for &child in team {
                y += before(child);
                centers[child] = Point::new(center.x + indent, y + card.height / 2.0);
                let bend = Point::new(x, centers[child].y);
                if team.last() == Some(&child) {
                    canvas.gap(Point::new(x, area.bottom()), bend, &theme.link, 1.8);
                }
                canvas.gap(bend, Point::new(x + indent / 2.0, bend.y), &theme.link, 1.8);
                y += heights[child];
            }
        } else {
            let mut left = center.x - widths[id] / 2.0;
            let spacing = gap(team);
            for (index, &member) in team.iter().enumerate() {
                let x = if stack {
                    center.x + (index as f64 - (teams as f64 - 1.0) / 2.0) * pitch
                } else {
                    left + widths[member] / 2.0
                };
                centers[member] = Point::new(x, center.y + card.height + LEVEL_GAP);
                left += widths[member] + spacing;
            }
            let xs: Vec<_> = team.iter().map(|&member| centers[member].x).collect();
            draw_lines(&mut canvas, Point::new(center.x, area.bottom()), &xs);
        }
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
    Ok(canvas.finish(diagram, Size { width, height: bottom + MARGIN }))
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
