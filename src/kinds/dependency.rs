//! Packages are ranked by their dependencies. Route long edges outside intermediate rows.
use super::{Kind, boards, ranks::Ranks};
use crate::diagnostic::Result;
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::{Diagram, Endpoint::Node};
use crate::svg::{Anchor, Canvas, Link, MARGIN};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

pub static KIND: Kind = Kind {
    name: "dependency",
    help: "Dependencies by depth with incoming counts and an optional cycle",
    page: include_str!("../../docs/kinds/dependency.md"),
    grammar: Grammar {
        options: &[SUBTITLE, LANGUAGE, THEME],
        keywords: &[&[
            own("package", "package editor", "One internal package", &[TOOLTIP, HREF], |b, s| {
                boards::record(b, s, "package", &[])
            }),
            own("external", "external fonts", "A third-party dependency", &[TOOLTIP, HREF], |b, s| {
                boards::record(b, s, "external", &[])
            }),
        ]],
        check: |d| Ranks::new(d, true).map(|_| ()),
        ..Grammar::GRAPH
    },
    render: Some(|d, t, f| render(d, t, f, false)),
    interactive: Some(|d, t, f| render(d, t, f, true)),
    warnings: |_| Vec::new(),
    ..Kind::GRAPH
};

fn render(d: &Diagram, t: &Theme, f: &Fonts, interactive: bool) -> Result<String> {
    let mut g = Ranks::new(d, true)?;
    let words = d.language.words();
    let mut c = Canvas::new(t, f).interactive(interactive);
    let counts: Vec<_> = g
        .incoming
        .iter()
        .enumerate()
        .map(|(i, edges)| edges.len() + usize::from(g.back.is_some_and(|(_, to)| to == i)))
        .collect();
    let most = *counts.iter().max().unwrap();
    let badges: Vec<_> = counts.iter().map(|n| format!("{} {}", n, words.incoming)).collect();
    let chip = f.widest(&badges, LABEL) + 22.0;
    let degree = g.incoming.iter().chain(&g.outgoing).map(Vec::len).max().unwrap();
    let w = d.nodes.iter().map(|n| f.width(&n.title, NAME)).fold(106.0, f64::max) + chip + 64.0;
    let w = w.max(degree as f64 * 28.0 + 88.0);
    let h = 86.0;
    let columns = g.rows.iter().map(Vec::len).max().unwrap();
    let core = columns as f64 * (w + 38.0) - 38.0;
    let long = g
        .outgoing
        .iter()
        .enumerate()
        .map(|(i, edges)| edges.iter().filter(|&&j| g.depth[j] > g.depth[i] + 1).count())
        .sum::<usize>();
    let left = if long == 0 { 0.0 } else { 34.0 + 22.0 * long as f64 };
    let side = if g.back.is_some() { f.width(words.cycle, LABEL) + 84.0 } else { 0.0 };
    let (width, top) = c.header(d, left + core + side);
    let x0 = (width - left - core - side) / 2.0 + left;
    let mut boxes = vec![Rect::new(0.0, 0.0, w, h); d.nodes.len()];
    // Horizontal tracks in each gap are disjoint, including both ends of a skip link.
    let mut y = top + if g.back.is_some_and(|(_, to)| g.depth[to] == 0) { 40.0 } else { 0.0 };
    for (level, row) in g.rows.iter().enumerate() {
        let start = x0 + (columns - row.len()) as f64 * (w + 38.0) / 2.0;
        for (col, &i) in row.iter().enumerate() {
            boxes[i] = Rect::new(start + col as f64 * (w + 38.0), y, w, h);
        }
        let exits: usize = row.iter().map(|&i| g.outgoing[i].len()).sum();
        let arrivals = g
            .rows
            .get(level + 1)
            .into_iter()
            .flatten()
            .flat_map(|&j| &g.incoming[j])
            .filter(|&&i| g.depth[i] < level)
            .count();
        let cycle = g.back.map_or(0, |(a, b)| usize::from(g.depth[a] == level) + usize::from(g.depth[b] == level + 1));
        y += h + 68.0 + 16.0 * (exits + arrivals + cycle).max(1) as f64;
    }
    for edges in g.incoming.iter_mut().chain(&mut g.outgoing) {
        edges.sort_by(|&a, &b| boxes[a].x.total_cmp(&boxes[b].x));
    }
    let port = |i: usize, edges: &[usize], other: usize| {
        let slot = edges.iter().position(|&j| j == other).unwrap();
        boxes[i].center().x + (slot as f64 - (edges.len() - 1) as f64 / 2.0) * 28.0
    };
    // A turn whose arrival is directly under a different departure would
    // share a vertical segment, turning a crossing into a false junction.
    let mut departures = vec![Vec::new(); g.rows.len()];
    for (i, edges) in g.outgoing.iter().enumerate() {
        for &j in edges {
            departures[g.depth[i]].push((port(i, edges, j), i, j));
        }
    }
    let arrival = |i: usize, j: usize| {
        let x = port(j, &g.incoming[j], i);
        if let Some(&(other, _, _)) =
            departures[g.depth[j] - 1].iter().find(|&&(other, a, b)| (a, b) != (i, j) && (x - other).abs() < 9.0)
        {
            x + if x >= other { 9.0 } else { -9.0 }
        } else {
            x
        }
    };
    let mut link = 0;
    let mut outside = x0 - 46.0;
    let mut arrivals = vec![0; g.rows.len()];
    for row in &g.rows {
        let mut index = usize::from(g.back.is_some_and(|(from, _)| g.depth[from] == g.depth[row[0]]));
        for &i in row {
            for &j in &g.outgoing[i] {
                let a = Point::new(port(i, &g.outgoing[i], j), boxes[i].bottom());
                let b = Point::new(arrival(i, j), boxes[j].y);
                let mid = a.y + 34.0 + 16.0 * index as f64;
                index += 1;
                let points = if g.depth[j] > g.depth[i] + 1 {
                    let lane = outside;
                    outside -= 22.0;
                    let level = g.depth[j];
                    let skip = usize::from(g.back.is_some_and(|(_, to)| g.depth[to] == level));
                    let last = b.y - 34.0 - (arrivals[level] + skip) as f64 * 16.0;
                    arrivals[level] += 1;
                    vec![
                        a,
                        Point::new(a.x, mid),
                        Point::new(lane, mid),
                        Point::new(lane, last),
                        Point::new(b.x, last),
                        b,
                    ]
                } else if a.x == b.x {
                    vec![a, b]
                } else {
                    vec![a, Point::new(a.x, mid), Point::new(b.x, mid), b]
                };
                c.edge(link, d, [(Node(i), Node(j))], |c| c.link(&Link::angular(&points, 12.0, false, false)));
                link += 1;
            }
        }
    }
    if let Some((i, j)) = g.back {
        let a = Point::new(boxes[i].right() - 28.0, boxes[i].bottom());
        let b = Point::new(boxes[j].right() - 28.0, boxes[j].y);
        let x = x0 + core + 42.0;
        let path = [
            a,
            Point::new(a.x, a.y + 34.0),
            Point::new(x, a.y + 34.0),
            Point::new(x, b.y - 34.0),
            Point::new(b.x, b.y - 34.0),
            b,
        ];
        c.edge(link, d, [(Node(i), Node(j))], |c| {
            c.link_in(&Link::angular(&path, 14.0, true, false), &t.accent, 3.0);
            c.text(words.cycle, Point::new(x + 16.0, (a.y + b.y) / 2.0 + 6.0), LABEL, &t.accent, Anchor::Start);
        });
    }
    for (i, r) in boxes.iter().enumerate() {
        c.node(i, &d.nodes[i], *r, |c| {
            let external = d.records[i].word == "external";
            let leaf = g.outgoing[i].is_empty() && g.back.is_none_or(|(from, _)| from != i);
            let fill = if external {
                t.group(0)
            } else if leaf {
                &t.shape
            } else {
                &t.surface
            };
            c.rect(*r, 10.0, fill, Some((if external { &t.outline } else { &t.link }, 1.8)));
            c.text(&d.nodes[i].title, Point::new(r.x + 22.0, r.center().y + 8.0), NAME, &t.ink, Anchor::Start);
            let focus = most >= 2 && counts[i] == most;
            let (bg, fg) = if focus { (&t.accent, &t.on_accent) } else { (&t.canvas, &t.secondary) };
            let p = Point::new(r.right() - chip / 2.0 - 16.0, r.center().y);
            c.rect(Rect::centered(p, chip, 36.0), 7.0, bg, None);
            c.text(&badges[i], Point::new(p.x, p.y + 6.0), LABEL, fg, Anchor::Middle);
        });
    }
    let last = g.rows.len() - 1;
    let height = boxes[g.rows[last][0]].bottom()
        + MARGIN
        + if g.back.is_some_and(|(from, _)| g.depth[from] == last) { 40.0 } else { 0.0 };
    Ok(c.finish(d, Size { width, height }))
}
