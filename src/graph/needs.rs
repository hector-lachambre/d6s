//! What the engine has to know about a diagram before it looks for a composition: the sizes of its texts, and its structure.

use super::analysis::alike_groups;
use super::layout::Frames;
use super::render::FRAME_ICON;
use super::{Drawing, Ends, Families, Hierarchy, Trunks, draw, groups_by_ends};
use crate::diagnostic::Result;
use crate::drawing::geometry::Size;
use crate::drawing::text::{self, Fonts, GROUP_TITLE, LABEL};
use crate::elements::shapes::{self, Content};
use crate::elements::{classifier, delta, label, loops, phases, pool, table};
use crate::model::{Diagram, Edge, Group, NodeId};

/// Measures a diagram and draws its best composition.
pub fn lay_out(diagram: &Diagram, fonts: &Fonts) -> Result<(Vec<Content>, Drawing)> {
    let contents = contents(diagram, fonts);
    let drawing = draw(diagram, &Needs::new(diagram, &contents, fonts))?;
    Ok((contents, drawing))
}

/// The texts of every element on their lines, and the sizes they need.
fn contents(diagram: &Diagram, fonts: &Fonts) -> Vec<Content> {
    let (tightness, limit) = (diagram.crowding(), shapes::text_limit(diagram));
    let mut contents: Vec<_> =
        diagram.nodes.iter().map(|node| shapes::measure(node, tightness, limit, fonts)).collect();
    shapes::match_decisions(diagram, &mut contents);
    table::settle(diagram, &mut contents, fonts);
    classifier::settle(diagram, &mut contents, fonts);
    delta::settle(diagram, &mut contents);
    contents
}

/// The title of a group, after the icon in the corner of a preset frame.
fn group_title(group: &Group, fonts: &Fonts) -> Size {
    let width = fonts.width(&group.title, GROUP_TITLE) + delta::title_offset(group.change);
    match group.frame {
        Some(_) => Size { width: width + FRAME_ICON + 12.0, height: FRAME_ICON },
        None => Size { width, height: GROUP_TITLE.line_height },
    }
}

/// What the elements need, measured with the real font.
#[derive(Debug, Clone)]
pub struct Needs {
    pub nodes: Vec<Size>,
    /// Whether a node keeps its own size inside its cell. The others share the size of their row and column.
    pub own_size: Vec<bool>,
    /// The empty part of each node, above what it shows.
    pub headrooms: Vec<f64>,
    pub labels: Vec<Option<Size>>,
    /// For each link, whether its label is the sign of a change without a text.
    pub bare_signs: Vec<bool>,
    /// The same labels on two lines, for the ones that can stand so beside an upright link.
    pub narrow_labels: Vec<Option<Size>>,
    /// The transitions of a state to itself: the state, and the size of the label.
    pub loops: Vec<(NodeId, Size)>,
    /// Whether a link is the outcome of a decision: its label is read before the link is followed.
    pub conditions: Vec<bool>,
    pub group_titles: Vec<Size>,
    /// The least room for the name of each phase: across the page, and down it.
    pub phase_titles: Vec<Size>,
    /// Levels of groups nested in each group.
    pub group_heights: Vec<usize>,
    pub families: Families,
    /// For each link, the groups that hold neither of its ends.
    pub foreign_groups: Vec<Vec<usize>>,
    /// For each link, the groups that hold only one of its ends.
    pub entered_groups: Vec<Vec<usize>>,
    /// Pairs of groups that play the same part, and take the same size.
    pub alike_groups: Vec<(usize, usize)>,
    pub frames: Frames,
    /// Room for the titles of the lanes: its width when they are stacked, its height when they stand side by side.
    pub lane_header: Size,
    /// Share of the usual spacing. A large diagram is tighter, so that its texts stay readable on a page.
    pub spacing: f64,
    /// Length of the symbol at both ends of a link, 0 for a plain arrow.
    pub symbol: f64,
    /// Smallest space between two elements that a link goes across, 0 for none.
    pub shortest_link: f64,
    /// Space between the last link on a side and the corner of the element.
    pub corner: f64,
    /// Space to leave between two labels when there is room, side by side and one above the other.
    pub between_labels: Size,
    /// Whether two links between the same elements have their labels on both sides of the pair, even in a narrow group.
    pub outer_labels: bool,
    pub trunks: Trunks,
    pub hierarchy: Hierarchy,
    /// The texts at both ends of the links.
    pub ends: Ends,
}

impl Needs {
    pub fn new(diagram: &Diagram, contents: &[Content], fonts: &Fonts) -> Self {
        let traits = diagram.traits();
        // From 10 to 22 elements, boxes and gaps shrink so that the texts stay readable on a page.
        let tightness = diagram.crowding();
        let limit = traits.label_limit;
        let label_style = if diagram.delta { text::label(tightness) } else { LABEL };
        let label_size = |edge: &Edge, lines: &[String]| {
            let mark = if edge.relation.is_some() && !lines.is_empty() { table::READING_MARK } else { 0.0 };
            let size = label::size(edge, lines, label_style, fonts)?;
            // The signs of a delta are taller than a line.
            let least = if diagram.delta { 2.0 * delta::LABEL_SIGN } else { 0.0 };
            Some(Size { width: size.width + mark, height: size.height.max(least) })
        };
        let label = |edge: &Edge| {
            let lines = edge.label.as_ref().map(|label| text::label_lines(label, limit, fonts));
            label_size(edge, &lines.unwrap_or_default())
        };
        let narrow_label = |edge: &Edge| label_size(edge, &text::narrow_label(edge.label.as_ref()?, limit, fonts)?);
        let titles: Vec<_> = if traits.lanes {
            diagram.groups.iter().map(|lane| pool::measure_title(lane, fonts)).collect()
        } else {
            diagram.groups.iter().map(|group| group_title(group, fonts)).collect()
        };
        Self {
            nodes: contents.iter().map(|content| content.size).collect(),
            own_size: diagram.nodes.iter().map(shapes::keeps_own_size).collect(),
            headrooms: (diagram.nodes.iter().zip(contents))
                .map(|(node, content)| shapes::headroom(node, content.size))
                .collect(),
            labels: diagram.edges().map(label).collect(),
            bare_signs: diagram.edges().map(Edge::has_bare_sign).collect(),
            narrow_labels: diagram.edges().map(narrow_label).collect(),
            loops: loops::loops(diagram, label),
            conditions: diagram.edges().map(|edge| shapes::is_decision(diagram, edge.from)).collect(),
            lane_header: if traits.lanes { pool::measure_header(&titles) } else { Size::default() },
            group_titles: titles,
            phase_titles: diagram.phases.iter().map(|phase| phases::measure(phase, fonts)).collect(),
            group_heights: (0..diagram.groups.len()).map(|group| diagram.group_height(group)).collect(),
            families: Families::new(diagram),
            foreign_groups: groups_by_ends(diagram, 0),
            entered_groups: groups_by_ends(diagram, 1),
            alike_groups: if traits.weights.alike_groups { alike_groups(diagram) } else { Vec::new() },
            frames: traits.frames,
            spacing: 1.0 - 0.35 * tightness,
            between_labels: traits.between_labels,
            outer_labels: traits.outer_labels,
            trunks: Trunks::new(diagram),
            hierarchy: Hierarchy::new(diagram),
            ends: Ends::new(diagram, fonts),
            symbol: traits.symbol,
            shortest_link: if diagram.delta { delta::SHORTEST_LINK } else { 0.0 },
            // A sign or a number stands on a corner of the elements.
            corner: if diagram.delta || diagram.nodes.iter().any(|node| node.number.is_some()) {
                delta::CORNER
            } else if traits.trunk.is_some() {
                // A classifier takes links up to its rounded corners.
                16.0
            } else {
                28.0
            },
        }
    }
    pub fn widest_label(&self) -> f64 {
        self.labels.iter().flatten().map(|label| label.width).fold(0.0, f64::max)
    }
}
