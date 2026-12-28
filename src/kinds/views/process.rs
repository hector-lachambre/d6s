//! Each step occupies one column in the lane of its owner.
use super::steps::{Step, numeral, sequence};
use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, Link, MARGIN};
use crate::drawing::text::{Fonts, LABEL, NAME};
use crate::drawing::theme::Theme;
use crate::kinds::View;
use crate::kinds::shared::caption::Caption;
use crate::model::{Diagram, Edge};

pub static VIEW: View = View {
    check: |d| {
        if !d.phases.is_empty() {
            return Err(
                Diagnostic::new("the process view has no phase boundaries").help("omit the view to keep the phases")
            );
        }
        sequence(d).map(|_| ())
    },
    ..View::new("process", include_str!("../../../docs/views/process.md"), render)
};

const TEXT_LIMIT: f64 = 168.0;
const NARROWEST_LANE_TITLE: f64 = 108.0;
/// Room for the numbers of the steps, over the lanes.
const NUMBERS: f64 = 54.0;
const LANE_GAP: f64 = 8.0;
const SHORTEST_LINK: f64 = 58.0;

struct Sheet<'a> {
    diagram: &'a Diagram,
    steps: &'a [Step<'a>],
    width: f64,
    top: f64,
    gutter: f64,
    /// Width of a column, and height of a lane with its gap.
    pitch: f64,
    lane: f64,
    card: Size,
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let steps = sequence(diagram)?;
    let captions: Vec<_> = steps.iter().map(|step| Caption::new(step.node, fonts, TEXT_LIMIT)).collect();
    let titles = diagram.groups.iter().map(|lane| fonts.width(&lane.title, NAME));
    let gutter = titles.fold(NARROWEST_LANE_TITLE, f64::max) + 52.0;
    let card = Size {
        width: captions.iter().map(|caption| caption.width).fold(100.0, f64::max) + 36.0,
        height: captions.iter().map(|caption| caption.height).fold(38.0, f64::max) + 36.0,
    };
    let labels = diagram.edges().filter_map(|edge| edge.label.as_deref());
    let gap = labels.map(|label| fonts.width(label, LABEL) + 38.0).fold(SHORTEST_LINK, f64::max);
    let count = steps.len() as f64;
    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, gutter + (card.width + gap) * count);
    let pitch = (width - 2.0 * MARGIN - gutter) / count;
    let sheet = Sheet { diagram, steps: &steps, width, top, gutter, pitch, lane: card.height + 54.0, card };
    sheet.draw_lanes(&mut canvas);
    for (rank, caption) in captions.iter().enumerate() {
        sheet.draw_step(&mut canvas, rank, caption);
    }
    let height = top + NUMBERS + diagram.groups.len() as f64 * sheet.lane + MARGIN - LANE_GAP;
    Ok(canvas.finish(diagram, Size { width, height }))
}

impl Sheet<'_> {
    /// The middle of a lane, down the page.
    fn lane_center(&self, lane: usize) -> f64 {
        self.top + NUMBERS + (lane as f64 + 0.5) * self.lane
    }

    fn center(&self, step: usize) -> Point {
        let lane = self.steps[step].node.parent.expect("a step is in a lane");
        Point::new(MARGIN + self.gutter + self.pitch * (step as f64 + 0.5), self.lane_center(lane))
    }

    fn draw_lanes(&self, canvas: &mut Canvas) {
        let theme = canvas.theme;
        for (i, lane) in self.diagram.groups.iter().enumerate() {
            let y = self.lane_center(i);
            let area = Rect::new(MARGIN, y - self.lane / 2.0, self.width - 2.0 * MARGIN, self.lane - LANE_GAP);
            canvas.rect(area, 8.0, theme.group(i % 2), None);
            let x = MARGIN + self.gutter / 2.0;
            if let Some(icon) = &lane.icon {
                canvas.icon(icon, Point::new(x, y - 26.0), 32.0, &theme.symbol);
            }
            let title = Point::new(x, y + if lane.icon.is_some() { 20.0 } else { 7.0 });
            canvas.text(&lane.title, title, NAME, &theme.ink, Anchor::Middle);
        }
    }

    fn draw_step(&self, canvas: &mut Canvas, rank: usize, caption: &Caption) {
        let theme = canvas.theme;
        let step = &self.steps[rank];
        let center = self.center(rank);
        let (fill, ink) =
            if step.node.highlighted { (&theme.accent, &theme.accent) } else { (&theme.surface, &theme.secondary) };
        canvas.text(&numeral(rank), Point::new(center.x, self.top + 26.0), NAME, ink, Anchor::Middle);
        let card = Rect::centered(center, self.card.width, self.card.height);
        canvas.rect(card, 9.0, fill, Some((&theme.outline, 1.5)));
        caption.draw(canvas, center, step.node.highlighted);
        if let Some(edge) = step.next {
            self.draw_link(canvas, edge, center, self.center(rank + 1));
        }
    }

    /// Links two steps, with a turn halfway when they are not in the same lane.
    fn draw_link(&self, canvas: &mut Canvas, edge: &Edge, from: Point, to: Point) {
        let start = Point::new(from.x + self.card.width / 2.0, from.y);
        let end = Point::new(to.x - self.card.width / 2.0, to.y);
        let middle = (start.x + end.x) / 2.0;
        let route = if start.y == end.y {
            vec![start, end]
        } else {
            vec![start, Point::new(middle, start.y), Point::new(middle, end.y), end]
        };
        canvas.link(&Link::angular(&route, 12.0, edge.dashed, false));
        if let Some(label) = &edge.label {
            let at = Point::new(middle, start.y.min(end.y) - 14.0);
            canvas.text(label, at, LABEL, &canvas.theme.ink, Anchor::Middle);
        }
    }
}
