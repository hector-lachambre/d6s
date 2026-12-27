//! Activities run from left to right. Stories are stacked in their named release slice.
use super::{Kind, boards};
use crate::diagnostic::{Diagnostic, Result};
use crate::geometry::{Point, Rect, Size};
use crate::grammar::*;
use crate::model::Diagram;
use crate::source::Choice;
use crate::svg::{Anchor, Canvas, MARGIN, num};
use crate::text::{Fonts, LABEL, NAME};
use crate::theme::Theme;

pub static KIND: Kind = Kind {
    name: "story-map",
    help: "User activities in order, sliced by release",
    page: include_str!("../../docs/kinds/story-map.md"),
    grammar: Grammar {
        options: &[SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[
            own("release", "release pilot \"Pilot\"", "One horizontal slice of the map", &[], |b, s| {
                boards::record(b, s, "release", &[])
            }),
            own(
                "activity",
                "activity find [step: \"Find a title\"] { ... }",
                "One user activity and the step it represents",
                &[Choice::text("step", "What the user does")],
                |b, s| boards::column(b, s, "activity", &["story"], &["step"]),
            ),
            own(
                "story",
                "story search [release: pilot]",
                "A story planned for a named release",
                &[HIGHLIGHT, Choice::name("release", "pilot", "A declared release")],
                |b, s| boards::record(b, s, "story", &["release"]),
            ),
        ]],
        link: None,
        finish: |b| {
            boards::validate(b, "activity", "story")?;
            let d = &b.diagram;
            let releases = boards::named(d, "release");
            if releases.is_empty() || !d.records.iter().any(|r| r.word == "story") {
                return Err(Diagnostic::at(b.header, "a story map needs releases and stories")
                    .help("declare a release and assign a story to it"));
            }
            for story in boards::named(d, "story") {
                let (name, span) = story.options.value("release").unwrap();
                if !releases.iter().any(|r| d.nodes[r.id].name == name) {
                    return Err(Diagnostic::at(span, format!("`{name}` is not a release"))
                        .help(format!("declare `release {name}`")));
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
    let releases = boards::named(d, "release");
    let activities = boards::named(d, "activity");
    let gutter = releases.iter().map(|r| f.width(&d.nodes[r.id].title, NAME)).fold(0.0, f64::max) + 32.0;
    let col = activities
        .iter()
        .map(|a| f.width(&d.nodes[a.id].title, NAME).max(f.width(&a.text("step"), LABEL)))
        .chain(boards::named(d, "story").iter().map(|r| f.widest(&f.wrap(&d.nodes[r.id].title, LABEL, 194.0), LABEL)))
        .fold(184.0, f64::max)
        + 56.0;
    let mut c = Canvas::new(t, f);
    let (width, top) = c.header(d, gutter + col * activities.len() as f64);
    let x = |i: usize| MARGIN + gutter + col * (i as f64 + 0.5);
    for (i, a) in activities.iter().enumerate() {
        c.rect(Rect::new(x(i) - col / 2.0 + 6.0, top, col - 12.0, 58.0), 8.0, &t.shape, None);
        c.text(&d.nodes[a.id].title, Point::new(x(i), top + 37.0), NAME, &t.ink, Anchor::Middle);
        c.text(&a.text("step"), Point::new(x(i), top + 94.0), LABEL, &t.secondary, Anchor::Middle);
    }
    let mut y = top + 120.0;
    for (row, r) in releases.into_iter().enumerate() {
        let release = &d.nodes[r.id];
        if row == 0 {
            c.gap(Point::new(MARGIN, y), Point::new(width - MARGIN, y), &t.link, 2.0);
        } else {
            c.dashes(&format!("M{} {}H{}", num(MARGIN), num(y), num(width - MARGIN)), &t.outline, 1.5, (9.0, 7.0));
        }
        c.text(&release.title, Point::new(MARGIN, y + 54.0), NAME, &t.ink, Anchor::Start);
        let mut bottom = y + 84.0;
        for (i, a) in activities.iter().enumerate() {
            let mut cursor = y + 18.0;
            for story in boards::children(d, a).filter(|s| s.text("release") == release.name) {
                let node = &d.nodes[story.id];
                let lines = f.wrap(&node.title, LABEL, col - 54.0);
                let h = lines.len() as f64 * LABEL.line_height + 36.0;
                let (fill, ink) = if node.highlighted { (&t.accent, &t.on_accent) } else { (&t.surface, &t.ink) };
                c.rect(Rect::new(x(i) - col / 2.0 + 6.0, cursor, col - 12.0, h), 8.0, fill, Some((&t.frame, 1.5)));
                c.lines(&lines, Point::new(x(i), cursor + 36.0), LABEL, ink, Anchor::Middle);
                cursor += h + 12.0;
            }
            bottom = bottom.max(cursor);
        }
        y = bottom + 6.0;
    }
    Ok(c.finish(d, Size { width, height: y + MARGIN - 18.0 }))
}
