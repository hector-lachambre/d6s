//! One plot per cell. Rows and plots follow the two projected ground axes.
use super::{Kind, boards, projection::Solid};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::Diagram;
use crate::source::Choice;
use crate::svg::{Anchor, Canvas, MARGIN};
use crate::text::{Fonts, NAME};
use crate::theme::Theme;
pub static KIND: Kind = Kind {
    name: "axonometric-plan",
    help: "A projected site plan with building heights and open spaces",
    page: include_str!("../../docs/kinds/axonometric-plan.md"),
    grammar: Grammar {
        options: &[SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[
            own("block", "block north { ... }", "One row of plots", &[], |b, s| {
                boards::column(b, s, "block", &["building", "square"], &[])
            }),
            own(
                "building",
                "building library [floors: 2]",
                "A building with one to eight floors",
                &[HIGHLIGHT, Choice::one_of("floors", &["1", "2", "3", "4", "5", "6", "7", "8"], "Number of storeys")],
                |b, s| boards::record(b, s, "building", &["floors"]),
            ),
            own("square", "square garden", "An open plot", &[], |b, s| boards::record(b, s, "square", &[])),
        ]],
        link: None,
        finish: |b| {
            for word in ["building", "square"] {
                boards::validate(b, "block", word)?;
            }
            for block in boards::named(&b.diagram, "block") {
                if boards::children(&b.diagram, block).next().is_none() {
                    return Err(Diagnostic::at(b.diagram.nodes[block.id].span, "a block needs a plot")
                        .help("add a building or a square"));
                }
            }
            Ok(())
        },
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let rows = boards::named(d, "block");
    let mut plots = Vec::new();
    let mut cols = 0;
    let mut size = 168.0_f64;
    let mut high = 1;
    for (row, block) in rows.iter().enumerate() {
        for (col, r) in boards::children(d, block).enumerate() {
            let node = &d.nodes[r.id];
            let floors = r.options.number("floors").map_or(0, |(n, _)| n as usize);
            plots.push((col, row, floors, node));
            high = high.max(floors);
            cols = cols.max(col + 1);
            size = size.max(f.width(&node.title, NAME) + 52.0);
        }
    }
    let storey = 20.0;
    let pitch = size + (size / 2.0 - 10.0).max(high as f64 * storey - size / 2.0 + 40.0);
    let w = cols as f64 * pitch;
    let depth = rows.len() as f64 * pitch;
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, w + depth);
    let center = Point::new(width / 2.0, top + (w + depth) * 0.25 + high as f64 * storey);
    let plate = Solid { center, width: w, depth, thickness: 14.0 };
    plate.draw(&mut c, t, false);
    for col in 1..cols {
        let u = col as f64 / cols as f64;
        c.gap(plate.at(u, 0.0, 0.0), plate.at(u, 1.0, 0.0), &t.shape, 16.0);
    }
    for row in 1..rows.len() {
        let u = row as f64 / rows.len() as f64;
        c.gap(plate.at(0.0, u, 0.0), plate.at(1.0, u, 0.0), &t.shape, 16.0);
    }
    plots.sort_by_key(|(x, y, ..)| x + y);
    let mut tags = Vec::new();
    for (x, y, floors, node) in plots {
        let x = (x as f64 + 0.5) / cols as f64;
        let y = (y as f64 + 0.5) / rows.len() as f64;
        let h = floors as f64 * storey;
        let p = plate.at(x, y, -h);
        let building = Solid { center: p, width: size, depth: size, thickness: h };
        if floors == 0 {
            c.path(&building.panel(0.0, 0.0, 1.0, 1.0), t.group(0), Some((&t.frame, 1.8)));
            for (u, v) in [(0.20, 0.20), (0.86, 0.84), (0.84, 0.19), (0.19, 0.84)] {
                let base = building.at(u, v, 0.0);
                c.gap(base, building.at(u, v, -15.0), &t.link, 3.0);
                c.ellipse(Rect::centered(building.at(u, v, -20.0), 19.0, 24.0), &t.outline);
            }
        } else {
            building.draw(&mut c, t, node.highlighted);
            let pane = if node.highlighted { &t.on_accent } else { &t.symbol };
            for floor in 0..floors {
                let z = (floor as f64 + 0.5) * storey;
                for i in 0..7 {
                    let u = 0.075 + i as f64 * 0.13;
                    for (a, b) in [((1.0, u), (1.0, u + 0.078)), ((u, 1.0), (u + 0.078, 1.0))] {
                        c.gap(building.at(a.0, a.1, z), building.at(b.0, b.1, z), pane, 6.0);
                    }
                }
            }
            for floor in 1..floors {
                let z = floor as f64 * storey;
                let corner = building.at(1.0, 1.0, z);
                for (u, v) in [(0.0, 1.0), (1.0, 0.0)] {
                    c.gap(building.at(u, v, z), corner, &t.outline, 1.25);
                }
            }
        }
        tags.push((node, p));
    }
    for (node, p) in tags {
        let color = if node.highlighted { &t.on_accent } else { &t.ink };
        c.text(&node.title, Point::new(p.x, p.y + 8.0), NAME, color, Anchor::Middle);
    }
    Ok(c.finish(d, Size { width, height: plate.at(1.0, 1.0, plate.thickness).y + MARGIN }))
}
