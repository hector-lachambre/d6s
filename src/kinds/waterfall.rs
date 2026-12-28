//! Changes float at their running balances. Totals always start at zero.
use super::{Kind, chart::VALUE, scale::Scale};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::{Diagram, Role};
use crate::parser::Builder;
use crate::quantity::Quantity;
use crate::source::Statement;
use crate::svg::{Anchor, Canvas, MARGIN};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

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

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let balances: &Vec<Balance> = d.content.get();
    let scale = Scale::new(d, balances.iter().map(|e| e.after).max().unwrap());
    let names: Vec<_> = d.nodes.iter().map(|n| f.wrap(&n.title, NAME, 156.0)).collect();
    let labels: Vec<_> = balances
        .iter()
        .map(|e| {
            let sign = match e.entry {
                Entry::Gain => "+",
                Entry::Loss => "−",
                _ => "",
            };
            format!("{sign}{}", d.written(e.amount))
        })
        .collect();
    let gutter = f.widest(&scale.ticks, LABEL) + 28.0;
    let min = names.iter().map(|n| f.widest(n, NAME)).fold(f.widest(&labels, NAME), f64::max) + 32.0;
    let n = balances.len() as f64;
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, gutter + (min * n).max(936.0));
    let area = Rect::new(MARGIN + gutter, top + 36.0, width - 2.0 * MARGIN - gutter, 392.0);
    scale.grid(&mut c, area);
    let pitch = area.width / n;
    let w = pitch * 0.64;
    let mut base = area.bottom();
    let mut bottom = base;
    for (i, e) in balances.iter().enumerate() {
        let x = area.x + pitch * (i as f64 + 0.5);
        let y = area.bottom() - area.height * scale.fraction(e.after);
        let anchored = matches!(e.entry, Entry::Start | Entry::Total);
        let from = if anchored { area.bottom() } else { base };
        let highlighted = d.nodes[i].highlighted;
        let ink = if highlighted { &t.accent } else { &t.ink };
        let fill = if highlighted || anchored {
            ink
        } else if e.entry == Entry::Loss {
            &t.canvas
        } else {
            &t.symbol
        };
        if i != 0 {
            c.gap(Point::new(x - pitch + w / 2.0, base), Point::new(x - w / 2.0, base), &t.outline, 2.0);
        }
        let h = (from - y).abs();
        if h >= 2.0 {
            c.rect(
                Rect::new(x - w / 2.0, y.min(from), w, h),
                h.min(5.0),
                fill,
                (!highlighted && !anchored).then_some((&t.symbol, 2.0)),
            );
        } else {
            c.gap(Point::new(x - w / 2.0, y), Point::new(x + w / 2.0, y), ink, 2.0);
        }
        // Keep exact amounts clear of the horizontal rules.
        let label_y = if e.entry == Entry::Loss && area.bottom() - y < 40.0 {
            area.bottom() + 28.0
        } else if e.entry == Entry::Loss {
            y + 30.0
        } else {
            y - 14.0
        };
        c.rect(
            Rect::new(
                x - f.width(&labels[i], NAME) / 2.0 - 8.0,
                label_y - 21.0,
                f.width(&labels[i], NAME) + 16.0,
                28.0,
            ),
            0.0,
            &t.canvas,
            None,
        );
        c.text(&labels[i], Point::new(x, label_y), NAME, ink, Anchor::Middle);
        bottom = bottom.max(c.lines(&names[i], Point::new(x, area.bottom() + 62.0), NAME, ink, Anchor::Middle));
        base = y;
    }
    Ok(c.finish(d, Size { width, height: bottom + MARGIN - 18.0 }))
}
