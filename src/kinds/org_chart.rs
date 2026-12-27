//! Allocate a contiguous interval to each reporting subtree, then centre the manager over it.
use super::{Kind, boards, nesting::Nesting};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::Diagram;
use crate::source::Choice;
use crate::svg::{Anchor, Canvas, MARGIN, num};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

pub static KIND: Kind = Kind {
    name: "tree",
    help: "Reporting lines, responsibilities and contact routes",
    page: include_str!("../../docs/views/org-chart.md"),
    grammar: Grammar {
        aliases: &["organisation", "organization"],
        options: &[super::tree::VIEW, SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[own(
            "owner",
            "owner director [contact: \"Office\"]",
            "A person, team or role and its direct reports",
            &[
                HIGHLIGHT,
                DESCRIPTION,
                Choice::text("contact", "Contact route"),
                Choice::flag("vacant", "Unfilled role"),
            ],
            |b, mut s| {
                if s.options.has("vacant") && s.options.has("contact") {
                    return Err(Diagnostic::at(s.span, "a vacant role has no contact")
                        .help("remove the contact or the vacancy flag"));
                }
                let id = b.diagram.nodes.len();
                let block = s.block.take();
                boards::record(b, s, "owner", &[])?;
                if let Some(block) = block {
                    b.held(id, block)?;
                }
                Ok(())
            },
        )]],
        link: None,
        is_nested: true,
        finish: |b| {
            if b.diagram.nodes.iter().filter(|n| n.holder.is_none()).count() == 1 {
                Ok(())
            } else {
                Err(Diagnostic::at(b.header, "an organisation chart needs one root owner")
                    .help("place direct reports inside the owner's block"))
            }
        },
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};
fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let tree = Nesting::new(&d.nodes);
    let mut card = 166.0_f64;
    let mut details = Vec::new();
    let mut h = 78.0_f64;
    for r in &d.records {
        let n = &d.nodes[r.id];
        let contact = if r.options.has("vacant") { d.language.words().vacant.to_owned() } else { r.text("contact") };
        let scope = f.wrap(n.description.as_deref().unwrap_or(""), LABEL, 208.0);
        h = h.max(76.0 + (scope.len() + usize::from(!contact.is_empty())) as f64 * LABEL.line_height);
        card = card.max(f.width(&n.title, NAME)).max(f.width(&contact, LABEL)).max(f.widest(&scope, LABEL));
        details.push((contact, scope));
    }
    card += 44.0;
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
        let (fill, ink, sub) = if node.highlighted {
            (&t.accent, &t.on_accent, &t.on_accent_secondary)
        } else {
            (if children.is_empty() { &t.surface } else { &t.shape }, &t.ink, &t.secondary)
        };
        if d.records[i].options.has("vacant") {
            c.rect(area, 0.0, fill, None);
            c.dashes(
                &format!("M{} {}h{}v{}h-{}Z", num(area.x), num(y), num(card), num(h), num(card)),
                &t.link,
                2.0,
                (9.0, 7.0),
            );
        } else {
            c.rect(area, 10.0, fill, Some((&t.outline, 1.6)));
        }
        let (route, scope) = &details[i];
        let lines = scope.len() + usize::from(!route.is_empty());
        let baseline = y + h / 2.0 + 6.0 - lines as f64 * LABEL.line_height / 2.0;
        c.text(&node.title, Point::new(x[i], baseline), NAME, ink, Anchor::Middle);
        let mut next = baseline + 32.0;
        if !route.is_empty() {
            c.text(
                route,
                Point::new(x[i], next),
                LABEL,
                if node.highlighted || d.records[i].options.has("vacant") { sub } else { &t.ink },
                Anchor::Middle,
            );
            next += LABEL.line_height;
        }
        c.lines(scope, Point::new(x[i], next), LABEL, sub, Anchor::Middle);
    }
    Ok(c.finish(d, Size { width, height: top + (h + 78.0) * tree.levels() as f64 - 78.0 + MARGIN }))
}
