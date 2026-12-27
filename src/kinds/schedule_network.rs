//! Critical path method. Both passes use exact millionths of the declared unit.
use super::{Kind, boards, ranks::Ranks};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::Diagram;
use crate::quantity::Quantity;
use crate::source::Choice;
use crate::svg::{Anchor, Canvas, Link, MARGIN};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

pub static KIND: Kind = Kind {
    name: "schedule-network",
    help: "Critical paths and total float from task durations and dependencies",
    page: include_str!("../../docs/kinds/schedule-network.md"),
    grammar: Grammar {
        options: &[SUBTITLE, LANGUAGE, THEME, UNIT],
        keywords: &[&[own(
            "task",
            "task print [duration: 1.5]",
            "One activity with a positive duration",
            &[Choice::number("duration", "2", "Duration in the shared unit")],
            |b, s| boards::record(b, s, "task", &["duration"]),
        )]],
        check: |d| schedule(d).map(|_| ()),
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};
#[derive(Clone, Copy, Default)]
struct Timing {
    duration: Quantity,
    es: Quantity,
    ef: Quantity,
    ls: Quantity,
    lf: Quantity,
}
impl Timing {
    fn float(self) -> Quantity {
        self.ls.abs_diff(self.es)
    }
    fn critical(self) -> bool {
        self.es == self.ls
    }
    fn tight(self, next: Self) -> bool {
        self.critical() && next.critical() && self.ef == next.es
    }
}

fn schedule(d: &Diagram) -> Result<(Ranks, Vec<Timing>, Quantity)> {
    if !d.unit.as_ref().is_some_and(|s| (1..=8).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_lowercase())) {
        return Err(
            Diagnostic::new("a schedule needs a lowercase time unit").help("write `unit: \"days\"` in the header")
        );
    }
    if !(2..=8).contains(&d.nodes.len()) || d.edges().count() > 12 {
        return Err(Diagnostic::new("expected two to eight tasks and at most twelve dependencies")
            .help("split a larger schedule into separate networks"));
    }
    let g = Ranks::new(d, false)?;
    if g.rows.len() > 5 {
        return Err(Diagnostic::new("the schedule exceeds five ranks").help("split the schedule into phases"));
    }
    let mut stack = vec![0];
    let mut seen = vec![false; d.nodes.len()];
    while let Some(i) = stack.pop() {
        if !seen[i] {
            seen[i] = true;
            stack.extend(g.incoming[i].iter().chain(&g.outgoing[i]).copied());
        }
    }
    if let Some(i) = seen.iter().position(|v| !*v) {
        return Err(Diagnostic::at(d.nodes[i].span, "the schedule must be connected")
            .help("link this task to the rest of the project"));
    }
    let mut values = vec![Timing::default(); d.nodes.len()];
    for &i in g.rows.iter().flatten() {
        let (word, span) = d.records[i].options.value("duration").unwrap();
        let duration = Quantity::parse(&word, span)?;
        if duration.is_zero() || word.split('.').next().unwrap().len() > 9 {
            return Err(Diagnostic::at(span, "expected a positive duration with at most nine integer digits")
                .help("change the unit if necessary"));
        }
        let es = g.incoming[i].iter().map(|&p| values[p].ef).max().unwrap_or_default();
        values[i] = Timing { duration, es, ef: [es, duration].into_iter().sum(), ..Timing::default() };
    }
    let finish = values.iter().map(|v| v.ef).max().unwrap();
    for &i in g.rows.iter().rev().flatten() {
        let lf = g.outgoing[i].iter().map(|&p| values[p].ls).min().unwrap_or(finish);
        let v = &mut values[i];
        v.lf = lf;
        debug_assert!(v.lf >= v.ef);
        v.ls = lf.abs_diff(v.duration);
    }
    Ok((g, values, finish))
}

fn render(d: &Diagram, t: &Theme, f: &Fonts) -> Result<String> {
    let (mut g, values, finish) = schedule(d)?;
    let words = d.language.words();
    let [end, critical, slack] = words.schedule;
    let time = |tag: &str, v: Quantity| format!("{tag} {}", v.write(words));
    let mut w = 226.0_f64;
    let mut labels = Vec::new();
    for (i, v) in values.iter().enumerate() {
        let pair = [time("ES", v.es), time("EF", v.ef), time("LS", v.ls), time("LF", v.lf)];
        let duration = format!("DUR {}", d.written(v.duration));
        let float = time("TF", v.float());
        w = w
            .max(f.width(&d.nodes[i].title, NAME) + 44.0)
            .max(f.width(&duration, LABEL) + 44.0)
            .max(2.0 * (f.widest(&pair, LABEL) + 36.0))
            .max(f.width(&float, LABEL) + f.width(slack, LABEL) + 64.0);
        labels.push((duration, pair, float));
    }
    let h = 208.0;
    // The row pitch is a multiple of the port spacing. Stagger the two
    // banks of every channel to separate opposing turns.
    let pitch = 252.0;
    let mut gaps = vec![78.0; g.rows.len()];
    let mut long = 0;
    for (i, edges) in g.outgoing.iter().enumerate() {
        gaps[g.depth[i]] += 18.0 * edges.len() as f64;
        for &j in edges {
            if g.depth[j] > g.depth[i] + 1 {
                gaps[g.depth[j] - 1] += 18.0;
                long += 1;
            }
        }
    }
    let body = g.rows.len() as f64 * w + gaps[..g.rows.len() - 1].iter().sum::<f64>();
    let caption = format!("{end} · {}", d.written(finish));
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, body.max(f.width(&caption, NAME)));
    let rows = g.rows.iter().map(Vec::len).max().unwrap();
    let mut left = (width - body) / 2.0;
    let mut channels = Vec::new();
    let mut boxes = vec![Rect::new(0.0, 0.0, w, h); d.nodes.len()];
    let first = top + long as f64 * 24.0;
    for (i, col) in g.rows.iter().enumerate() {
        let start = first + (rows - col.len()) as f64 * pitch / 2.0;
        for (k, &id) in col.iter().enumerate() {
            boxes[id] = Rect::new(left, start + k as f64 * pitch, w, h);
        }
        channels.push(left + w + 38.0);
        left += w + gaps[i];
    }
    for edges in g.incoming.iter_mut().chain(&mut g.outgoing) {
        edges.sort_by(|&a, &b| boxes[a].y.total_cmp(&boxes[b].y));
    }
    let port = |i: usize, edges: &[usize], other: usize| {
        let k = edges.iter().position(|&id| id == other).unwrap();
        boxes[i].center().y + (k as f64 - (edges.len() - 1) as f64 / 2.0) * 28.0
    };
    let mut outside = top;
    for (i, edges) in g.outgoing.iter().enumerate() {
        for &j in edges {
            let a = Point::new(boxes[i].right(), port(i, edges, j) - 3.5);
            let b = Point::new(boxes[j].x, port(j, &g.incoming[j], i) + 3.5);
            let lane = channels[g.depth[i]];
            channels[g.depth[i]] += 18.0;
            let path = if g.depth[j] > g.depth[i] + 1 {
                let target = channels[g.depth[j] - 1];
                channels[g.depth[j] - 1] += 18.0;
                let y = outside;
                outside += 24.0;
                vec![a, Point::new(lane, a.y), Point::new(lane, y), Point::new(target, y), Point::new(target, b.y), b]
            } else if (a.y - b.y).abs() <= 7.0 {
                vec![a, Point::new(b.x, a.y)]
            } else {
                vec![a, Point::new(lane, a.y), Point::new(lane, b.y), b]
            };
            let (ink, weight) = if values[i].tight(values[j]) { (&t.accent, 3.8) } else { (&t.link, 1.8) };
            c.link_in(&Link::angular(&path, 10.0, false, false), ink, weight);
        }
    }
    for (i, r) in boxes.iter().enumerate() {
        let (duration, pair, float) = &labels[i];
        let focus = values[i].critical();
        let line = if focus { (&t.accent as &str, 2.6) } else { (&t.outline as &str, 1.5) };
        c.rect(*r, 8.0, &t.surface, Some(line));
        let x = r.x + 19.0;
        c.text(&d.nodes[i].title, Point::new(x, r.y + 34.0), NAME, &t.ink, Anchor::Start);
        c.text(duration, Point::new(x, r.y + 65.0), LABEL, &t.secondary, Anchor::Start);
        for y in [84.0, 158.0] {
            c.gap(Point::new(r.x, r.y + y), Point::new(r.right(), r.y + y), &t.frame, 1.5);
        }
        c.gap(Point::new(r.center().x, r.y + 84.0), Point::new(r.center().x, r.y + 158.0), &t.frame, 1.5);
        for (k, text) in pair.iter().enumerate() {
            c.text(
                text,
                Point::new(x + (k % 2) as f64 * w / 2.0, r.y + 111.0 + (k / 2) as f64 * 31.0),
                LABEL,
                &t.ink,
                Anchor::Start,
            );
        }
        c.text(float, Point::new(x, r.y + 190.0), LABEL, &t.ink, Anchor::Start);
        c.text(
            if focus { critical } else { slack },
            Point::new(r.right() - 19.0, r.y + 190.0),
            LABEL,
            if focus { &t.accent } else { &t.secondary },
            Anchor::End,
        );
    }
    let bottom = first + rows as f64 * pitch - (pitch - h);
    c.text(&caption, Point::new(width - MARGIN, bottom + 56.0), NAME, &t.accent, Anchor::End);
    Ok(c.finish(d, Size { width, height: bottom + MARGIN + 62.0 }))
}
