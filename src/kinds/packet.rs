//! Contiguous fields on a fixed bit scale. Offsets are absolute, the top ruler is local to each row.

use super::Kind;
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::{Diagram, Role};
use crate::parser::Builder;
use crate::source::{Choice, Statement};
use crate::svg::{Anchor, Canvas, MARGIN};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

const ROW: Choice = Choice::one_of("row", &["8", "16", "32", "64"], "Bits per row, 32 by default");
const BITS: Choice = Choice::number("bits", "8", "The width of this field in whole bits");

pub static KIND: Kind = Kind {
    name: "packet",
    help: "Fields of a binary header at their bit offsets",
    page: include_str!("../../docs/kinds/packet.md"),
    grammar: Grammar {
        aliases: &["packetstructure", "packetdiagram", "bitfield"],
        options: &[ROW, SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[own(
            "field",
            "field length \"Length\" [bits: 16]",
            "A contiguous field starting after the previous one",
            &[BITS, HIGHLIGHT],
            field,
        )]],
        link: None,
        finish,
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

#[derive(Debug, Clone, Default)]
pub struct Packet {
    row: usize,
    widths: Vec<usize>,
}

fn field(builder: &mut Builder, mut statement: Statement) -> Result<()> {
    let id = builder.element("field", Role::Item, Icon::None, &mut statement)?;
    statement.end()?;
    let node = &builder.diagram.nodes[id];
    let Some((number, span)) = statement.options.value(BITS.name) else {
        return Err(Diagnostic::at(node.span, format!("`{}` has no width", node.name)).help("add `bits: 8`"));
    };
    let width = number.parse::<usize>().ok().filter(|n| (1..=64).contains(n)).ok_or_else(|| {
        Diagnostic::at(span, "a field occupies 1 to 64 whole bits").help("use a positive integer such as `bits: 8`")
    })?;
    builder.diagram.content.get_mut::<Packet>().widths.push(width);
    Ok(())
}

fn finish(builder: &mut Builder) -> Result<()> {
    let diagram = &mut builder.diagram;
    let packet = diagram.content.get_mut::<Packet>();
    packet.row = builder.header_options.text(ROW.name).map_or(32, |s| s.parse().expect("checked row size"));
    if packet.widths.is_empty() {
        return Err(Diagnostic::at(builder.header, "the packet has no fields")
            .help(format!("add `field data [bits: {}]`", packet.row)));
    }
    let mut offset = 0;
    for (node, &width) in diagram.nodes.iter().zip(&packet.widths) {
        let left = packet.row - offset % packet.row;
        if width > left {
            return Err(Diagnostic::at(
                node.span,
                format!("`{}` crosses a row boundary at bit {}", node.name, offset + left),
            )
            .help(format!("split the field after {left} bits")));
        }
        offset += width;
    }
    if !offset.is_multiple_of(packet.row) {
        let left = packet.row - offset % packet.row;
        return Err(Diagnostic::at(builder.header, format!("the last row has {left} unassigned bits"))
            .help(format!("describe the missing fields or add `field reserved [bits: {left}]`")));
    }
    Ok(())
}

const HEIGHT: f64 = 104.0;

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let Packet { row, widths } = diagram.content.get();
    let count = widths.iter().sum::<usize>() / row;
    let margin = 32.0 + fonts.width(&((count - 1) * row).to_string(), LABEL);
    let mut canvas = Canvas::new(theme, fonts);
    // Keep a separate column for the ranges of fields too narrow for a label.
    let mut offset = 0;
    let fields: Vec<_> = widths
        .iter()
        .map(|&bits| {
            let start = offset;
            offset += bits;
            let range = if bits == 1 { format!("{start} / 1b") } else { format!("{start}–{} / {bits}b", offset - 1) };
            (start, bits, range)
        })
        .collect();
    let indent = fields.iter().map(|(_, _, range)| fonts.width(range, LABEL)).fold(0.0, f64::max) + 32.0;
    let required = diagram
        .nodes
        .iter()
        .map(|n| fonts.widest(&fonts.wrap(&n.title, LABEL, 1024.0 - indent), LABEL) + indent)
        .fold(1024.0, f64::max);
    let (width, top) = canvas.header(diagram, margin + required);
    let left = MARGIN + margin;
    let step = (width - MARGIN - left) / *row as f64;
    let y = top + 44.0;
    let stride = (*row / 8).min(4);
    for bit in 0..=*row {
        let x = left + bit as f64 * step;
        let major = bit % stride == 0;
        let byte = bit % 8 == 0;
        let tick = if byte {
            16.0
        } else if major {
            12.0
        } else {
            6.0
        };
        canvas.gap(Point::new(x, y - tick), Point::new(x, y), &theme.outline, 1.5);
        if major {
            canvas.text(
                &bit.to_string(),
                Point::new(x, y - 24.0),
                LABEL,
                if byte { &theme.ink } else { &theme.secondary },
                Anchor::Middle,
            );
        }
    }
    let mut below = y + count as f64 * HEIGHT + 16.0;
    for (node, (offset, bits, range)) in diagram.nodes.iter().zip(fields) {
        let col = offset % row;
        let area = Rect::new(left + col as f64 * step, y + (offset / row) as f64 * HEIGHT, bits as f64 * step, HEIGHT);
        let center = area.center();
        if col == 0 {
            canvas.text(
                &offset.to_string(),
                Point::new(left - 24.0, center.y + 6.0),
                LABEL,
                &theme.secondary,
                Anchor::End,
            );
        }
        let lines = fonts.wrap(&node.title, NAME, area.width - 24.0);
        let fits = lines.len() <= 2 && fonts.widest(&lines, NAME).max(fonts.width(&range, LABEL)) + 24.0 <= area.width;
        let (fill, ink, detail) = if node.highlighted {
            (theme.accent.as_str(), &theme.on_accent, &theme.on_accent_secondary)
        } else {
            (theme.group((offset / row) % 2 + 1), &theme.ink, &theme.secondary)
        };
        canvas.rect(area, 0.0, fill, Some((&theme.outline, 1.5)));
        if fits {
            let at = Point::new(center.x, center.y - 6.0 - NAME.rise(lines.len()) / 2.0);
            let next = canvas.lines(&lines, at, NAME, ink, Anchor::Middle);
            canvas.text(&range, Point::new(center.x, next), LABEL, detail, Anchor::Middle);
        } else {
            // Repeat the starting offset in the field only when it fits.
            let first = offset.to_string();
            if area.width >= fonts.width(&first, LABEL) + 6.0 {
                canvas.text(&first, Point::new(center.x, center.y + 6.0), LABEL, ink, Anchor::Middle);
            }
            let lines = fonts.wrap(&node.title, LABEL, width - MARGIN - left - indent);
            let color = if node.highlighted { &theme.accent } else { &theme.ink };
            canvas.text(&range, Point::new(left, below + 24.0), LABEL, color, Anchor::Start);
            below = canvas.lines(&lines, Point::new(left + indent, below + 24.0), LABEL, color, Anchor::Start);
        }
    }
    Ok(canvas.finish(diagram, Size { width, height: below + MARGIN - 16.0 }))
}
