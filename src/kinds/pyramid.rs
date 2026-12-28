//! A hierarchy has ordinal tiers. A funnel has quantitative widths measured at each stage.
use super::{Kind, chart};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::{Diagram, Role};
use crate::svg::{Anchor, Canvas, MARGIN, num};
use crate::text::{DESCRIPTION as DETAIL, Fonts, LABEL, NAME};
use crate::theme::Theme;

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

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    if !chart::values(d).is_empty() {
        return funnel(d, t, f);
    }

    // Measure the content at its narrowest edge. Each row sets a lower bound
    // on the height of the tip, even when a later row has an unbreakable name.
    const GAP: f64 = 7.0;
    const PAD: f64 = 20.0;
    const ICON_HEIGHT: f64 = 36.0;
    let slope = (0.93 - 0.08 * (d.nodes.len() as f64 - 3.0)).max(0.56);
    let mut tip: f64 = 0.0;
    let mut y = 0.0;
    let mut tiers = Vec::new();
    for (i, node) in d.nodes.iter().enumerate() {
        let limit = (208.0 + 80.0 * i as f64).min(432.0);
        let name = f.wrap(&node.title, NAME, limit);
        let detail = node.description.as_ref().map(|s| f.wrap(s, DETAIL, limit)).unwrap_or_default();
        let start = y;
        y += PAD;
        if node.icon.is_some() {
            tip = tip.max(28.0 / slope - y);
            y += ICON_HEIGHT;
        }
        tip = tip.max((f.widest(&name, NAME) / 2.0 + PAD) / slope - y);
        y += NAME.line_height * name.len() as f64;
        if !detail.is_empty() {
            y += 4.0;
            tip = tip.max((f.widest(&detail, DETAIL) / 2.0 + PAD) / slope - y);
            y += DETAIL.line_height * detail.len() as f64;
        }
        y += PAD;
        tiers.push((start, y, name, detail));
        y += GAP;
    }

    let height = tip + y - GAP;
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, 2.0 * height * slope);
    let cx = width / 2.0;
    for (i, (node, (start, end, name, detail))) in d.nodes.iter().zip(tiers).enumerate() {
        let a = if i == 0 { 0.0 } else { tip + start };
        let b = tip + end;
        let (fill, ink, secondary, icon) = if node.highlighted {
            (t.accent.as_str(), &t.on_accent, &t.on_accent_secondary, &t.on_accent)
        } else {
            (t.group(1 + 2 * i / (d.nodes.len() - 1)), &t.ink, &t.secondary, &t.symbol)
        };
        c.path(&tier(cx, top, slope, a, b), fill, None);
        let mut y = top + tip + start + PAD;
        if let Some(key) = &node.icon {
            c.icon(key, Point::new(cx, y + 14.0), 28.0, icon);
            y += ICON_HEIGHT;
        }
        let next = c.lines(&name, Point::new(cx, y + 22.0), NAME, ink, Anchor::Middle);
        c.lines(&detail, Point::new(cx, next), DETAIL, secondary, Anchor::Middle);
    }
    Ok(c.finish(d, Size { width, height: top + height + MARGIN }))
}

// Keep all slanted edges on the same pair of rays, including across the gutters.
fn tier(cx: f64, top: f64, slope: f64, a: f64, b: f64) -> String {
    let point = |dx: f64, dy: f64| format!("{} {}", num(cx + dx), num(top + dy));
    let left = |y| point(-slope * y, y);
    let right = |y| point(slope * y, y);
    let cap = if a == 0.0 {
        format!("M{}Q{} {}", left(6.0), point(0.0, 0.0), right(6.0))
    } else {
        format!(
            "M{}Q{} {}L{}Q{} {}",
            left(a + 4.0),
            left(a),
            point(-slope * a + 6.0, a),
            point(slope * a - 6.0, a),
            right(a),
            right(a + 4.0)
        )
    };
    format!(
        "{cap}L{}Q{} {}L{}Q{} {}Z",
        right(b - 9.0),
        right(b),
        point(slope * b - 13.0, b),
        point(-slope * b + 13.0, b),
        left(b),
        left(b - 9.0)
    )
}

fn funnel(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let values = chart::values(d);
    let names: Vec<_> = d.nodes.iter().map(|n| f.wrap(&n.title, NAME, 264.0)).collect();
    let max = names.iter().map(|n| f.widest(n, NAME)).fold(0.0, f64::max);
    let labels: Vec<_> =
        values.iter().map(|v| format!("{} · {}", d.written(*v), v.percentage(values[0], d.language.words()))).collect();
    let inline = values.iter().all(|v| f.width(&d.written(*v), NAME) + 32.0 <= 600.0 * v.value() / values[0].value());
    let details = f.widest(&labels, LABEL);
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, 700.0 + max.max(details));
    let cx = MARGIN + 300.0;
    let h = names.iter().map(|n| n.len() as f64 * NAME.line_height).fold(28.0, f64::max) + 64.0;
    for (i, node) in d.nodes.iter().enumerate() {
        let y = top + i as f64 * h;
        let fill = if node.highlighted { &t.accent } else { t.group(1 + 2 * i / (d.nodes.len() - 1)) };
        let ink = if node.highlighted { &t.accent } else { &t.ink };
        let a = 300.0 * values[i].value() / values[0].value();
        if a > 0.0 {
            c.rect(Rect::new(cx - a, y, 2.0 * a, h - 8.0), 5.0, fill, None);
            // Preserve the measured width, but distinguish subpixel counts from zero.
            if a < 0.5 {
                c.gap(Point::new(cx, y), Point::new(cx, y + h - 8.0), ink, 1.5);
            }
        }
        let middle = y + (h - 8.0) / 2.0;
        if inline {
            c.text(
                &d.written(values[i]),
                Point::new(cx, middle + 8.0),
                NAME,
                if node.highlighted { &t.on_accent } else { &t.ink },
                Anchor::Middle,
            );
        }
        c.gap(Point::new(cx + a + 10.0, middle), Point::new(cx + 362.0, middle), &t.outline, 1.5);
        let left = cx + 380.0;
        let baseline = middle + NAME.drop() - NAME.rise(names[i].len()) / 2.0 - 14.0;
        let next = c.lines(&names[i], Point::new(left, baseline), NAME, ink, Anchor::Start);
        if inline {
            c.text(
                &values[i].percentage(values[0], d.language.words()),
                Point::new(left, next),
                LABEL,
                &t.secondary,
                Anchor::Start,
            );
        } else {
            c.text(&labels[i], Point::new(left, next), LABEL, &t.secondary, Anchor::Start);
        }
    }
    Ok(c.finish(d, Size { width, height: top + h * names.len() as f64 - 8.0 + MARGIN }))
}
