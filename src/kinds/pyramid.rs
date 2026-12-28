//! A hierarchy has ordinal tiers. A funnel has quantitative widths measured at each stage.
use super::Kind;
use super::shared::chart;
use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, MARGIN, num};
use crate::drawing::text::{DESCRIPTION as DETAIL, Fonts, LABEL, NAME};
use crate::drawing::theme::Theme;
use crate::language::grammar::*;
use crate::model::{Diagram, Role};
use crate::quantity::Quantity;

pub static KIND: Kind = Kind {
    name: "pyramid",
    help: "Ranked levels or a narrowing sequence of counts",
    page: include_str!("../../docs/kinds/pyramid.md"),
    grammar: Grammar {
        aliases: &["funnel", "pyramidchart", "funnelchart"],
        options: &[SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[
            own(
                "level",
                "level unit \"Unit tests\"",
                "A tier of a hierarchy, starting at its apex",
                &[ICON, DESCRIPTION, HIGHLIGHT],
                |b, mut s| {
                    b.element("level", Role::Item, Icon::None, &mut s)?;
                    s.end()
                },
            ),
            own(
                "stage",
                "stage confirmed [value: 32]",
                "A step in a funnel, starting with the largest count",
                &[chart::VALUE, HIGHLIGHT],
                |b, s| chart::item(b, s, chart::VALUE),
            ),
        ]],
        link: None,
        finish: |b| {
            // A pyramid of levels has no value: the drawing finds none.
            b.diagram.content.get_mut::<chart::Values>();
            let d = &b.diagram;
            let values = chart::values(d);
            if d.nodes.len() < 2 {
                return Err(Diagnostic::at(b.header, "a pyramid needs two or more levels or stages")
                    .help("write one `level` per tier, or one `stage` per count"));
            }
            if values.is_empty() {
                return Ok(());
            }
            if d.nodes.len() != values.len() {
                return Err(Diagnostic::at(b.header, "levels and stages cannot mix")
                    .help("choose levels for a hierarchy or stages for a funnel"));
            }
            if values[0].is_zero() {
                return Err(
                    Diagnostic::at(d.nodes[0].span, "the first stage must be positive").help("give the initial count")
                );
            }
            if let Some(i) = values.windows(2).position(|pair| pair[1] > pair[0]) {
                return Err(Diagnostic::at(d.nodes[i + 1].span, "the funnel widens here")
                    .help("each count must be at most the preceding count"));
            }
            Ok(())
        },
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    if chart::values(diagram).is_empty() { pyramid(diagram, theme, fonts) } else { funnel(diagram, theme, fonts) }
}

/// Between two tiers.
const GAP: f64 = 7.0;
/// Between the edge of a tier and its texts.
const PADDING: f64 = 20.0;
const ICON_SIZE: f64 = 28.0;
const ICON_HEIGHT: f64 = 36.0;

/// The part of the triangle for an element. Heights are counted from the top of the first one.
struct Tier {
    top: f64,
    bottom: f64,
    name: Vec<String>,
    details: Vec<String>,
}

/// The triangle, whose slanted edges stay on the same two lines from a tier to the next one.
struct Triangle {
    tip: Point,
    /// Half of its width for one unit of height.
    slope: f64,
}

fn pyramid(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let count = diagram.nodes.len();
    let slope = (0.93 - 0.08 * (count as f64 - 3.0)).max(0.56);
    let (tiers, above) = tiers(diagram, slope, fonts);
    let height = above + tiers[count - 1].bottom;
    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, 2.0 * height * slope);
    let triangle = Triangle { tip: Point::new(width / 2.0, top), slope };
    for (i, (node, tier)) in diagram.nodes.iter().zip(&tiers).enumerate() {
        let (fill, ink, secondary, symbol) = if node.highlighted {
            (theme.accent.as_str(), &theme.on_accent, &theme.on_accent_secondary, &theme.on_accent)
        } else {
            (shade(theme, i, count), &theme.ink, &theme.secondary, &theme.symbol)
        };
        let start = if i == 0 { 0.0 } else { above + tier.top };
        canvas.path(&triangle.tier(start, above + tier.bottom), fill, None);
        let x = triangle.tip.x;
        let mut y = top + above + tier.top + PADDING;
        if let Some(icon) = &node.icon {
            canvas.icon(icon, Point::new(x, y + ICON_SIZE / 2.0), ICON_SIZE, symbol);
            y += ICON_HEIGHT;
        }
        let next = canvas.lines(&tier.name, Point::new(x, y + 22.0), NAME, ink, Anchor::Middle);
        canvas.lines(&tier.details, Point::new(x, next), DETAIL, secondary, Anchor::Middle);
    }
    Ok(canvas.finish(diagram, Size { width, height: top + height + MARGIN }))
}

/// From the lightest shade for the first element to the darkest one for the last.
fn shade(theme: &Theme, rank: usize, count: usize) -> &str {
    theme.group(1 + 2 * rank / (count - 1))
}

/// The tiers, and the height that the tip needs above them so that every text stays inside the edges.
fn tiers(diagram: &Diagram, slope: f64, fonts: &Fonts) -> (Vec<Tier>, f64) {
    let mut above: f64 = 0.0;
    let mut y = 0.0;
    let mut tiers = Vec::new();
    for (i, node) in diagram.nodes.iter().enumerate() {
        // The triangle is the narrowest at the top of a text.
        let mut fit = |width: f64, y: f64| above = above.max(width / slope - y);
        let limit = (208.0 + 80.0 * i as f64).min(432.0);
        let name = fonts.wrap(&node.title, NAME, limit);
        let details = fonts.wrap(node.description.as_deref().unwrap_or(""), DETAIL, limit);
        let top = y;
        y += PADDING;
        if node.icon.is_some() {
            fit(ICON_SIZE, y);
            y += ICON_HEIGHT;
        }
        fit(fonts.widest(&name, NAME) / 2.0 + PADDING, y);
        y += NAME.line_height * name.len() as f64;
        if !details.is_empty() {
            y += 4.0;
            fit(fonts.widest(&details, DETAIL) / 2.0 + PADDING, y);
            y += DETAIL.line_height * details.len() as f64;
        }
        y += PADDING;
        tiers.push(Tier { top, bottom: y, name, details });
        y += GAP;
    }
    (tiers, above)
}

impl Triangle {
    /// The outline between two heights, with round corners. The tier that starts at the tip has no top edge.
    fn tier(&self, top: f64, bottom: f64) -> String {
        let point = |x: f64, y: f64| format!("{} {}", num(self.tip.x + x), num(self.tip.y + y));
        let left = |y: f64| point(-self.slope * y, y);
        let right = |y: f64| point(self.slope * y, y);
        let inside = |y: f64, by: f64| (point(by - self.slope * y, y), point(self.slope * y - by, y));
        let start = if top == 0.0 {
            format!("M{}Q{} {}", left(6.0), point(0.0, 0.0), right(6.0))
        } else {
            let (from, to) = inside(top, 6.0);
            format!("M{}Q{} {from}L{to}Q{} {}", left(top + 4.0), left(top), right(top), right(top + 4.0))
        };
        let (to, from) = inside(bottom, 13.0);
        let ends = [right(bottom - 9.0), right(bottom), left(bottom), left(bottom - 9.0)];
        format!("{start}L{}Q{} {from}L{to}Q{} {}Z", ends[0], ends[1], ends[2], ends[3])
    }
}

/// Half of the widest bar.
const REACH: f64 = 300.0;
const BAR_GAP: f64 = 8.0;
/// From the middle of the bars to the end of the lines that lead to the names, then to the names.
const LEAD: f64 = 362.0;
const NAMES: f64 = 380.0;

fn funnel(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let values = chart::values(diagram);
    let names: Vec<_> = diagram.nodes.iter().map(|node| fonts.wrap(&node.title, NAME, 264.0)).collect();
    let share = |value: Quantity| value.percentage(values[0], diagram.language.words());
    let labels: Vec<_> = values.iter().map(|&value| format!("{} · {}", diagram.written(value), share(value))).collect();
    let half = |value: Quantity| REACH * value.value() / values[0].value();
    // Quantities stay beside the names when one of them has no room in its bar.
    let is_inside = values.iter().all(|&value| {
        fonts.width(&diagram.written(value), NAME) + 32.0 <= 2.0 * REACH * value.value() / values[0].value()
    });
    let widest = names.iter().map(|lines| fonts.widest(lines, NAME)).fold(0.0, f64::max);
    let tallest = names.iter().map(|lines| lines.len() as f64 * NAME.line_height).fold(28.0, f64::max);
    let pitch = tallest + 64.0;
    let height = pitch - BAR_GAP;

    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, 700.0 + widest.max(fonts.widest(&labels, LABEL)));
    let x = MARGIN + REACH;
    for (i, (node, &value)) in diagram.nodes.iter().zip(values).enumerate() {
        let y = top + i as f64 * pitch;
        let middle = y + height / 2.0;
        let (fill, ink, inside) = if node.highlighted {
            (theme.accent.as_str(), &theme.accent, &theme.on_accent)
        } else {
            (shade(theme, i, values.len()), &theme.ink, &theme.ink)
        };
        let half = half(value);
        if half > 0.0 {
            canvas.rect(Rect::new(x - half, y, 2.0 * half, height), 5.0, fill, None);
        }
        // The bar keeps its exact width, and a line tells the thinnest ones from a zero.
        if half > 0.0 && half < 0.5 {
            canvas.gap(Point::new(x, y), Point::new(x, y + height), ink, 1.5);
        }
        if is_inside {
            let at = Point::new(x, middle + NAME.drop());
            canvas.text(&diagram.written(value), at, NAME, inside, Anchor::Middle);
        }
        canvas.gap(Point::new(x + half + 10.0, middle), Point::new(x + LEAD, middle), &theme.outline, 1.5);
        let first = middle + NAME.drop() - NAME.rise(names[i].len()) / 2.0 - 14.0;
        let next = canvas.lines(&names[i], Point::new(x + NAMES, first), NAME, ink, Anchor::Start);
        let detail = if is_inside { &share(value) } else { &labels[i] };
        canvas.text(detail, Point::new(x + NAMES, next), LABEL, &theme.secondary, Anchor::Start);
    }
    let height = top + pitch * values.len() as f64 - BAR_GAP + MARGIN;
    Ok(canvas.finish(diagram, Size { width, height }))
}
