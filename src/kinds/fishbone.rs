//! Alternate categories on either side of the spine. Each pair gets a separate column.
use super::Kind;
use super::shared::boards::{self, Records};
use crate::diagnostic::{Diagnostic, Result};
use crate::drawing::geometry::{Point, Rect, Size};
use crate::drawing::svg::{Anchor, Canvas, Link, MARGIN};
use crate::drawing::text::{Fonts, LABEL, NAME};
use crate::drawing::theme::Theme;
use crate::language::grammar::*;
use crate::model::{Diagram, Node, NodeId};

pub static KIND: Kind = Kind {
    name: "fishbone",
    help: "Possible causes of an observed effect, grouped by category",
    page: include_str!("../../docs/kinds/fishbone.md"),
    grammar: Grammar {
        aliases: &["ishikawa"],
        options: &[SUBTITLE, LANGUAGE, THEME, LEGEND_HIGHLIGHT],
        keywords: &[&[
            own("effect", "effect late \"Late delivery\"", "The observed effect", &[], |b, s| {
                boards::record(b, s, "effect", &[])
            }),
            own("category", "category tools { ... }", "One group of possible causes", &[HIGHLIGHT], |b, s| {
                boards::column(b, s, "category", &["cause"], &[])
            }),
            own("cause", "cause printer \"Printer queue\"", "One possible cause", &[], |b, s| {
                boards::record(b, s, "cause", &[])
            }),
        ]],
        link: None,
        finish: |b| boards::resolve(&mut b.diagram, Fishbone::read),
        ..Grammar::GRAPH
    },
    render: Some(render),
    ..Kind::GRAPH
};

struct Fishbone {
    effect: NodeId,
    categories: Vec<Category>,
}

struct Category {
    node: NodeId,
    causes: Vec<NodeId>,
}

impl Fishbone {
    fn read(diagram: &Diagram, records: &Records) -> Result<Self> {
        records.check_nesting(diagram, "category", "cause")?;
        let &[effect] = records.ids("effect").as_slice() else {
            return Err(Diagnostic::new("a fishbone needs exactly one effect").help("add a single `effect`"));
        };
        let categories = records.named("category").into_iter().map(|category| {
            let causes: Vec<_> = records.children(diagram, category).map(|cause| cause.id).collect();
            if causes.is_empty() {
                return Err(Diagnostic::at(diagram.nodes[category.id].span, "a category needs a cause")
                    .help("write a `cause` inside the braces"));
            }
            Ok(Category { node: category.id, causes })
        });
        Ok(Self { effect, categories: categories.collect::<Result<_>>()? })
    }
}

const CAUSE_LIMIT: f64 = 188.0;
const EFFECT_LIMIT: f64 = 180.0;
const NARROWEST_TAG: f64 = 116.0;
const TAG_HEIGHT: f64 = 56.0;
const SHORTEST_BONE: f64 = 136.0;
/// Between a bone and the text of a cause, and the part of it that the line leaves empty beside the text.
const TWIG: f64 = 42.0;
const TWIG_GAP: f64 = 12.0;
/// Between two pairs of categories.
const PAIR_GAP: f64 = 26.0;

/// Horizontal run of a bone for one unit of height: it makes 60 degrees with the spine.
fn slope() -> f64 {
    1.0 / 3.0_f64.sqrt()
}

/// A category with the places of its causes, from its tag to the spine.
struct Bone<'a> {
    node: &'a Node,
    causes: Vec<Cause>,
    length: f64,
}

struct Cause {
    lines: Vec<String>,
    /// The middle of its text, from the tag.
    at: f64,
    /// From the end of its text to the bone.
    clearance: f64,
}

impl<'a> Bone<'a> {
    fn new(category: &Category, diagram: &'a Diagram, fonts: &Fonts) -> Self {
        let mut length = 12.0;
        let causes = category.causes.iter().map(|&cause| {
            let lines = fonts.wrap(&diagram.nodes[cause].title, LABEL, CAUSE_LIMIT);
            let height = lines.len() as f64 * LABEL.line_height + 24.0;
            let at = length + height / 2.0;
            length += height;
            // The bone slopes along the whole height of the text.
            let clearance = TWIG + LABEL.rise(lines.len()) * slope() / 2.0;
            Cause { lines, at, clearance }
        });
        Self { node: &diagram.nodes[category.node], causes: causes.collect(), length: length + 16.0 }
    }

    /// How far its causes go on the left of its tag.
    fn overhang(&self, fonts: &Fonts) -> f64 {
        let reach = |cause: &Cause| fonts.widest(&cause.lines, LABEL) + cause.clearance + 10.0;
        self.causes.iter().map(reach).fold(0.0, f64::max)
    }

    /// Draws the bone from its tag to the spine.
    fn draw(&self, canvas: &mut Canvas, (tag, joint): (Point, Point), tag_width: f64, is_above: bool) {
        let theme = canvas.theme;
        let highlighted = self.node.highlighted;
        let color = if highlighted { &theme.accent } else { &theme.link };
        canvas.gap(tag, joint, color, if highlighted { 4.0 } else { 2.5 });
        // The bone below shares this joint. Its dot would hide the one of a highlighted category.
        if highlighted || is_above {
            canvas.ellipse(Rect::centered(joint, 11.0, 11.0), color);
        }
        let away = if is_above { -TAG_HEIGHT / 2.0 } else { TAG_HEIGHT / 2.0 };
        let center = Point::new(tag.x, tag.y + away);
        let (fill, ink) = if highlighted { (&theme.accent, &theme.on_accent) } else { (&theme.shape, &theme.ink) };
        canvas.rect(Rect::centered(center, tag_width, TAG_HEIGHT), 8.0, fill, None);
        canvas.text(&self.node.title, Point::new(center.x, center.y + NAME.drop()), NAME, ink, Anchor::Middle);
        for cause in &self.causes {
            let at = tag.lerp(joint, cause.at / self.length);
            let end = at.x - cause.clearance;
            canvas.gap(Point::new(end + TWIG_GAP, at.y), at, color, 1.8);
            canvas.centered(&cause.lines, Point::new(end, at.y), LABEL, &theme.ink, Anchor::End);
        }
    }
}

fn render(diagram: &Diagram, theme: &Theme, fonts: &Fonts) -> Result<String> {
    let Fishbone { effect, categories } = diagram.content.get();
    let outcome = fonts.wrap(&diagram.nodes[*effect].title, NAME, EFFECT_LIMIT);
    let outcome_size =
        Size { width: fonts.widest(&outcome, NAME) + 52.0, height: outcome.len() as f64 * NAME.line_height + 48.0 };
    let bones: Vec<_> = categories.iter().map(|category| Bone::new(category, diagram, fonts)).collect();
    let tag = bones.iter().map(|bone| fonts.width(&bone.node.title, NAME)).fold(NARROWEST_TAG, f64::max) + 40.0;
    let overhang = bones.iter().map(|bone| bone.overhang(fonts)).fold(tag / 2.0, f64::max);
    let reach = bones.iter().map(|bone| bone.length).fold(SHORTEST_BONE, f64::max);
    let run = reach * slope();
    let pitch = overhang + run.max(tag / 2.0) + PAIR_GAP;
    let spine = pitch * bones.len().div_ceil(2) as f64 + PAIR_GAP;

    let mut canvas = Canvas::new(theme, fonts);
    let (width, top) = canvas.header(diagram, spine + outcome_size.width);
    let left = (width - spine - outcome_size.width) / 2.0;
    let y = top + (reach + TAG_HEIGHT + 4.0).max(outcome_size.height / 2.0);
    let head = Point::new(left + spine, y);
    canvas.link(&Link::angular(&[Point::new(left, y), head], 0.0, false, false));
    for (i, bone) in bones.iter().enumerate() {
        let is_above = i % 2 == 0;
        let x = left + pitch * (i / 2) as f64 + overhang;
        let tag_y = if is_above { y - reach } else { y + reach };
        bone.draw(&mut canvas, (Point::new(x, tag_y), Point::new(x + run, y)), tag, is_above);
    }
    draw_effect(
        &mut canvas,
        &outcome,
        Rect::new(head.x, y - outcome_size.height / 2.0, outcome_size.width, outcome_size.height),
    );
    let below = if bones.len() == 1 { 0.0 } else { reach + TAG_HEIGHT };
    let bottom = y + below.max(outcome_size.height / 2.0);
    Ok(canvas.finish(diagram, Size { width, height: bottom + MARGIN }))
}

fn draw_effect(canvas: &mut Canvas, outcome: &[String], area: Rect) {
    let theme = canvas.theme;
    canvas.rect(area, 12.0, &theme.accent, None);
    let first = Point::new(area.center().x, area.y + 46.0);
    canvas.lines(outcome, first, NAME, &theme.on_accent, Anchor::Middle);
}
