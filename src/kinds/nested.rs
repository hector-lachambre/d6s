//! Concentric scope boundaries. Labels are measured before any inset is drawn.
use super::{
    Kind,
    nesting::{self, Nesting},
};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::{Diagram, Role};
use crate::svg::{Anchor, Canvas, MARGIN};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

pub static KIND: Kind = Kind {
    name: "tree",
    help: "Containment boundaries from the broadest scope to the most specific",
    page: include_str!("../../docs/views/nested.md"),
    grammar: Grammar {
        options: &[super::tree::VIEW, SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[Keyword {
            options: &[ICON, DESCRIPTION, HIGHLIGHT],
            ..element("scope", Role::Item, Icon::None, "One boundary around the next scope")
        }]],
        is_nested: true,
        link: None,
        finish: |b| {
            nesting::check_titles(b)?;
            let nodes = &b.diagram.nodes;
            if !(2..=6).contains(&nodes.len()) || Nesting::new(nodes).levels() != nodes.len() {
                return Err(Diagnostic::at(b.header, "expected one chain of two to six scopes")
                    .help("place each inner scope inside the previous one"));
            }
            Ok(())
        },
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let mut c = Canvas::new(t, f);
    let count = d.nodes.len();
    let inset = 34.0;
    let mut content = 620.0 + 2.0 * inset * count as f64;
    let mut h = 0.0;
    let mut levels = Vec::new();
    for (i, n) in d.nodes.iter().enumerate() {
        let reserve = if n.icon.is_some() { 108.0 } else { 64.0 };
        let lines = f.wrap(n.description.as_deref().unwrap_or(""), LABEL, 492.0);
        content = content.max(inset * 2.0 * i as f64 + reserve + f.width(&n.title, NAME).max(f.widest(&lines, LABEL)));
        let bar = 72.0 + lines.len() as f64 * LABEL.line_height;
        levels.push((h, bar, lines));
        h += bar;
    }
    h += inset * (count - 1) as f64 + 24.0;
    let (width, top) = c.header(d, content);
    for (i, n) in d.nodes.iter().enumerate() {
        let (offset, mut bar, ref lines) = levels[i];
        let left = MARGIN + i as f64 * inset;
        let area = Rect::new(left, top + offset, width - left * 2.0, h - offset - i as f64 * inset);
        if i + 1 == count {
            bar = area.height;
        }
        let (fill, ink, sub, pen) = if n.highlighted {
            (t.accent.as_str(), &t.on_accent, &t.on_accent_secondary, &t.accent)
        } else {
            (
                t.group(i),
                &t.ink,
                &t.secondary,
                match i {
                    0 => &t.frame,
                    1 => &t.outline,
                    _ => &t.link,
                },
            )
        };
        c.rect(area, 14.0, fill, Some((pen, 2.0)));
        let center = area.y + bar / 2.0;
        let mut x = left + 30.0;
        if let Some(icon) = &n.icon {
            c.icon(icon, Point::new(x + 16.0, center), 32.0, ink);
            x += 50.0;
        }
        let baseline = center + 7.0 - lines.len() as f64 * LABEL.line_height / 2.0;
        c.lines(lines, Point::new(x, baseline + 30.0), LABEL, sub, Anchor::Start);
        c.text(&n.title, Point::new(x, baseline), NAME, ink, Anchor::Start);
    }
    Ok(c.finish(d, Size { width, height: top + h + MARGIN }))
}
