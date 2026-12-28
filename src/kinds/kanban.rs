//! Work in progress is counted from the cards inside each column.
use super::Kind;
use super::shared::boards::{self, Record, Records};
use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, MARGIN};
use crate::drawing::text::{Fonts, LABEL, NAME};
use crate::drawing::theme::Theme;
use crate::language::grammar::*;
use crate::language::source::Choice;
use crate::model::{Diagram, Node, NodeId};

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
        finish: |b| boards::resolve(&mut b.diagram, Board::read),
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

struct Board(Vec<Column>);

struct Column {
    node: NodeId,
    limit: Option<usize>,
    cards: Vec<Card>,
}

struct Card {
    node: NodeId,
    status: Option<Status>,
}

/// In the order of their names in each language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    Blocked,
    Waiting,
    Done,
}

impl Status {
    fn of(card: &Record) -> Option<Self> {
        match card.text("state").as_str() {
            "blocked" => Some(Self::Blocked),
            "waiting" => Some(Self::Waiting),
            "done" => Some(Self::Done),
            _ => None,
        }
    }
}

impl Board {
    fn read(diagram: &Diagram, records: &Records) -> Result<Self> {
        records.check_nesting(diagram, "column", "card")?;
        let columns = records.named("column").into_iter().map(|column| Column {
            node: column.id,
            limit: column.text("limit").parse().ok(),
            cards: records
                .children(diagram, column)
                .map(|card| Card { node: card.id, status: Status::of(card) })
                .collect(),
        });
        Ok(Self(columns.collect()))
    }
}

/// The widest line of a card when nothing asks for more.
const CARD_LIMIT: f64 = 224.0;
const NARROWEST_COLUMN: f64 = CARD_LIMIT + 2.0 * (CARD_INSET + CARD_PADDING);
const LOWEST_COLUMN: f64 = 96.0;
const COLUMN_GAP: f64 = 20.0;
/// The name of a column, over its first card.
const COLUMN_HEADER: f64 = 72.0;
const CARD_GAP: f64 = 12.0;
/// Between a card and its column, and between a card and its text.
const CARD_INSET: f64 = 14.0;
const CARD_PADDING: f64 = 18.0;
/// The sign of a status, before its name.
const SIGN: f64 = 26.0;
const STATUS_GAP: f64 = 6.0;

/// A column once its texts are measured.
struct Strip<'a> {
    name: &'a str,
    count: String,
    is_over: bool,
    cards: Vec<Sheet<'a>>,
    width: f64,
    height: f64,
}

struct Sheet<'a> {
    node: &'a Node,
    title: Vec<String>,
    details: Vec<String>,
    status: Option<(Status, &'a str)>,
    /// From the top of the column.
    top: f64,
    height: f64,
}

impl<'a> Strip<'a> {
    fn new(column: &Column, diagram: &'a Diagram, fonts: &Fonts) -> Self {
        let name = &diagram.nodes[column.node].title;
        let size = column.cards.len();
        let is_over = column.limit.is_some_and(|limit| size > limit);
        let count = match column.limit {
            Some(limit) => format!("{size} / {limit}{}", if is_over { " !" } else { "" }),
            None => size.to_string(),
        };
        // Leave 22 px between the title and either the count or its badge.
        let header = fonts.width(name, NAME) + fonts.width(&count, LABEL) + 62.0 + if is_over { 12.0 } else { 0.0 };
        let mut width = NARROWEST_COLUMN.max(header);
        let limit = width - 2.0 * (CARD_INSET + CARD_PADDING);
        let mut height = COLUMN_HEADER;
        let mut cards = Vec::new();
        for card in &column.cards {
            let (sheet, narrowest) = Sheet::new(card, diagram, fonts, height, limit);
            width = width.max(narrowest);
            height += sheet.height + CARD_GAP;
            cards.push(sheet);
        }
        Self { name, count, is_over, cards, width, height }
    }

    fn draw(&self, canvas: &mut Canvas, area: Rect) {
        let theme = canvas.theme;
        let Rect { x: left, y: top, width, .. } = area;
        canvas.rect(area, 14.0, theme.group(0), None);
        canvas.text(self.name, Point::new(left + 20.0, top + 38.0), NAME, &theme.ink, Anchor::Start);
        if self.is_over {
            let badge = canvas.fonts.width(&self.count, LABEL) + 22.0;
            canvas.rect(Rect::new(left + width - badge - 10.0, top + 12.0, badge, 36.0), 8.0, &theme.ink, None);
        }
        let ink = if self.is_over { &theme.canvas } else { &theme.secondary };
        canvas.text(&self.count, Point::new(left + width - 20.0, top + 37.0), LABEL, ink, Anchor::End);
        let line = top + 58.0;
        canvas.gap(Point::new(left + 16.0, line), Point::new(left + width - 16.0, line), &theme.frame, 1.5);
        for card in &self.cards {
            card.draw(canvas, Rect::new(left + CARD_INSET, top + card.top, width - 2.0 * CARD_INSET, card.height));
        }
    }
}

impl<'a> Sheet<'a> {
    /// The card, and the narrowest column that holds it.
    fn new(card: &Card, diagram: &'a Diagram, fonts: &Fonts, top: f64, limit: f64) -> (Self, f64) {
        let node = &diagram.nodes[card.node];
        let title = fonts.wrap(&node.title, NAME, limit);
        let details = fonts.wrap(node.description.as_deref().unwrap_or(""), LABEL, limit);
        let status = card.status.map(|status| (status, diagram.language.words().statuses[status as usize]));
        let signed = status.map_or(0.0, |(_, name)| fonts.width(name, LABEL) + SIGN);
        let width = fonts.widest(&title, NAME).max(fonts.widest(&details, LABEL)).max(signed)
            + 2.0 * (CARD_INSET + CARD_PADDING);
        let lines = details.len() + usize::from(status.is_some());
        let height = title.len() as f64 * NAME.line_height
            + lines as f64 * LABEL.line_height
            + 36.0
            + if status.is_some() && !details.is_empty() { STATUS_GAP } else { 0.0 };
        (Self { node, title, details, status, top, height }, width)
    }

    fn draw(&self, canvas: &mut Canvas, area: Rect) {
        let theme = canvas.theme;
        let status = self.status.map(|(status, _)| status);
        let (fill, ink, secondary) = if self.node.highlighted {
            (&theme.accent, &theme.on_accent, &theme.on_accent_secondary)
        } else {
            let fill = if status == Some(Status::Done) { &theme.shape } else { &theme.surface };
            (fill, &theme.ink, &theme.secondary)
        };
        canvas.rect(area, 8.0, fill, Some((&theme.frame, 1.5)));
        let left = area.x + CARD_PADDING;
        let next = canvas.lines(&self.title, Point::new(left, area.y + 34.0), NAME, ink, Anchor::Start);
        let mut baseline = next + 2.0;
        if let Some((status, name)) = self.status {
            let color =
                if status == Status::Blocked { theme.blocked.as_ref().unwrap_or(&theme.removed) } else { secondary };

            let center = Point::new(left + 9.0, baseline - LABEL.drop());
            match status {
                Status::Blocked => {
                    let width = canvas.fonts.width(name, LABEL) + SIGN + 16.0;
                    let badge = Rect::new(left - 8.0, baseline - 20.0, width, 28.0);
                    canvas.rect(badge, 7.0, &theme.canvas, Some((color, 1.4)));
                    canvas.ellipse(Rect::new(left, center.y - 9.0, 18.0, 18.0), color);
                    canvas.gap(Point::new(left + 5.0, center.y), Point::new(left + 13.0, center.y), &theme.canvas, 2.5);
                }
                Status::Waiting => canvas.icon("clock", center, 21.0, color),
                Status::Done => canvas.icon("check", center, 22.0, color),
            }
            canvas.text(name, Point::new(left + SIGN, baseline), LABEL, color, Anchor::Start);
            baseline += LABEL.line_height + STATUS_GAP;
        }
        canvas.lines(&self.details, Point::new(left, baseline), LABEL, secondary, Anchor::Start);
    }
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let Board(columns) = diagram.content.get();
    let strips: Vec<_> = columns.iter().map(|column| Strip::new(column, diagram, fonts)).collect();
    let total = strips.iter().map(|strip| strip.width + COLUMN_GAP).sum::<f64>() - COLUMN_GAP;
    let height = strips.iter().map(|strip| strip.height).fold(LOWEST_COLUMN, f64::max);
    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, total);
    let mut left = MARGIN;
    for strip in &strips {
        strip.draw(&mut canvas, Rect::new(left, top, strip.width, height));
        left += strip.width + COLUMN_GAP;
    }
    Ok(canvas.finish(diagram, Size { width, height: top + height + MARGIN }))
}
