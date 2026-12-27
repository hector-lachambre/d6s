//! Single-compartment process description. Arcs alternate species and processes.
use super::{Kind, boards, ranks::Ranks};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::{Diagram, Endpoint};
use crate::svg::{Anchor, Canvas, Link, MARGIN};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

pub static KIND: Kind = Kind {
    name: "sbgn",
    help: "Species and process glyphs with typed arcs in one compartment",
    page: include_str!("../../docs/kinds/sbgn.md"),
    grammar: Grammar {
        options: &[SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[
            own("compartment", "compartment region", "The containing region", &[], |b, s| {
                boards::record(b, s, "compartment", &[])
            }),
            own("species", "species a \"A\"", "A macromolecule glyph", &[HIGHLIGHT], |b, s| {
                boards::record(b, s, "species", &[])
            }),
            own("process", "process step", "A process glyph", &[HIGHLIGHT], |b, s| {
                boards::record(b, s, "process", &[])
            }),
            own("empty", "empty sink", "An unspecified source or sink", &[], |b, s| boards::record(b, s, "empty", &[])),
        ]],
        check: validate,
        ..Grammar::GRAPH
    },
    render: Some(render),
    warnings: |_| Vec::new(),
    ..Kind::GRAPH
};

fn validate(d: &Diagram) -> Result<()> {
    if boards::named(d, "compartment").len() != 1 || boards::named(d, "process").is_empty() {
        return Err(Diagnostic::new("expected a single compartment and at least one process")
            .help("declare a compartment, a process and its input and output"));
    }
    let mut inputs = vec![0; d.nodes.len()];
    let mut outputs = inputs.clone();
    for edge in d.edges() {
        let (Endpoint::Node(a), Endpoint::Node(b)) = (edge.from, edge.to) else { unreachable!() };
        let pair = (d.records[a].word, d.records[b].word);
        if !matches!(pair, ("species" | "empty", "process") | ("process", "species" | "empty")) || edge.label.is_some()
        {
            return Err(Diagnostic::at(edge.span, "arcs must join a species and a process")
                .help("use an unlabelled arrow, such as `a -> step`"));
        }
        if edge.dashed {
            if pair != ("species", "process") || edge.both_ways {
                return Err(
                    Diagnostic::at(edge.span, "modulation goes from a species to a process").help("write `a ..> step`")
                );
            }
        } else {
            inputs[b] += 1;
            outputs[a] += 1;
        }
    }
    let g = Ranks::typed(d)?;
    for r in &d.records {
        let i = r.id;
        let error = match r.word {
            "process" if inputs[i] == 0 || outputs[i] == 0 => Some("a process needs material input and output"),
            "empty" if inputs[i] + outputs[i] != 1 => Some("a source or sink has one arc"),
            "species" if g.incoming[i].is_empty() && g.outgoing[i].is_empty() => Some("the species is disconnected"),
            _ => None,
        };
        if let Some(message) = error {
            return Err(Diagnostic::at(d.nodes[i].span, message).help("connect the glyph to its neighbours"));
        }
    }
    Ok(())
}

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let mut g = Ranks::typed(d)?;
    let region = boards::named(d, "compartment")[0].id;
    let title = &d.nodes[region].title;
    // Keep a late input beside the first process that uses it.
    for &i in &g.rows[0] {
        if i != region {
            g.depth[i] = g.outgoing[i].iter().map(|&j| g.depth[j] - 1).min().unwrap();
        }
    }
    let n = g.rows.len();
    let mut columns = vec![Vec::new(); n];
    let mut widths = vec![64.0_f64; n];
    let mut gap = vec![92.0_f64; n];
    let degree = |i: usize| g.incoming[i].len().max(g.outgoing[i].len());
    let sizes: Vec<_> = d
        .records
        .iter()
        .map(|r| {
            let spread = 22.0 * degree(r.id).saturating_sub(1) as f64;
            match r.word {
                "species" => (spread + 50.0).max(70.0),
                "empty" => 40.0,
                _ => (spread + 36.0).max(40.0),
            }
        })
        .collect();
    let pitch = sizes.iter().copied().fold(70.0, f64::max) + 76.0;
    let mut long = 0;
    for r in &d.records {
        let i = r.id;
        if i == region {
            continue;
        }
        let j = g.depth[i];
        columns[j].push(i);
        let style = if r.word == "species" { NAME } else { LABEL };
        widths[j] = widths[j].max(f.width(&d.nodes[i].title, style) + 44.0).max(sizes[i] + 16.0);
        gap[j] += 18.0 * g.outgoing[i].len() as f64;
        for &k in &g.outgoing[i] {
            if g.depth[k] > j + 1 {
                long += 1;
                gap[g.depth[k] - 1] += 18.0;
            }
        }
    }
    let tracks = long as f64 * 22.0;
    let body = widths.iter().sum::<f64>() + gap[..n - 1].iter().sum::<f64>();
    let rows = columns.iter().map(Vec::len).max().unwrap();
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, body.max(f.width(title, NAME)) + 92.0);
    let h = rows as f64 * pitch + tracks + 66.0;
    c.rect(Rect::new(MARGIN, top, width - 2.0 * MARGIN, h), 14.0, t.group(0), Some((&t.outline, 1.8)));
    c.text(title, Point::new(MARGIN + 24.0, top + 38.0), NAME, &t.ink, Anchor::Start);
    let mut x = (width - body) / 2.0;
    let mut boxes = vec![Rect::new(0.0, 0.0, 0.0, 0.0); d.nodes.len()];
    let mut channels = vec![0.0; n];
    for (j, col) in columns.iter().enumerate() {
        for (k, &i) in col.iter().enumerate() {
            let y = top + 54.0 + tracks + ((rows - col.len()) as f64 / 2.0 + k as f64 + 0.5) * pitch;
            let p = Point::new(x + widths[j] / 2.0, y);
            boxes[i] = if d.records[i].word == "species" {
                Rect::centered(p, widths[j], sizes[i])
            } else {
                Rect::centered(p, sizes[i], sizes[i])
            };
        }
        channels[j] = x + widths[j] + 46.0;
        x += widths[j] + gap[j];
    }
    // Separate terminals are important when a modulator and a normal
    // input share a process. A shared arrowhead would hide the arc type.
    for edges in g.incoming.iter_mut().chain(&mut g.outgoing) {
        edges.sort_by(|&a, &b| boxes[a].center().y.total_cmp(&boxes[b].center().y));
    }
    let port = |i: usize, edges: &[usize], other: usize| {
        let k = edges.iter().position(|&id| id == other).unwrap();
        boxes[i].center().y + (k as f64 - (edges.len() - 1) as f64 / 2.0) * 22.0
    };
    let mut departures = vec![Vec::new(); n];
    for (i, edges) in g.outgoing.iter().enumerate() {
        for &j in edges {
            departures[g.depth[i]].push((port(i, edges, j), i, j));
        }
    }
    let mut outside = top + 64.0;
    for edge in d.edges() {
        let (Endpoint::Node(i), Endpoint::Node(j)) = (edge.from, edge.to) else { unreachable!() };
        let start = Point::new(boxes[i].right(), port(i, &g.outgoing[i], j));
        let mut y = port(j, &g.incoming[j], i);
        if let Some(&(other, _, _)) =
            departures[g.depth[j] - 1].iter().find(|&&(v, a, b)| (a, b) != (i, j) && (y - v).abs() < 6.0)
        {
            y += if y >= other { 7.0 } else { -7.0 };
        }
        let offset =
            if d.records[j].word == "empty" { 20.0 - (400.0 - (y - boxes[j].center().y).powi(2)).sqrt() } else { 0.0 };
        let end = Point::new(boxes[j].x + offset, y);
        let a = g.depth[i];
        let b = g.depth[j];
        let lane = channels[a];
        channels[a] += 18.0;
        let path = if b > a + 1 {
            let last = channels[b - 1];
            channels[b - 1] += 18.0;
            outside += 22.0;
            vec![
                start,
                Point::new(lane, start.y),
                Point::new(lane, outside),
                Point::new(last, outside),
                Point::new(last, end.y),
                end,
            ]
        } else if start.y == end.y {
            vec![start, end]
        } else {
            vec![start, Point::new(lane, start.y), Point::new(lane, end.y), end]
        };
        if edge.dashed {
            c.link(&Link::plain(&path, 9.0, 0.0));
            let p = Point::new(end.x - 8.0, end.y);
            c.ellipse(Rect::centered(p, 16.0, 16.0), &t.link);
            c.ellipse(Rect::centered(p, 11.0, 11.0), &t.canvas);
        } else {
            c.link(&Link::angular(&path, 9.0, false, edge.both_ways));
        }
    }
    for r in &d.records {
        if r.id == region {
            continue;
        }
        let n = &d.nodes[r.id];
        let area = boxes[r.id];
        let p = area.center();
        let (fill, ink) = if n.highlighted { (&t.accent, &t.on_accent) } else { (&t.surface, &t.ink) };
        match r.word {
            "species" => {
                c.rect(area, 16.0, fill, Some((&t.link, 2.0)));
                c.text(&n.title, Point::new(p.x, p.y + 8.0), NAME, ink, Anchor::Middle);
                continue;
            }
            "empty" => {
                c.ellipse(area, &t.link);
                c.ellipse(area.inflate(-2.0), &t.surface);
                c.gap(Point::new(p.x - 16.0, p.y + 16.0), Point::new(p.x + 16.0, p.y - 16.0), &t.link, 2.2);
            }
            _ => c.rect(area, 2.0, fill, Some((&t.link, 2.0))),
        }
        c.text(&n.title, Point::new(p.x, area.bottom() + 32.0), LABEL, &t.ink, Anchor::Middle);
    }
    Ok(c.finish(d, Size { width, height: top + h + MARGIN }))
}
