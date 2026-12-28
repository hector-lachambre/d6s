//! The stages of a process side by side, and what happens at each of them on one row per point of view. Shared by the kinds
//! that only differ by their rows and by the notation between them.
use super::boards::{self, Record, Records};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::model::{Diagram, NodeId};
use crate::parser::Builder;
use crate::svg::{Anchor, Canvas, Link, MARGIN, num};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notation {
    Journey,
    Blueprint,
    Events,
}

impl Notation {
    /// The options that fill its rows, from top to bottom.
    fn rows(self) -> &'static [&'static str] {
        match self {
            Self::Journey => &["action", "touchpoint"],
            Self::Blueprint => &["customer", "frontstage", "backstage", "support"],
            Self::Events => &["command", "event", "view"],
        }
    }
}

struct Stages {
    notation: Notation,
    stages: Vec<Stage>,
}

struct Stage {
    node: NodeId,
    /// One text for each row of the notation, empty when it has none.
    cells: Vec<String>,
    /// How the person feels, from 1 to 5. Only a journey says it.
    feeling: f64,
}

pub fn finish(builder: &mut Builder, notation: Notation) -> Result<()> {
    boards::resolve(&mut builder.diagram, |_, records| Stages::read(records, notation))
}

impl Stages {
    fn read(records: &Records, notation: Notation) -> Result<Self> {
        let stages = records.named("stage").into_iter().map(|record: &Record| Stage {
            node: record.id,
            cells: notation.rows().iter().map(|row| record.text(row)).collect(),
            feeling: record.options.number("feeling").map_or(0.0, |(feeling, _)| feeling),
        });
        let stages: Vec<_> = stages.collect();
        if stages.len() < 2 {
            return Err(
                Diagnostic::new("write at least two stages").help("add a `stage` for each moment in the process")
            );
        }
        Ok(Self { notation, stages })
    }
}

const TITLE_LIMIT: f64 = 220.0;
const CELL_LIMIT: f64 = 188.0;
const NARROWEST_STAGE: f64 = 172.0;
const STAGE_PADDING: f64 = 56.0;
const NARROWEST_SHEET: f64 = 740.0;
/// Between a cell and the edge of its column.
const INSET: f64 = 6.0;
const UNDER_TITLES: f64 = 20.0;
const ROW_GAP: f64 = 10.0;
/// The same with an arrow in it.
const ARROW: f64 = 44.0;
/// Room for the line of visibility and its name.
const VISIBILITY: f64 = 40.0;
/// From the highest feeling to the next one, and what the whole curve takes.
const FEELING_STEP: f64 = 38.0;
const FEELINGS: f64 = 212.0;

/// A row that at least one stage fills.
struct Row<'a> {
    title: &'a str,
    cells: Vec<Vec<String>>,
}

struct Sheet<'a> {
    diagram: &'a Diagram,
    content: &'a Stages,
    width: f64,
    left: f64,
    pitch: f64,
}

pub fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let content: &Stages = diagram.content.get();
    let titles: Vec<_> =
        (content.stages.iter()).map(|stage| fonts.wrap(&diagram.nodes[stage.node].title, NAME, TITLE_LIMIT)).collect();
    let rows = rows(diagram, content, fonts);
    let widest_title = titles.iter().map(|lines| fonts.widest(lines, NAME));
    let widest_cell = rows.iter().flat_map(|row| &row.cells).map(|lines| fonts.widest(lines, LABEL));
    let stage = widest_title.chain(widest_cell).fold(NARROWEST_STAGE, f64::max) + STAGE_PADDING;
    let gutter = gutter(diagram, content.notation, &rows, fonts);

    let count = content.stages.len() as f64;
    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, gutter + (stage * count).max(NARROWEST_SHEET));
    let pitch = (width - 2.0 * MARGIN - gutter) / count;
    let sheet = Sheet { diagram, content, width, left: MARGIN + gutter, pitch };
    let mut y = sheet.draw_titles(&mut canvas, &titles, top);
    if content.notation == Notation::Journey {
        sheet.draw_feelings(&mut canvas, y);
        y += FEELINGS;
    }
    for (rank, row) in rows.iter().enumerate() {
        if rank > 0 {
            y += if content.notation == Notation::Events { ARROW } else { ROW_GAP };
        }
        if content.notation == Notation::Blueprint && rank == 2 {
            sheet.draw_visibility(&mut canvas, y);
            y += VISIBILITY;
        }
        y = sheet.draw_row(&mut canvas, row, rank, y);
    }
    Ok(canvas.finish(diagram, Size { width, height: y + MARGIN }))
}

fn rows<'a>(diagram: &Diagram, content: &Stages, fonts: &Fonts) -> Vec<Row<'a>> {
    let words = diagram.language.words();
    let titles: &[&str] = match content.notation {
        Notation::Journey => &words.journey[1..],
        Notation::Blueprint => &words.service,
        Notation::Events => &words.event_model,
    };
    let is_used = |rank: &usize| content.stages.iter().any(|stage| !stage.cells[*rank].trim().is_empty());
    let row = |rank: usize| Row {
        title: titles[rank],
        cells: content.stages.iter().map(|stage| fonts.wrap(&stage.cells[rank], LABEL, CELL_LIMIT)).collect(),
    };
    (0..titles.len()).filter(is_used).map(row).collect()
}

/// Room for the names of the rows, on their left.
fn gutter(diagram: &Diagram, notation: Notation, rows: &[Row], fonts: &Fonts) -> f64 {
    let words = diagram.language.words();
    let own = match notation {
        Notation::Journey => fonts.width(words.journey[0], NAME) + 32.0,
        Notation::Blueprint => fonts.width(words.visibility, LABEL),
        Notation::Events => 0.0,
    };
    rows.iter().map(|row| fonts.width(row.title, NAME)).fold(own, f64::max) + 28.0
}

impl Sheet<'_> {
    fn center(&self, stage: usize) -> f64 {
        self.left + (stage as f64 + 0.5) * self.pitch
    }

    fn cell(&self, stage: usize, top: f64, height: f64) -> Rect {
        Rect::new(self.center(stage) - self.pitch / 2.0 + INSET, top, self.pitch - 2.0 * INSET, height)
    }

    fn is_highlighted(&self, stage: usize) -> bool {
        self.diagram.nodes[self.content.stages[stage].node].highlighted
    }

    /// Draws the titles from `top` down, and returns the top of what follows.
    fn draw_titles(&self, canvas: &mut Canvas, titles: &[Vec<String>], top: f64) -> f64 {
        let theme = canvas.theme;
        let lines = titles.iter().map(Vec::len).max().unwrap_or(1);
        let height = lines as f64 * NAME.line_height + 36.0;
        for (stage, title) in titles.iter().enumerate() {
            let (fill, ink) =
                if self.is_highlighted(stage) { (&theme.accent, &theme.on_accent) } else { (&theme.shape, &theme.ink) };
            canvas.rect(self.cell(stage, top, height), 9.0, fill, None);
            let middle = Point::new(self.center(stage), top + height / 2.0);
            canvas.centered(title, middle, NAME, ink, Anchor::Middle);
        }
        top + height + UNDER_TITLES
    }

    /// Draws the curve of the feelings, on a scale from 5 at the top to 1.
    fn draw_feelings(&self, canvas: &mut Canvas, top: f64) {
        let theme = canvas.theme;
        let level = |feeling: f64| top + 20.0 + (5.0 - feeling) * FEELING_STEP;
        let name = self.diagram.language.words().journey[0];
        canvas.text(name, Point::new(MARGIN, level(3.0) + NAME.drop()), NAME, &theme.ink, Anchor::Start);
        for feeling in [1, 3, 5] {
            let y = level(f64::from(feeling));
            let mark = Point::new(self.left - 14.0, y + LABEL.drop());
            canvas.text(&feeling.to_string(), mark, LABEL, &theme.secondary, Anchor::End);
            let ends = [self.left + INSET, self.width - MARGIN - INSET].map(|x| Point::new(x, y));
            canvas.gap(ends[0], ends[1], &theme.frame, 1.5);
        }
        let stages = self.content.stages.iter().enumerate();
        let points: Vec<_> =
            stages.map(|(stage, content)| Point::new(self.center(stage), level(content.feeling))).collect();
        for (_, point) in points.iter().enumerate().filter(|(stage, _)| self.is_highlighted(*stage)) {
            let line = format!("M{} {}V{}", num(point.x), num(top - UNDER_TITLES), num(point.y));
            canvas.dashes(&line, &theme.accent, 2.0, (5.0, 6.0));
        }
        let curve: Vec<_> = points.iter().map(|point| format!("{} {}", num(point.x), num(point.y))).collect();
        canvas.path(&format!("M{}", curve.join("L")), "none", Some((&theme.symbol, 4.0)));
        for (stage, &point) in points.iter().enumerate() {
            let (color, size) = if self.is_highlighted(stage) { (&theme.accent, 29.0) } else { (&theme.symbol, 21.0) };
            canvas.ellipse(Rect::centered(point, size, size), color);
            canvas.ellipse(Rect::centered(point, 9.0, 9.0), &theme.canvas);
        }
    }

    /// Draws the limit of what the customer sees.
    fn draw_visibility(&self, canvas: &mut Canvas, top: f64) {
        let theme = canvas.theme;
        let name = self.diagram.language.words().visibility;
        canvas.text(name, Point::new(MARGIN, top + 22.0), LABEL, &theme.secondary, Anchor::Start);
        let right = self.width - MARGIN - INSET;
        let line = format!("M{} {}H{}", num(self.left + INSET), num(top + 16.0), num(right));
        canvas.dashes(&line, &theme.link, 2.5, (12.0, 8.0));
    }

    /// Draws a row from `top` down, and returns its bottom.
    fn draw_row(&self, canvas: &mut Canvas, row: &Row, rank: usize, top: f64) -> f64 {
        let theme = canvas.theme;
        let lines = row.cells.iter().map(Vec::len).max().unwrap_or(1);
        let height = lines as f64 * LABEL.line_height + 48.0;
        let middle = top + height / 2.0;
        canvas.text(row.title, Point::new(MARGIN, middle + NAME.drop()), NAME, &theme.ink, Anchor::Start);
        for (stage, cell) in row.cells.iter().enumerate().filter(|(_, cell)| !cell.is_empty()) {
            let area = self.cell(stage, top, height);
            match self.content.notation {
                Notation::Events => draw_event(canvas, rank, area),
                Notation::Blueprint if rank >= 2 => canvas.rect(area, 6.0, theme.group(rank - 1), None),
                _ => canvas.gap(Point::new(area.x, top), Point::new(area.right(), top), &theme.frame, 1.5),
            }
            canvas.centered(cell, Point::new(self.center(stage), middle), LABEL, &theme.ink, Anchor::Middle);
        }
        top + height
    }
}

/// Draws the shape of a command, of the event it causes or of the view that this one updates.
fn draw_event(canvas: &mut Canvas, rank: usize, area: Rect) {
    let theme = canvas.theme;
    let (fill, radius) = if rank == 1 { (&theme.shape, (area.height / 2.0).min(36.0)) } else { (&theme.surface, 8.0) };
    canvas.rect(area, radius, fill, Some((&theme.outline, 1.5)));
    if rank == 2 {
        let band = Rect::new(area.x + INSET, area.y + INSET, 5.0, area.height - 2.0 * INSET);
        canvas.rect(band, 2.5, &theme.symbol, None);
    }
    if rank > 0 {
        let x = area.center().x;
        canvas.link(&Link::angular(&[Point::new(x, area.y - ARROW), Point::new(x, area.y)], 0.0, false, false));
    }
}
