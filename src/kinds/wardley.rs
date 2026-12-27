//! Evolution uses four discrete bands. Depth in the value chain determines visibility.
use super::{Kind, boards, ranks::Ranks};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::Diagram;
use crate::source::Choice;
use crate::svg::{Anchor, Canvas, Link, MARGIN, num};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

const STAGES: &[&str] = &["genesis", "custom", "product", "commodity"];
pub static KIND: Kind = Kind {
    name: "wardley",
    help: "Visibility and evolution of components in a value chain",
    page: include_str!("../../docs/kinds/wardley.md"),
    grammar: Grammar {
        options: &[SUBTITLE, LANGUAGE, THEME],
        keywords: &[&[own(
            "component",
            "component search [stage: custom]",
            "A need or capability in the value chain",
            &[
                Choice::one_of("stage", STAGES, "Current evolution stage"),
                Choice::flag("evolving", "Movement toward the next stage"),
            ],
            |b, s| {
                if s.options.has("evolving") && s.options.text("stage").as_deref() == Some("commodity") {
                    return Err(Diagnostic::at(s.span, "commodity is the last stage").help("remove `evolving`"));
                }
                boards::record(b, s, "component", &["stage"])
            },
        )]],
        check: |d| Ranks::new(d, false).map(|_| ()),
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let graph = Ranks::new(d, false)?;
    let words = d.language.words();
    let mut c = Canvas::new(t, f);
    let mut slots = vec![[0usize; 4]; graph.rows.len()];
    let mut cells = Vec::new();
    let labels: Vec<_> = d.nodes.iter().map(|n| f.wrap(&n.title, LABEL, 158.0)).collect();
    let mut cell = 258.0_f64;
    let mut pitch = 148.0_f64;
    for r in &d.records {
        let stage = r.text("stage");
        let column = STAGES.iter().position(|&s| s == stage).unwrap();
        let rank = graph.depth[r.id];
        cells.push((rank, column, slots[rank][column]));
        slots[rank][column] += 1;
        cell = cell.max(f.widest(&labels[r.id], LABEL) + 48.0);
        pitch = pitch.max(labels[r.id].len() as f64 * LABEL.line_height + 96.0);
    }
    let per_band = slots.iter().flatten().copied().max().unwrap();
    let gutter = words.visibility_axis.iter().map(|s| f.width(s, LABEL)).fold(0.0, f64::max) + 24.0;
    let (width, top) = c.header(d, gutter + 4.0 * per_band as f64 * cell);
    let left = MARGIN + gutter;
    let right = width - MARGIN;
    let band = (right - left) / 4.0;
    // The shallowest diagonal must clear an adjacent dot in the same row.
    pitch = pitch.max((if graph.rows.iter().any(|r| r.len() > 4) { 50.0 } else { 30.0 }) * 4.0 * band / cell);
    let bottom = top + pitch * graph.rows.len() as f64;
    let centers: Vec<_> = cells
        .iter()
        .map(|&(row, col, i)| {
            let x = left + (col as f64 + 0.5) * band + (i as f64 - (slots[row][col] - 1) as f64 / 2.0) * cell;
            Point::new(x, top + (row + 1) as f64 * pitch - 52.0)
        })
        .collect();
    let mut points = centers.clone();
    // Offset a component inside its stage when a dependency skips over it. Keep
    // names in their original slots so neighbouring labels never trade places.
    let mut skips = Vec::new();
    for (i, edges) in graph.outgoing.iter().enumerate() {
        for &j in edges {
            if graph.depth[j] > graph.depth[i] + 1 {
                skips.push((i, j));
            }
        }
    }
    for _ in 0..3 {
        let mut moved = false;
        for &(from, to) in &skips {
            for row in &graph.rows[graph.depth[from] + 1..graph.depth[to]] {
                for &k in row {
                    if points[k].distance_to_segment(points[from], points[to]) >= 24.0 {
                        continue;
                    }
                    let offset = cell * 0.25;
                    let best = [-offset, offset, -0.5 * offset, 0.5 * offset, 0.0]
                        .into_iter()
                        .map(|dx| Point::new(centers[k].x + dx, centers[k].y))
                        .max_by(|a, b| {
                            let score = |p: Point| {
                                skips
                                    .iter()
                                    .filter(|&&(i, j)| i != k && j != k)
                                    .map(|&(i, j)| p.distance_to_segment(points[i], points[j]))
                                    .fold(42.0, f64::min)
                            };
                            score(*a).total_cmp(&score(*b))
                        })
                        .unwrap();
                    if best.x != points[k].x {
                        points[k] = best;
                        moved = true;
                    }
                }
            }
        }
        if !moved {
            break;
        }
    }
    for (i, name) in words.evolution.iter().enumerate() {
        let x = left + i as f64 * band;
        if i > 0 {
            c.dashes(&format!("M{} {}V{}", num(x), num(top), num(bottom)), &t.outline, 1.5, (6.0, 7.0));
        }
        c.text(name, Point::new(x + band / 2.0, bottom + 42.0), NAME, &t.ink, Anchor::Middle);
    }
    for (name, y) in words.visibility_axis.iter().zip([top + 18.0, bottom]) {
        c.text(name, Point::new(left - 18.0, y), LABEL, &t.secondary, Anchor::End);
    }
    let origin = Point::new(left, bottom);
    for end in [Point::new(left, top), Point::new(right, bottom)] {
        c.link(&Link::angular(&[origin, end], 0.0, false, false));
    }
    let mut links = Vec::new();
    for (i, edges) in graph.outgoing.iter().enumerate() {
        for &j in edges {
            links.push((points[i], points[j]));
            c.gap(points[i], points[j], &t.link, 2.2);
        }
    }
    for (i, &p) in points.iter().enumerate() {
        let lines = &labels[i];
        let h = lines.len() as f64 * LABEL.line_height;
        let w = f.widest(lines, LABEL);
        let evolving = d.records[i].options.has("evolving");
        let color = if evolving { &t.accent } else { &t.symbol };
        let above = Rect::new(centers[i].x - w / 2.0 - 8.0, p.y - h - 28.0, w + 16.0, h + 8.0);
        // Keep each label in its own row. Prefer an unbroken link to a centred label.
        let shift = w / 2.0 + 18.0;
        let dy = h / 2.0 + 24.0;
        let dx = p.x - centers[i].x;
        let offsets = [
            (dx, 0.0),
            (0.0, 0.0),
            (dx - shift, 0.0),
            (dx + shift, 0.0),
            (dx - shift - 10.0, dy),
            (dx + shift + 10.0, dy),
        ];
        let area = offsets
            .into_iter()
            .map(|(dx, dy)| above.translate(dx, dy))
            .filter(|r| {
                r.x > left
                    && r.right() < right
                    && r.bottom() < bottom
                    && r.bottom() <= top + (cells[i].0 + 1) as f64 * pitch - 6.0
                    && (!evolving || r.bottom() < p.y - 12.0 || r.right() < p.x)
                    && r.x >= centers[i].x - cell / 2.0
                    && r.right() <= centers[i].x + cell / 2.0
            })
            .min_by_key(|r| links.iter().filter(|&&(a, b)| r.inflate(2.0).hit_by(a, b)).count())
            .unwrap_or(above);
        c.rect(area, 5.0, &t.canvas, None);
        c.lines(lines, Point::new(area.center().x, area.y + 22.0), LABEL, &t.ink, Anchor::Middle);
        if evolving {
            c.link_in(
                &Link::angular(
                    &[Point::new(p.x + 10.0, p.y), Point::new(centers[i].x + cell * 0.46, p.y)],
                    0.0,
                    true,
                    false,
                ),
                color,
                3.0,
            );
        }
        c.ellipse(Rect::centered(p, 24.0, 24.0), color);
        c.ellipse(Rect::centered(p, 16.0, 16.0), if evolving { color } else { &t.canvas });
    }
    Ok(c.finish(d, Size { width, height: bottom + MARGIN + 50.0 }))
}
