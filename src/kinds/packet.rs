//! Contiguous fields on a fixed bit scale. Offsets are absolute, the top ruler is local to each row.

use super::Kind;
use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, MARGIN};
use crate::drawing::text::{Fonts, LABEL, NAME};
use crate::drawing::theme::Theme;
use crate::language::grammar::*;
use crate::language::parser::Builder;
use crate::language::source::{Choice, Statement};
use crate::model::{Diagram, Node, Role};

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

const ROW_HEIGHT: f64 = 104.0;
const NARROWEST_ROW: f64 = 1024.0;
/// From the top of the content to the first row, for the ruler.
const RULER: f64 = 44.0;
/// Between a field and its texts.
const PADDING: f64 = 24.0;

/// A field and the bits it takes.
struct Field<'a> {
    node: &'a Node,
    start: usize,
    bits: usize,
    /// Its bits, as they are written.
    range: String,
}

impl<'a> Field<'a> {
    fn all(diagram: &'a Diagram, widths: &[usize]) -> Vec<Self> {
        let mut start = 0;
        let fields = diagram.nodes.iter().zip(widths).map(|(node, &bits)| {
            let end = start + bits;
            let range = if bits == 1 { format!("{start} / 1b") } else { format!("{start}–{} / {bits}b", end - 1) };
            Field { node, start: std::mem::replace(&mut start, end), bits, range }
        });
        fields.collect()
    }
}

/// The rows on the page.
struct Table {
    /// Bits per row.
    row: usize,
    left: f64,
    top: f64,
    /// Width of a bit.
    step: f64,
    /// Where the names of the fields too narrow for them start, after their ranges.
    indent: f64,
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let Packet { row, widths } = diagram.content.get();
    let count = widths.iter().sum::<usize>() / row;
    let fields = Field::all(diagram, widths);
    let gutter = 32.0 + fonts.width(&((count - 1) * row).to_string(), LABEL);
    let indent = fields.iter().map(|field| fonts.width(&field.range, LABEL)).fold(0.0, f64::max) + 32.0;
    let name_width = |node: &Node| fonts.widest(&fonts.wrap(&node.title, LABEL, NARROWEST_ROW - indent), LABEL);
    let content = diagram.nodes.iter().map(|node| name_width(node) + indent).fold(NARROWEST_ROW, f64::max);

    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, gutter + content);
    let left = MARGIN + gutter;
    let table = Table { row: *row, left, top: top + RULER, step: (width - MARGIN - left) / *row as f64, indent };
    table.draw_ruler(&mut canvas);
    let mut bottom = table.top + count as f64 * ROW_HEIGHT + 16.0;
    for field in &fields {
        if !table.draw_field(&mut canvas, field) {
            bottom = table.draw_below(&mut canvas, field, bottom + 24.0);
        }
    }
    Ok(canvas.finish(diagram, Size { width, height: bottom + MARGIN - 16.0 }))
}

impl Table {
    fn width(&self) -> f64 {
        self.step * self.row as f64
    }

    /// Draws a mark for each bit, longer and with a number at the start of a byte or of half of one.
    fn draw_ruler(&self, canvas: &mut Canvas) {
        let theme = canvas.theme;
        let stride = (self.row / 8).min(4);
        for bit in 0..=self.row {
            let x = self.left + bit as f64 * self.step;
            let (length, ink) = if bit.is_multiple_of(8) {
                (16.0, Some(&theme.ink))
            } else if bit.is_multiple_of(stride) {
                (12.0, Some(&theme.secondary))
            } else {
                (6.0, None)
            };
            canvas.gap(Point::new(x, self.top - length), Point::new(x, self.top), &theme.outline, 1.5);
            if let Some(ink) = ink {
                canvas.text(&bit.to_string(), Point::new(x, self.top - 24.0), LABEL, ink, Anchor::Middle);
            }
        }
    }

    /// Draws a field, and whether its texts fit in it. One too narrow for them has its first bit instead.
    fn draw_field(&self, canvas: &mut Canvas, field: &Field) -> bool {
        let (theme, fonts) = (canvas.theme, canvas.fonts);
        let (row, column) = (field.start / self.row, field.start % self.row);
        let area = Rect::new(
            self.left + column as f64 * self.step,
            self.top + row as f64 * ROW_HEIGHT,
            field.bits as f64 * self.step,
            ROW_HEIGHT,
        );
        let center = area.center();
        let first = field.start.to_string();
        let baseline = center.y + LABEL.drop();
        if column == 0 {
            let at = Point::new(self.left - 24.0, baseline);
            canvas.text(&first, at, LABEL, &theme.secondary, Anchor::End);
        }
        let (fill, ink, detail) = if field.node.highlighted {
            (theme.accent.as_str(), &theme.on_accent, &theme.on_accent_secondary)
        } else {
            (theme.group(row % 2 + 1), &theme.ink, &theme.secondary)
        };
        canvas.rect(area, 0.0, fill, Some((&theme.outline, 1.5)));
        let lines = fonts.wrap(&field.node.title, NAME, area.width - PADDING);
        let widest = fonts.widest(&lines, NAME).max(fonts.width(&field.range, LABEL));
        if lines.len() > 2 || widest + PADDING > area.width {
            if area.width >= fonts.width(&first, LABEL) + 6.0 {
                canvas.text(&first, Point::new(center.x, baseline), LABEL, ink, Anchor::Middle);
            }
            return false;
        }
        let top = Point::new(center.x, center.y - 6.0 - NAME.rise(lines.len()) / 2.0);
        let next = canvas.lines(&lines, top, NAME, ink, Anchor::Middle);
        canvas.text(&field.range, Point::new(center.x, next), LABEL, detail, Anchor::Middle);
        true
    }

    /// Draws the texts of a field under the rows, from `y` down, and returns the next line.
    fn draw_below(&self, canvas: &mut Canvas, field: &Field, y: f64) -> f64 {
        let theme = canvas.theme;
        let ink = if field.node.highlighted { &theme.accent } else { &theme.ink };
        let lines = canvas.fonts.wrap(&field.node.title, LABEL, self.width() - self.indent);
        canvas.text(&field.range, Point::new(self.left, y), LABEL, ink, Anchor::Start);
        canvas.lines(&lines, Point::new(self.left + self.indent, y), LABEL, ink, Anchor::Start)
    }
}
