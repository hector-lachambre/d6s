//! What every page has around its drawing: the title, the subtitle and the legend.

mod interactive;

use crate::drawing::geometry::{Point, Rect, Size, ceil8};
use crate::drawing::svg::{Anchor, Canvas, Link, MARGIN};
use crate::drawing::text::{self, LABEL, SUBTITLE, Style, TITLE, Weight};
use crate::elements::delta;
use crate::model::{Change, Diagram};
use crate::words::Language;

/// First row of the diagram under a one line title.
const HEADER: f64 = 128.0;
const NARROWEST_HEADER: f64 = 720.0;
/// What the figure of a drawing is.
const MEANING: Style = Style { size: 18.0, weight: Weight::SemiBold, line_height: 24.0 };

/// What an entry of the legend explains.
#[derive(Debug, Clone, Copy)]
enum Sample {
    Highlight,
    Dashed,
    Change(Change),
    Own(fn(&mut Canvas, Point)),
}

/// A sign that a kind explains itself, and what it means.
#[derive(Debug, Clone, Copy)]
pub struct Sign<'a> {
    /// From the middle of its left side, in a box of [`SIGN_WIDTH`].
    pub draw: fn(&mut Canvas, Point),
    pub meaning: &'a str,
}

pub const SIGN_WIDTH: f64 = 32.0;

/// What a drawing says first, on the right of its title: a quantity or a date, and what it is.
#[derive(Debug, Clone, Copy)]
pub struct Figure<'a> {
    pub value: &'a str,
    pub meaning: &'a str,
}

/// Its widest meaning on one line, and the space on its left.
const FIGURE_LIMIT: f64 = 320.0;
const FIGURE_GAP: f64 = 40.0;

impl Sample {
    /// Space it takes, up to its meaning.
    fn width(self) -> f64 {
        match self {
            Self::Highlight => 40.0,
            Self::Dashed => 72.0,
            Self::Change(_) => 30.0,
            Self::Own(_) => SIGN_WIDTH + 10.0,
        }
    }
}

/// What the legend of a diagram explains, and its meaning.
fn legend_entries(diagram: &Diagram) -> Vec<(Sample, &str)> {
    let legend = &diagram.legend;
    let words = diagram.language.words();
    let changes =
        delta::legend(diagram).into_iter().map(|change| (Sample::Change(change), Some(change.written(words))));
    let written = [(Sample::Highlight, legend.highlight.as_deref()), (Sample::Dashed, legend.dashed.as_deref())];
    changes.chain(written).filter_map(|(sample, meaning)| Some((sample, meaning?))).collect()
}

/// The legend is written like the labels.
fn legend_style(diagram: &Diagram) -> Style {
    if diagram.delta { text::label(diagram.crowding()) } else { LABEL }
}

impl Canvas<'_> {
    /// Title, subtitle and legend. Returns the width of the drawing and where its content starts.
    pub fn header(&mut self, diagram: &Diagram, content: f64) -> (f64, f64) {
        self.header_with(diagram, content, &legend_entries(diagram), None)
    }

    /// The same, where the legend explains these signs and nothing else.
    pub fn header_of(&mut self, diagram: &Diagram, content: f64, signs: &[Sign], figure: Option<Figure>) -> (f64, f64) {
        let entries: Vec<_> = signs.iter().map(|sign| (Sample::Own(sign.draw), sign.meaning)).collect();
        self.header_with(diagram, content, &entries, figure)
    }

    fn header_with(
        &mut self,
        diagram: &Diagram,
        content: f64,
        entries: &[(Sample, &str)],
        figure: Option<Figure>,
    ) -> (f64, f64) {
        let meaning = figure.map(|figure| self.fonts.wrap(figure.meaning, MEANING, FIGURE_LIMIT)).unwrap_or_default();
        let reserved = figure.map_or(0.0, |figure| {
            FIGURE_GAP + self.fonts.width(figure.value, TITLE).max(self.fonts.widest(&meaning, MEANING))
        });
        let limit = content.max(NARROWEST_HEADER) - reserved;
        let title = self.fonts.wrap(&diagram.title, TITLE, limit);
        let subtitle = diagram.subtitle.as_deref().map(|s| self.fonts.wrap(s, SUBTITLE, limit)).unwrap_or_default();
        let style = legend_style(diagram);
        let widths: Vec<f64> = (entries.iter())
            .map(|(sample, meaning)| sample.width() + (self.fonts.width(meaning, style) / 2.0).ceil() * 2.0)
            .collect();
        let legend = widths.iter().sum::<f64>() + 32.0 * entries.len().saturating_sub(1) as f64;
        let title_width = self.fonts.widest(&title, TITLE);
        let titles = title_width.max(self.fonts.widest(&subtitle, SUBTITLE)) + reserved;
        let inner = ceil8(content.max(titles).max(legend));
        let width = inner + 2.0 * MARGIN;

        let theme = self.theme;
        self.lines(&title, Point::new(MARGIN, 76.0), TITLE, &theme.ink, Anchor::Start);
        let mut shift = TITLE.rise(title.len());
        self.lines(&subtitle, Point::new(MARGIN, 112.0 + shift), SUBTITLE, &theme.secondary, Anchor::Start);
        if !subtitle.is_empty() {
            shift += 32.0 + SUBTITLE.rise(subtitle.len());
        }
        if let Some(figure) = figure {
            let right = width - MARGIN;
            self.text(figure.value, Point::new(right, 76.0), TITLE, &theme.accent, Anchor::End);
            let next = self.lines(&meaning, Point::new(right, 106.0), MEANING, &theme.ink, Anchor::End);
            shift = shift.max(next - MEANING.line_height - 106.0);
        }
        if !entries.is_empty() {
            let beside = figure.is_none() && title_width + 40.0 + legend <= inner;
            let mut at =
                if beside { Point::new(width - MARGIN - legend, 64.0) } else { Point::new(MARGIN, 112.0 + shift) };
            shift += if beside { 0.0 } else { 40.0 };
            for (&(sample, meaning), width) in entries.iter().zip(widths) {
                self.legend_entry(sample, meaning, at, style);
                at.x += width + 32.0;
            }
        }
        (width, HEADER + shift)
    }

    fn legend_entry(&mut self, sample: Sample, meaning: &str, at: Point, style: Style) {
        let theme = self.theme;
        match sample {
            Sample::Highlight => self.rect(Rect::new(at.x, at.y - 9.0, 28.0, 18.0), 6.0, &theme.accent, None),
            Sample::Dashed => {
                let tip = Point::new(at.x + 54.0, at.y);
                self.link(&Link::angular(&[at, tip], 0.0, true, false));
            }
            Sample::Own(draw) => draw(self, at),
            Sample::Change(change) => delta::draw_sign(self, change, Point::new(at.x + 11.0, at.y), 11.0),
        }
        self.text(meaning, Point::new(at.x + sample.width(), at.y + 6.0), style, &theme.ink, Anchor::Start);
    }

    /// Wraps everything drawn so far into a standalone document.
    pub fn finish(mut self, diagram: &Diagram, size: Size) -> String {
        if self.interactions().is_some() {
            self.clear_selection(size, diagram.language.words().clear_selection);
        }
        // For what reads the texts aloud. Without the option, nothing says which language they are in.
        let language = (diagram.language == Language::French).then_some("fr");
        self.document(size, &diagram.title, diagram.subtitle.as_deref(), language)
    }
}
