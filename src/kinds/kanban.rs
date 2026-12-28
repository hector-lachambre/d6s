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
const NARROWEST_COLUMN: f64 = 264.0;
const LOWEST_COLUMN: f64 = 96.0;
const COLUMN_GAP: f64 = 20.0;
/// The name of a column, over its first card.
const COLUMN_HEADER: f64 = 88.0;
const CARD_GAP: f64 = 16.0;
/// Between a card and its column, and between a card and its text.
const CARD_INSET: f64 = 14.0;
const CARD_PADDING: f64 = 22.0;
/// The sign of a status, before its name.
const SIGN: f64 = 25.0;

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
        let mut height = COLUMN_HEADER;
        let mut width = NARROWEST_COLUMN;
        let mut cards = Vec::new();
        for card in &column.cards {
            let (sheet, narrowest) = Sheet::new(card, diagram, fonts, height);
            width = width.max(narrowest);
            height += sheet.height + CARD_GAP;
            cards.push(sheet);
        }
        let name = &diagram.nodes[column.node].title;
        let is_over = column.limit.is_some_and(|limit| cards.len() > limit);
        let count = match column.limit {
            Some(limit) => format!("{} / {limit}{}", cards.len(), if is_over { " !" } else { "" }),
            None => cards.len().to_string(),
        };
        width = width.max(fonts.width(name, NAME) + fonts.width(&count, LABEL) + 84.0);
        Self { name, count, is_over, cards, width, height }
    }

    fn draw(&self, canvas: &mut Canvas, area: Rect) {
        let theme = canvas.theme;
        let Rect { x: left, y: top, width, .. } = area;
        canvas.rect(area, 14.0, theme.group(0), None);
        canvas.text(self.name, Point::new(left + 20.0, top + 44.0), NAME, &theme.ink, Anchor::Start);
        if self.is_over {
            let badge = canvas.fonts.width(&self.count, LABEL) + 22.0;
            canvas.rect(Rect::new(left + width - badge - 10.0, top + 18.0, badge, 36.0), 8.0, &theme.ink, None);
        }
        let ink = if self.is_over { &theme.canvas } else { &theme.secondary };
        canvas.text(&self.count, Point::new(left + width - 20.0, top + 43.0), LABEL, ink, Anchor::End);
        let line = top + 70.0;
        canvas.gap(Point::new(left + 16.0, line), Point::new(left + width - 16.0, line), &theme.frame, 1.5);
        for card in &self.cards {
            card.draw(canvas, Rect::new(left + CARD_INSET, top + card.top, width - 2.0 * CARD_INSET, card.height));
        }
    }
}

impl<'a> Sheet<'a> {
    /// The card, and the narrowest column that holds it.
    fn new(card: &Card, diagram: &'a Diagram, fonts: &Fonts, top: f64) -> (Self, f64) {
        let node = &diagram.nodes[card.node];
        let title = fonts.wrap(&node.title, NAME, CARD_LIMIT);
        let details = fonts.wrap(node.description.as_deref().unwrap_or(""), LABEL, CARD_LIMIT);
        let status = card.status.map(|status| (status, diagram.language.words().statuses[status as usize]));
        let signed = status.map_or(0.0, |(_, name)| fonts.width(name, LABEL) + SIGN);
        let width = fonts.widest(&title, NAME).max(fonts.widest(&details, LABEL)).max(signed) + 76.0;
        let lines = details.len() + usize::from(status.is_some());
        let height = title.len() as f64 * NAME.line_height + lines as f64 * LABEL.line_height + 48.0;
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
        if status == Some(Status::Blocked) {
            canvas.rect(Rect::new(area.x, area.y + 10.0, 5.0, area.height - 20.0), 2.0, ink, None);
        }
        let left = area.x + CARD_PADDING;
        let next = canvas.lines(&self.title, Point::new(left, area.y + 38.0), NAME, ink, Anchor::Start);
        let next = canvas.lines(&self.details, Point::new(left, next + 4.0), LABEL, secondary, Anchor::Start);
        if let Some((status, name)) = self.status {
            let at = Point::new(left + 1.0, next);
            status.draw(canvas, at, ink);
            canvas.text(name, Point::new(at.x + SIGN, at.y), LABEL, ink, Anchor::Start);
        }
    }
}

impl Status {
    /// Draws its sign, on the baseline of its name.
    fn draw(self, canvas: &mut Canvas, at: Point, ink: &str) {
        let mark = |dx, dy| Point::new(at.x + dx, at.y + dy);
        if self == Self::Done {
            canvas.gap(mark(0.0, -6.0), mark(5.0, -1.0), ink, 2.5);
            canvas.gap(mark(5.0, -1.0), mark(15.0, -12.0), ink, 2.5);
        } else {
            let fill = if self == Self::Blocked { ink } else { "none" };
            canvas.rect(Rect::new(at.x, at.y - 12.0, 12.0, 12.0), 3.0, fill, Some((ink, 2.0)));
        }
    }
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let Board(columns) = diagram.content.get();
    let strips: Vec<_> = columns.iter().map(|column| Strip::new(column, diagram, fonts)).collect();
    let column = strips.iter().map(|strip| strip.width).fold(0.0, f64::max);
    let height = strips.iter().map(|strip| strip.height).fold(LOWEST_COLUMN, f64::max);
    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, (column + COLUMN_GAP) * strips.len() as f64 - COLUMN_GAP);
    for (i, strip) in strips.iter().enumerate() {
        strip.draw(&mut canvas, Rect::new(MARGIN + i as f64 * (column + COLUMN_GAP), top, column, height));
    }
    Ok(canvas.finish(diagram, Size { width, height: top + height + MARGIN }))
}
