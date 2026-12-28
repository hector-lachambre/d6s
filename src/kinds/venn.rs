//! Two or three sets and what they share. The circles have the same size: their areas say nothing.
use super::Kind;
use super::shared::boards::{self, Record, Records};
use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, MARGIN, num};
use crate::drawing::text::{Fonts, LABEL, NAME};
use crate::drawing::theme::Theme;
use crate::language::grammar::*;
use crate::language::source::Choice;
use crate::model::{Diagram, NodeId};

const SETS: &[Choice] = &[HIGHLIGHT, Choice::names("sets", "a, b", "Two or three sets that share the label")];

pub static KIND: Kind = Kind {
    name: "venn",
    help: "Intersections between two or three sets",
    page: include_str!("../../docs/kinds/venn.md"),
    grammar: Grammar {
        options: &[SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[
            own(
                "set",
                "set craft [only: \"Joinery\"]",
                "A set with an optional exclusive label",
                &[Choice::text("only", "Label for the part of this set outside all others")],
                |b, s| boards::record(b, s, "set", &[]),
            ),
            own("overlap", "overlap shared [sets: a, b]", "A named intersection", SETS, |b, s| {
                boards::record(b, s, "overlap", &["sets"])
            }),
        ]],
        link: None,
        finish: |b| boards::resolve(&mut b.diagram, Venn::read),
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

struct Venn {
    sets: Vec<NodeId>,
    /// What each combination of sets holds. Bit `i` of a rank selects the set `i`.
    regions: [Region; 8],
}

#[derive(Default)]
struct Region {
    label: String,
    highlighted: bool,
}

impl Venn {
    fn read(diagram: &Diagram, records: &Records) -> Result<Self> {
        let sets = records.ids("set");
        if !(2..=3).contains(&sets.len()) {
            return Err(Diagnostic::new("a Venn diagram needs two or three sets").help("declare each set once"));
        }
        let mut regions: [Region; 8] = Default::default();
        for (i, &set) in sets.iter().enumerate() {
            regions[1 << i].label = records.get(set).text("only");
        }
        for overlap in records.named("overlap") {
            let node = &diagram.nodes[overlap.id];
            let shared = shared(diagram, &sets, overlap)?;
            if shared.count_ones() < 2 || !regions[shared].label.is_empty() {
                return Err(Diagnostic::at(node.span, "an overlap needs a unique combination of at least two sets")
                    .help("give each intersection one label"));
            }
            regions[shared] = Region { label: node.title.clone(), highlighted: node.highlighted };
        }
        Ok(Self { sets, regions })
    }
}

/// The combination of sets that an overlap names.
fn shared(diagram: &Diagram, sets: &[NodeId], overlap: &Record) -> Result<usize> {
    let mut shared = 0;
    for (name, span) in overlap.options.names("sets", SETS) {
        let set = sets
            .iter()
            .position(|&set| diagram.nodes[set].name == name)
            .ok_or_else(|| Diagnostic::at(span, format!("unknown set `{name}`")).help("use a declared set"))?;
        if shared & (1 << set) != 0 {
            return Err(Diagnostic::at(span, "repeated set").help("name each set once"));
        }
        shared |= 1 << set;
    }
    Ok(shared)
}

const LABEL_LIMIT: f64 = 134.0;
/// Distance between the centres of two circles, in radii.
const SPREAD: f64 = 1.2;
/// Smallest radius, for two and three sets.
const RADIUS: [f64; 2] = [222.0, 192.0];
/// Room above the circles, for the titles of the first two.
const TITLES: f64 = 46.0;

/// The circles on the page. Places are in radii, from the middle of the first two centres.
struct Circles {
    middle: Point,
    radius: f64,
    has_three: bool,
}

impl Circles {
    fn at(&self, x: f64, y: f64) -> Point {
        Point::new(self.middle.x + self.radius * x, self.middle.y + self.radius * (1.0 + y))
    }

    /// How far the third circle is under the others: the centres form an equilateral triangle.
    fn rise(&self) -> f64 {
        if self.has_three { SPREAD / 2.0 * 3.0_f64.sqrt() } else { 0.0 }
    }

    fn centers(&self) -> [Point; 3] {
        [self.at(-SPREAD / 2.0, 0.0), self.at(SPREAD / 2.0, 0.0), self.at(0.0, self.rise())]
    }

    /// The middle of each region, by combination of sets.
    fn regions(&self) -> [Point; 8] {
        let (side, up, shared) = if self.has_three { (0.94, -0.20, -0.28) } else { (1.0, 0.0, 0.0) };
        [
            self.at(0.0, 0.0),
            self.at(-side, up),
            self.at(side, up),
            self.at(0.0, shared),
            self.at(0.0, 1.43),
            self.at(-0.54, 0.66),
            self.at(0.54, 0.66),
            self.at(0.0, self.rise() / 3.0),
        ]
    }
}

type Label = (Vec<String>, bool);

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let Venn { sets, regions } = diagram.content.get();
    let titles: Vec<&str> = sets.iter().map(|&set| diagram.nodes[set].title.as_str()).collect();
    let labels: Vec<Label> =
        regions.iter().map(|region| (fonts.wrap(&region.label, LABEL, LABEL_LIMIT), region.highlighted)).collect();
    let radius = radius(&titles, &labels, fonts);
    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, (2.0 + SPREAD) * radius);
    let circles = Circles { middle: Point::new(width / 2.0, top + TITLES), radius, has_three: sets.len() == 3 };
    for (i, title) in titles.into_iter().enumerate() {
        draw_circle(&mut canvas, circles.centers()[i], radius, i, title);
        let y = if i == 2 { circles.centers()[i].y + radius + 40.0 } else { top + 22.0 };
        canvas.text(title, Point::new(circles.centers()[i].x, y), NAME, &theme.ink, Anchor::Middle);
    }
    for (label, middle) in labels.iter().zip(circles.regions()) {
        draw_label(&mut canvas, label, middle);
    }
    let bottom = circles.at(0.0, circles.rise() + 1.0).y + if circles.has_three { 48.0 } else { 0.0 };
    Ok(canvas.finish(diagram, Size { width, height: bottom + MARGIN }))
}

/// The smallest one that keeps each title over its circle, and each label in its region.
fn radius(titles: &[&str], labels: &[Label], fonts: &Fonts) -> f64 {
    let has_three = titles.len() == 3;
    let under_titles = titles.iter().map(|title| (fonts.width(title, NAME) + 34.0) / SPREAD);
    let around_labels = labels.iter().enumerate().map(|(sets, (lines, highlighted))| {
        // The part of a region that a label can take, in radii.
        let room = if !has_three || sets.count_ones() == 1 { 0.38 } else { 0.29 };
        let diagonal = fonts.widest(lines, LABEL).hypot(lines.len() as f64 * LABEL.line_height);
        (diagonal / 2.0 + if *highlighted { 20.0 } else { 9.0 }) / room
    });
    under_titles.chain(around_labels).fold(RADIUS[usize::from(has_three)], f64::max)
}

fn draw_circle(canvas: &mut Canvas, center: Point, radius: f64, set: usize, title: &str) {
    let theme = canvas.theme;
    let (x, y, radius, diameter) = (num(center.x - radius), num(center.y), num(radius), num(radius * 2.0));
    let circle = format!("M{x} {y}a{radius} {radius} 0 1 1 {diameter} 0a{radius} {radius} 0 1 1 -{diameter} 0Z");
    let color = [&theme.accent, &theme.symbol, &theme.link][set];
    canvas.veil(&circle, (color, 0.055), None, title);
    canvas.path(&circle, "none", Some((color, 2.5)));
}

fn draw_label(canvas: &mut Canvas, (lines, highlighted): &Label, middle: Point) {
    let theme = canvas.theme;
    if *highlighted {
        let width = canvas.fonts.widest(lines, LABEL) + 28.0;
        let area = Rect::centered(middle, width, lines.len() as f64 * LABEL.line_height + 16.0);
        canvas.rect(area, 9.0, &theme.accent, None);
    }
    canvas.centered(lines, middle, LABEL, if *highlighted { &theme.on_accent } else { &theme.ink }, Anchor::Middle);
}
