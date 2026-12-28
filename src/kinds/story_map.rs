//! Activities run from left to right. Stories are stacked in their named release slice.
use std::collections::BTreeMap;

use super::Kind;
use super::shared::boards::{self, Records};
use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, MARGIN, num};
use crate::drawing::text::{Fonts, LABEL, NAME};
use crate::drawing::theme::Theme;
use crate::language::grammar::*;
use crate::language::source::Choice;
use crate::model::{Diagram, NodeId};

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
        finish: |b| boards::resolve(&mut b.diagram, StoryMap::read),
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

struct StoryMap {
    /// The slices of the map, from the first one down.
    releases: Vec<NodeId>,
    activities: Vec<Activity>,
}

struct Activity {
    node: NodeId,
    step: String,
    stories: Vec<Story>,
}

struct Story {
    node: NodeId,
    /// The rank of its release.
    release: usize,
}

impl StoryMap {
    fn read(diagram: &Diagram, records: &Records) -> Result<Self> {
        records.check_nesting(diagram, "activity", "story")?;
        let releases = records.ids("release");
        let stories = records.named("story");
        if releases.is_empty() || stories.is_empty() {
            return Err(Diagnostic::new("a story map needs releases and stories")
                .help("declare a release and assign a story to it"));
        }
        let mut ranks = BTreeMap::new();
        for story in stories {
            let (name, span) = story.options.value("release").expect("a story has a release");
            let rank = releases.iter().position(|&release| diagram.nodes[release].name == name).ok_or_else(|| {
                Diagnostic::at(span, format!("`{name}` is not a release")).help(format!("declare `release {name}`"))
            })?;
            ranks.insert(story.id, rank);
        }
        let activities = records.named("activity").into_iter().map(|activity| {
            let stories = records.children(diagram, activity);
            Activity {
                node: activity.id,
                step: activity.text("step"),
                stories: stories.map(|story| Story { node: story.id, release: ranks[&story.id] }).collect(),
            }
        });
        Ok(Self { activities: activities.collect(), releases })
    }
}

const NARROWEST_COLUMN: f64 = 184.0;
/// Room on both sides of the texts of a column, and around the text of a card.
const COLUMN_PADDING: f64 = 56.0;
const CARD_PADDING: f64 = 54.0;
/// The widest line of a story when nothing asks for more.
const STORY_LIMIT: f64 = 194.0;
/// Between a card and the edge of its column.
const INSET: f64 = 6.0;
/// The activities and their steps, over the first release.
const ACTIVITIES: f64 = 120.0;
const RELEASE_TITLE: f64 = 84.0;
const CARD_GAP: f64 = 12.0;

struct Board<'a> {
    diagram: &'a Diagram,
    map: &'a StoryMap,
    width: f64,
    /// The left side of the first column, and the width of each one.
    left: f64,
    column: f64,
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let map: &StoryMap = diagram.content.get();
    let titles = map.releases.iter().map(|&release| fonts.width(&diagram.nodes[release].title, NAME));
    let gutter = titles.fold(0.0, f64::max) + 32.0;
    let column = column_width(diagram, map, fonts);
    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, gutter + column * map.activities.len() as f64);
    let board = Board { diagram, map, width, left: MARGIN + gutter, column };
    board.draw_activities(&mut canvas, top);
    let mut y = top + ACTIVITIES;
    for release in 0..map.releases.len() {
        y = board.draw_release(&mut canvas, release, y);
    }
    Ok(canvas.finish(diagram, Size { width, height: y + MARGIN - 18.0 }))
}

fn column_width(diagram: &Diagram, map: &StoryMap, fonts: &Fonts) -> f64 {
    let title = |node: NodeId| &diagram.nodes[node].title;
    let texts = map.activities.iter().map(|activity| {
        let stories = activity.stories.iter();
        let widest = stories.map(|story| fonts.widest(&fonts.wrap(title(story.node), LABEL, STORY_LIMIT), LABEL));
        widest.fold(fonts.width(title(activity.node), NAME).max(fonts.width(&activity.step, LABEL)), f64::max)
    });
    texts.fold(NARROWEST_COLUMN, f64::max) + COLUMN_PADDING
}

impl Board<'_> {
    fn center(&self, column: usize) -> f64 {
        self.left + self.column * (column as f64 + 0.5)
    }

    /// The place of a card in its column.
    fn card(&self, column: usize, y: f64, height: f64) -> Rect {
        Rect::new(self.center(column) - self.column / 2.0 + INSET, y, self.column - 2.0 * INSET, height)
    }

    fn draw_activities(&self, canvas: &mut Canvas, top: f64) {
        let theme = canvas.theme;
        for (i, activity) in self.map.activities.iter().enumerate() {
            let title = &self.diagram.nodes[activity.node].title;
            canvas.rect(self.card(i, top, 58.0), 8.0, &theme.shape, None);
            canvas.text(title, Point::new(self.center(i), top + 37.0), NAME, &theme.ink, Anchor::Middle);
            let below = Point::new(self.center(i), top + 94.0);
            canvas.text(&activity.step, below, LABEL, &theme.secondary, Anchor::Middle);
        }
    }

    /// Draws a slice of the map from `top` down, and returns the top of the next one.
    fn draw_release(&self, canvas: &mut Canvas, release: usize, top: f64) -> f64 {
        let theme = canvas.theme;
        let right = self.width - MARGIN;
        if release == 0 {
            canvas.gap(Point::new(MARGIN, top), Point::new(right, top), &theme.link, 2.0);
        } else {
            let line = format!("M{} {}H{}", num(MARGIN), num(top), num(right));
            canvas.dashes(&line, &theme.outline, 1.5, (9.0, 7.0));
        }
        let title = &self.diagram.nodes[self.map.releases[release]].title;
        canvas.text(title, Point::new(MARGIN, top + 54.0), NAME, &theme.ink, Anchor::Start);
        let mut bottom = top + RELEASE_TITLE;
        for (i, activity) in self.map.activities.iter().enumerate() {
            let mut y = top + 18.0;
            for story in activity.stories.iter().filter(|story| story.release == release) {
                y = self.draw_story(canvas, story, i, y) + CARD_GAP;
            }
            bottom = bottom.max(y);
        }
        bottom + 6.0
    }

    /// Draws a card, and returns its bottom.
    fn draw_story(&self, canvas: &mut Canvas, story: &Story, column: usize, y: f64) -> f64 {
        let theme = canvas.theme;
        let node = &self.diagram.nodes[story.node];
        let lines = canvas.fonts.wrap(&node.title, LABEL, self.column - CARD_PADDING);
        let card = self.card(column, y, lines.len() as f64 * LABEL.line_height + 36.0);
        let (fill, ink) =
            if node.highlighted { (&theme.accent, &theme.on_accent) } else { (&theme.surface, &theme.ink) };
        canvas.rect(card, 8.0, fill, Some((&theme.frame, 1.5)));
        canvas.lines(&lines, Point::new(self.center(column), y + 36.0), LABEL, ink, Anchor::Middle);
        card.bottom()
    }
}
