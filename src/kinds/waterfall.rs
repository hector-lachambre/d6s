//! Changes float at their running balances. Totals always start at zero.
use super::Kind;
use super::shared::{chart::VALUE, scale::Scale};
use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, MARGIN};
use crate::drawing::text::{Fonts, LABEL, NAME};
use crate::drawing::theme::Theme;
use crate::language::grammar::*;
use crate::language::parser::Builder;
use crate::language::source::Statement;
use crate::model::{Diagram, Role};
use crate::quantity::Quantity;

pub static KIND: Kind = Kind {
    name: "waterfall",
    help: "Running totals and the changes between them",
    page: include_str!("../../docs/kinds/waterfall.md"),
    grammar: Grammar {
        aliases: &["waterfallchart", "bridgechart"],
        options: &[SUBTITLE, LANGUAGE, THEME, UNIT, LEGEND_HIGHLIGHT],
        keywords: &[&[
            own("start", "start opening [value: 120]", "Opening balance", &[VALUE, HIGHLIGHT], |b, s| {
                entry(b, s, Entry::Start)
            }),
            own("gain", "gain sales [value: 45]", "An amount added to the balance", &[VALUE, HIGHLIGHT], |b, s| {
                entry(b, s, Entry::Gain)
            }),
            own(
                "loss",
                "loss costs [value: 15]",
                "An amount subtracted from the balance",
                &[VALUE, HIGHLIGHT],
                |b, s| entry(b, s, Entry::Loss),
            ),
            own(
                "total",
                "total closing",
                "The current balance, calculated from previous entries",
                &[HIGHLIGHT],
                |b, s| entry(b, s, Entry::Total),
            ),
        ]],
        link: None,
        finish: |b| {
            let balances = b.diagram.content.get_mut::<Vec<Balance>>();
            if !balances.iter().any(|e| matches!(e.entry, Entry::Gain | Entry::Loss)) {
                return Err(Diagnostic::at(b.header, "a waterfall needs a change")
                    .help("write a `start`, a `gain` or `loss`, then a `total`"));
            }
            if balances.last().unwrap().entry != Entry::Total {
                return Err(
                    Diagnostic::at(b.header, "the closing total is missing").help("finish with `total closing`")
                );
            }
            Ok(())
        },
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Entry {
    Start,
    Gain,
    Loss,
    Total,
}

#[derive(Debug, Clone)]
pub struct Balance {
    entry: Entry,
    amount: Quantity,
    after: Quantity,
}

fn entry(b: &mut Builder, mut s: Statement, entry: Entry) -> Result<()> {
    let id = b.element("entry", Role::Item, Icon::None, &mut s)?;
    s.end()?;
    let node = &b.diagram.nodes[id];
    let entries = b.diagram.content.get_mut::<Vec<Balance>>();
    if (entry == Entry::Start) != entries.is_empty() {
        return Err(Diagnostic::at(node.span, "only the first entry must be a start")
            .help("begin with `start opening [value: 100]` and then use gains and losses"));
    }
    let before = entries.last().map(|e| e.after).unwrap_or_default();
    let amount = if entry == Entry::Total {
        before
    } else {
        let (text, span) = s
            .options
            .value(VALUE.name)
            .ok_or_else(|| Diagnostic::at(node.span, "this entry needs an amount").help("add `value: 20`"))?;
        Quantity::parse(&text, span)?
    };
    let after = match entry {
        Entry::Gain => [before, amount].into_iter().sum(),
        Entry::Loss if amount > before => {
            return Err(Diagnostic::at(node.span, "this loss exceeds the current balance")
                .help(format!("the available balance is {}", before.source())));
        }
        Entry::Loss => before.abs_diff(amount),
        _ => amount,
    };
    entries.push(Balance { entry, amount, after });
    Ok(())
}

impl Entry {
    /// Whether its bar shows the balance, from zero, and not a change of it.
    fn is_balance(self) -> bool {
        matches!(self, Self::Start | Self::Total)
    }

    fn sign(self) -> &'static str {
        match self {
            Self::Gain => "+",
            Self::Loss => "−",
            Self::Start | Self::Total => "",
        }
    }
}

const NAME_LIMIT: f64 = 156.0;
const NARROWEST_PLOT: f64 = 936.0;
const PLOT_HEIGHT: f64 = 392.0;
/// The share of a column that its bar takes.
const BAR: f64 = 0.64;
/// Under it, a bar would not show.
const THINNEST: f64 = 2.0;

struct Plot<'a> {
    diagram: &'a Diagram,
    balances: &'a [Balance],
    scale: Scale,
    area: Rect,
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let balances: &Vec<Balance> = diagram.content.get();
    let largest = balances.iter().map(|balance| balance.after).max().expect("a waterfall has a start");
    let scale = Scale::new(diagram, largest);
    let names: Vec<_> = diagram.nodes.iter().map(|node| fonts.wrap(&node.title, NAME, NAME_LIMIT)).collect();
    let amounts: Vec<_> = balances.iter().map(|b| format!("{}{}", b.entry.sign(), diagram.written(b.amount))).collect();
    let gutter = fonts.widest(&scale.ticks, LABEL) + 28.0;
    let widest = names.iter().map(|lines| fonts.widest(lines, NAME)).fold(fonts.widest(&amounts, NAME), f64::max);
    let content = ((widest + 32.0) * balances.len() as f64).max(NARROWEST_PLOT);

    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, gutter + content);
    let area = Rect::new(MARGIN + gutter, top + 36.0, width - 2.0 * MARGIN - gutter, PLOT_HEIGHT);
    let plot = Plot { diagram, balances, scale, area };
    plot.scale.grid(&mut canvas, area);
    let mut bottom = area.bottom();
    for (i, (name, amount)) in names.iter().zip(&amounts).enumerate() {
        let ink = if diagram.nodes[i].highlighted { &theme.accent } else { &theme.ink };
        plot.draw_bar(&mut canvas, i);
        plot.draw_amount(&mut canvas, i, amount, ink);
        let first = Point::new(plot.x(i), area.bottom() + 62.0);
        bottom = bottom.max(canvas.lines(name, first, NAME, ink, Anchor::Middle));
    }
    Ok(canvas.finish(diagram, Size { width, height: bottom + MARGIN - 18.0 }))
}

impl Plot<'_> {
    fn pitch(&self) -> f64 {
        self.area.width / self.balances.len() as f64
    }

    /// The middle of an entry.
    fn x(&self, entry: usize) -> f64 {
        self.area.x + self.pitch() * (entry as f64 + 0.5)
    }

    /// The height of the balance after an entry.
    fn y(&self, entry: usize) -> f64 {
        self.area.bottom() - self.area.height * self.scale.fraction(self.balances[entry].after)
    }

    /// Draws the change of the balance, after the line that brings the previous one.
    fn draw_bar(&self, canvas: &mut Canvas, i: usize) {
        let theme = canvas.theme;
        let entry = self.balances[i].entry;
        let highlighted = self.diagram.nodes[i].highlighted;
        let (x, y, half) = (self.x(i), self.y(i), self.pitch() * BAR / 2.0);
        let before = if i == 0 { self.area.bottom() } else { self.y(i - 1) };
        let from = if entry.is_balance() { self.area.bottom() } else { before };
        if i != 0 {
            let start = Point::new(x - self.pitch() + half, before);
            canvas.gap(start, Point::new(x - half, before), &theme.outline, 2.0);
        }
        let ink = if highlighted { &theme.accent } else { &theme.ink };
        let height = (from - y).abs();
        if height < THINNEST {
            canvas.gap(Point::new(x - half, y), Point::new(x + half, y), ink, THINNEST);
            return;
        }
        let (fill, outline) = match entry {
            _ if highlighted => (ink, None),
            Entry::Start | Entry::Total => (ink, None),
            Entry::Gain => (&theme.symbol, Some((theme.symbol.as_str(), 2.0))),
            Entry::Loss => (&theme.canvas, Some((theme.symbol.as_str(), 2.0))),
        };
        canvas.rect(Rect::new(x - half, y.min(from), 2.0 * half, height), height.min(5.0), fill, outline);
    }

    /// Draws an amount over its bar, or under it for a loss, on a patch that hides the lines of the scale.
    fn draw_amount(&self, canvas: &mut Canvas, i: usize, amount: &str, ink: &str) {
        let (x, y) = (self.x(i), self.y(i));
        let bottom = self.area.bottom();
        let baseline = match self.balances[i].entry {
            Entry::Loss if bottom - y < 40.0 => bottom + 28.0,
            Entry::Loss => y + 30.0,
            _ => y - 14.0,
        };
        let width = canvas.fonts.width(amount, NAME);
        let patch = Rect::new(x - width / 2.0 - 8.0, baseline - 21.0, width + 16.0, 28.0);
        canvas.rect(patch, 0.0, &canvas.theme.canvas, None);
        canvas.text(amount, Point::new(x, baseline), NAME, ink, Anchor::Middle);
    }
}
