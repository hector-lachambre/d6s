//! Work in progress is counted from the cards inside each column.
use super::{Kind, boards};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::Diagram;
use crate::source::Choice;
use crate::svg::{Anchor, Canvas, MARGIN};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

pub static KIND: Kind = Kind {
    name: "kanban",
    help: "Work items by state with optional work in progress limits",
    page: include_str!("../../docs/kinds/kanban.md"),
    grammar: Grammar {
        options: &[SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[
            own(
                "column",
                "column review [limit: 3] { ... }",
                "A work state and its cards",
                &[Choice::number("limit", "3", "Maximum number of cards in this state")],
                |b, s| {
                    if let Some((limit, span)) = s.options.value("limit")
                        && !limit.parse::<u32>().is_ok_and(|n| n > 0)
                    {
                        return Err(Diagnostic::at(span, "a limit is a positive whole number").help("write `limit: 3`"));
                    }
                    boards::column(b, s, "column", &["card"], &[])
                },
            ),
            own(
                "card",
                "card cover \"Design cover\"",
                "An item in its current state",
                &[
                    DESCRIPTION,
                    HIGHLIGHT,
                    Choice::one_of("state", &["blocked", "waiting", "done"], "An optional card status"),
                ],
                |b, s| boards::record(b, s, "card", &[]),
            ),
        ]],
        link: None,
        finish: |b| boards::validate(b, "column", "card"),
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let columns = boards::named(d, "column");
    let mut col = 264.0_f64;
    let mut height = 96.0_f64;
    let mut layout = Vec::new();
    let words = d.language.words();
    for column in &columns {
        let mut cards = Vec::new();
        let mut h = 88.0;
        for r in boards::children(d, column) {
            let card = &d.nodes[r.id];
            let title = f.wrap(&card.title, NAME, 224.0);
            let mut details = f.wrap(card.description.as_deref().unwrap_or(""), LABEL, 224.0);
            let status = match r.text("state").as_str() {
                "blocked" => Some(0),
                "waiting" => Some(1),
                "done" => Some(2),
                _ => None,
            };
            if let Some(i) = status {
                details.push(words.statuses[i].to_owned());
                col = col.max(f.width(words.statuses[i], LABEL) + 101.0);
            }
            col = col.max(f.widest(&title, NAME).max(f.widest(&details, LABEL)) + 76.0);
            let size = title.len() as f64 * NAME.line_height + details.len() as f64 * LABEL.line_height + 48.0;
            cards.push((card, title, details, status, h, size));
            h += size + 16.0;
        }
        let name = &d.nodes[column.id].title;
        let mut count = cards.len().to_string();
        let mut over = false;
        if let Some((n, _)) = column.options.number("limit") {
            over = cards.len() as f64 > n;
            count = format!("{} / {n}", cards.len());
            if over {
                count.push_str(" !");
            }
        }
        col = col.max(f.width(name, NAME) + f.width(&count, LABEL) + 84.0);
        height = height.max(h);
        layout.push((name, count, over, cards));
    }
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, (col + 20.0) * columns.len() as f64 - 20.0);
    for (i, (name, count, over, cards)) in layout.iter().enumerate() {
        let left = MARGIN + i as f64 * (col + 20.0);
        c.rect(Rect::new(left, top, col, height), 14.0, t.group(0), None);
        c.text(name, Point::new(left + 20.0, top + 44.0), NAME, &t.ink, Anchor::Start);
        if *over {
            let badge = f.width(count, LABEL) + 22.0;
            c.rect(Rect::new(left + col - badge - 10.0, top + 18.0, badge, 36.0), 8.0, &t.ink, None);
        }
        c.text(
            count,
            Point::new(left + col - 20.0, top + 43.0),
            LABEL,
            if *over { &t.canvas } else { &t.secondary },
            Anchor::End,
        );
        c.gap(Point::new(left + 16.0, top + 70.0), Point::new(left + col - 16.0, top + 70.0), &t.frame, 1.5);
        for (card, title, details, state, y, h) in cards {
            let area = Rect::new(left + 14.0, top + y, col - 28.0, *h);
            let (bg, fg, secondary) = if card.highlighted {
                (&t.accent, &t.on_accent, &t.on_accent_secondary)
            } else {
                (if *state == Some(2) { &t.shape } else { &t.surface }, &t.ink, &t.secondary)
            };
            c.rect(area, 8.0, bg, Some((&t.frame, 1.5)));
            if *state == Some(0) {
                c.rect(Rect::new(area.x, area.y + 10.0, 5.0, *h - 20.0), 2.0, fg, None);
            }
            let next = c.lines(title, Point::new(area.x + 22.0, area.y + 38.0), NAME, fg, Anchor::Start);
            let (details, status) = details.split_at(details.len() - usize::from(state.is_some()));
            let line = c.lines(details, Point::new(area.x + 22.0, next + 4.0), LABEL, secondary, Anchor::Start);
            if let Some(status) = status.first() {
                let x = area.x + 23.0;
                let mark = |dx, dy| Point::new(x + dx, line + dy);
                if *state == Some(2) {
                    c.gap(mark(0.0, -6.0), mark(5.0, -1.0), fg, 2.5);
                    c.gap(mark(5.0, -1.0), mark(15.0, -12.0), fg, 2.5);
                } else {
                    c.rect(
                        Rect::new(x, line - 12.0, 12.0, 12.0),
                        3.0,
                        if *state == Some(0) { fg } else { "none" },
                        Some((fg, 2.0)),
                    );
                }
                c.text(status, mark(25.0, 0.0), LABEL, fg, Anchor::Start);
            }
        }
    }
    Ok(c.finish(d, Size { width, height: top + height + MARGIN }))
}
