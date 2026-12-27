//! A hierarchy has ordinal tiers. A funnel has quantitative widths measured at each stage.
use super::{Kind, chart};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::{Diagram, Role};
use crate::svg::{Anchor, Canvas, MARGIN, num};
use crate::text::{Fonts, LABEL, NAME};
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
                &[HIGHLIGHT],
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
            let d = &b.diagram;
            if d.nodes.len() < 2 {
                return Err(Diagnostic::at(b.header, "a pyramid needs two or more levels or stages")
                    .help("write one `level` per tier, or one `stage` per count"));
            }
            if d.values.is_empty() {
                return Ok(());
            }
            if d.nodes.len() != d.values.len() {
                return Err(Diagnostic::at(b.header, "levels and stages cannot mix")
                    .help("choose levels for a hierarchy or stages for a funnel"));
            }
            if d.values[0].is_zero() {
                return Err(
                    Diagnostic::at(d.nodes[0].span, "the first stage must be positive").help("give the initial count")
                );
            }
            if let Some(i) = d.values.windows(2).position(|pair| pair[1] > pair[0]) {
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
    let names: Vec<_> = d.nodes.iter().map(|n| f.wrap(&n.title, NAME, 264.0)).collect();
    let max = names.iter().map(|n| f.widest(n, NAME)).fold(0.0, f64::max);
    let labels: Vec<_> = d
        .values
        .iter()
        .map(|v| format!("{} · {}", d.written(*v), v.percentage(d.values[0], d.language.words())))
        .collect();
    let funnel = !labels.is_empty();
    let inline = funnel
        && d.values.iter().all(|v| f.width(&d.written(*v), NAME) + 32.0 <= 600.0 * v.value() / d.values[0].value());
    let details = f.widest(&labels, LABEL);
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, 700.0 + max.max(details));
    let cx = MARGIN + 300.0;
    let h =
        names.iter().map(|n| n.len() as f64 * NAME.line_height).fold(28.0, f64::max) + if funnel { 64.0 } else { 48.0 };
    let half = |i: usize| {
        if funnel { 300.0 * d.values[i].value() / d.values[0].value() } else { 300.0 * i as f64 / d.nodes.len() as f64 }
    };
    for (i, node) in d.nodes.iter().enumerate() {
        let y = top + i as f64 * h;
        let fill = if node.highlighted { &t.accent } else { t.group(1 + 2 * i / (d.nodes.len() - 1)) };
        let ink = if node.highlighted { &t.accent } else { &t.ink };
        let a = half(i);
        let b = if funnel { a } else { half(i + 1) };
        if funnel {
            if a > 0.0 {
                c.rect(Rect::new(cx - a, y, 2.0 * a, h - 8.0), 5.0, fill, None);
            }
        } else {
            let path = format!(
                "M{} {}H{}L{} {}H{}Z",
                num(cx - a),
                num(y),
                num(cx + a),
                num(cx + b),
                num(y + h - 8.0),
                num(cx - b)
            );
            c.path(&path, fill, Some((&t.outline, 1.5)));
        }
        let middle = y + (h - 8.0) / 2.0;
        if inline {
            c.text(
                &d.written(d.values[i]),
                Point::new(cx, middle + 8.0),
                NAME,
                if node.highlighted { &t.on_accent } else { &t.ink },
                Anchor::Middle,
            );
        }
        c.gap(Point::new(cx + (a + b) / 2.0 + 10.0, middle), Point::new(cx + 362.0, middle), &t.outline, 1.5);
        let left = cx + 380.0;
        let baseline = middle + 8.0 - (names[i].len() - 1) as f64 * 14.0 - if funnel { 14.0 } else { 0.0 };
        let next = c.lines(&names[i], Point::new(left, baseline), NAME, ink, Anchor::Start);
        if inline {
            c.text(
                &d.values[i].percentage(d.values[0], d.language.words()),
                Point::new(left, next),
                LABEL,
                &t.secondary,
                Anchor::Start,
            );
        } else if funnel {
            c.text(&labels[i], Point::new(left, next), LABEL, &t.secondary, Anchor::Start);
        }
    }
    Ok(c.finish(d, Size { width, height: top + h * names.len() as f64 - 8.0 + MARGIN }))
}
