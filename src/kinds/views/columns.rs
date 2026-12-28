//! Draw ordinary layers as columns and cross-cutting layers as full-width rows.
use crate::diagnostic::Result;
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, MARGIN, num};
use crate::drawing::text::{Fonts, LABEL, NAME};
use crate::drawing::theme::Theme;
use crate::kinds::View;
use crate::kinds::shared::caption::Caption;
use crate::model::{Diagram, Group, Node};

pub static VIEW: View =
    View { aliases: &["high-level"], ..View::new("columns", include_str!("../../../docs/views/columns.md"), render) };

/// Between a card and the next one, and between two bands.
const GAP: f64 = 16.0;
const NARROWEST_COLUMN: f64 = 204.0;
/// Width of the point of a heading, and what it takes from the next column.
const POINT: f64 = 18.0;
const HEADING_GAP: f64 = 28.0;
const UNDER_HEADINGS: f64 = 22.0;

/// A layer, as a column or as a band across the page.
struct Layer<'a> {
    group: &'a Group,
    title: String,
    description: Vec<String>,
    /// Its elements.
    captions: Vec<(&'a Node, Caption<'a>)>,
}

impl<'a> Layer<'a> {
    fn all(diagram: &'a Diagram, fonts: &Fonts) -> Vec<Self> {
        let mut layers: Vec<_> = (diagram.groups.iter())
            .map(|group| Self {
                group,
                title: group.number.map_or_else(|| group.title.clone(), |n| format!("{n}. {}", group.title)),
                description: fonts.wrap(group.description.as_deref().unwrap_or(""), LABEL, 204.0),
                captions: Vec::new(),
            })
            .collect();
        for node in &diagram.nodes {
            let layer = node.parent.expect("an element is in a layer");
            layers[layer].captions.push((node, Caption::new(node, fonts, 180.0)));
        }
        layers
    }

    fn title_width(&self, fonts: &Fonts) -> f64 {
        fonts.width(&self.title, NAME).max(fonts.widest(&self.description, LABEL))
    }

    fn title_height(&self) -> f64 {
        68.0 + self.description.len() as f64 * LABEL.line_height
    }

    fn column_width(&self, fonts: &Fonts) -> f64 {
        let cards = self.captions.iter().map(|(_, caption)| caption.width + 52.0);
        cards.fold(NARROWEST_COLUMN, f64::max).max(self.title_width(fonts) + 66.0)
    }

    /// Height of the cards under each other, with their gaps.
    fn stack_height(&self) -> f64 {
        self.captions.iter().map(|(_, caption)| caption.height + 42.0 + GAP).sum()
    }

    fn band_width(&self, fonts: &Fonts) -> f64 {
        self.title_width(fonts) + 60.0 + self.captions.iter().map(|(_, caption)| caption.width + 54.0).sum::<f64>()
    }

    fn band_height(&self) -> f64 {
        self.captions.iter().map(|(_, caption)| caption.height + 68.0).fold(self.title_height(), f64::max)
    }

    fn draw_title(&self, canvas: &mut Canvas, middle: Point) {
        let theme = canvas.theme;
        let (ink, secondary) = if self.group.highlighted {
            (&theme.on_accent, &theme.on_accent_secondary)
        } else {
            (&theme.ink, &theme.secondary)
        };
        let baseline = middle.y + 7.0 - self.description.len() as f64 * LABEL.line_height / 2.0;
        canvas.text(&self.title, Point::new(middle.x, baseline), NAME, ink, Anchor::Middle);
        let first = Point::new(middle.x, baseline + 30.0);
        canvas.lines(&self.description, first, LABEL, secondary, Anchor::Middle);
    }

    /// Draws the heading, whose point leads to the next column, then the cards in the middle of the body.
    fn draw_column(&self, canvas: &mut Canvas, heading: Rect, body: f64) {
        let theme = canvas.theme;
        let (width, half) = (num(heading.width - HEADING_GAP), num(heading.height / 2.0));
        let outline = format!(
            "M{} {}h{width}l{POINT} {half}-{POINT} {half}h-{width}l{POINT}-{half}Z",
            num(heading.x),
            num(heading.y)
        );
        let fill = if self.group.highlighted { &theme.accent } else { &theme.shape };
        canvas.path(&outline, fill, None);
        self.draw_title(canvas, heading.center());
        let mut y = heading.bottom() + UNDER_HEADINGS + (body - self.stack_height()) / 2.0;
        for (node, caption) in &self.captions {
            let height = caption.height + 42.0;
            draw_card(canvas, node, caption, Rect::new(heading.x + 8.0, y, heading.width - 16.0, height));
            y += height + GAP;
        }
    }

    /// Draws a band with its title on the left, and its cards over the rest of the width.
    fn draw_band(&self, canvas: &mut Canvas, area: Rect) {
        let theme = canvas.theme;
        let fill = if self.group.highlighted { &theme.accent } else { theme.group(0) };
        canvas.rect(area, 12.0, fill, None);
        let gutter = self.title_width(canvas.fonts) + 48.0;
        self.draw_title(canvas, Point::new(area.x + gutter / 2.0, area.center().y));
        let texts = self.captions.iter().map(|(_, caption)| caption.width).sum::<f64>();
        let share = (area.width - gutter - 12.0 - texts) / self.captions.len() as f64;
        let mut left = area.x + gutter;
        for (node, caption) in &self.captions {
            let width = caption.width + share;
            draw_card(canvas, node, caption, Rect::new(left + 6.0, area.y + 14.0, width - 12.0, area.height - 28.0));
            left += width;
        }
    }
}

fn draw_card(canvas: &mut Canvas, node: &Node, caption: &Caption, area: Rect) {
    let theme = canvas.theme;
    let fill = if node.highlighted { &theme.accent } else { &theme.surface };
    canvas.rect(area, 10.0, fill, Some((&theme.outline, 1.5)));
    caption.draw(canvas, area.center(), node.highlighted);
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let (columns, bands): (Vec<_>, Vec<_>) =
        Layer::all(diagram, fonts).into_iter().partition(|layer| layer.group.frame.is_none());
    let widest = |widths: &mut dyn Iterator<Item = f64>| widths.fold(0.0, f64::max);
    let column = widest(&mut columns.iter().map(|layer| layer.column_width(fonts)));
    let band = widest(&mut bands.iter().map(|layer| layer.band_width(fonts)));
    let heading = widest(&mut columns.iter().map(Layer::title_height));
    let body = widest(&mut columns.iter().map(Layer::stack_height));

    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, (column * columns.len() as f64).max(band));
    let content = width - 2.0 * MARGIN;
    let pitch = content / columns.len() as f64;
    for (i, layer) in columns.iter().enumerate() {
        layer.draw_column(&mut canvas, Rect::new(MARGIN + i as f64 * pitch, top, pitch, heading), body);
    }
    let mut y = top + heading + body + UNDER_HEADINGS;
    for layer in &bands {
        let height = layer.band_height();
        layer.draw_band(&mut canvas, Rect::new(MARGIN, y, content, height));
        y += height + GAP;
    }
    Ok(canvas.finish(diagram, Size { width, height: y + MARGIN - GAP }))
}
