//! Paints a laid out graph.

use super::ends::{self, Ends, Joined};
use super::{BEND_RADIUS, Drawing, Path, Trunks, lanes};
use crate::drawing::geometry::{Point, Rect, Size, crossing, length};
use crate::drawing::svg::{Anchor, Canvas, LINK_WIDTH, Link, MARGIN, OUTLINE_WIDTH, num};
use crate::drawing::text::{self, Fonts, GROUP_TITLE, LABEL, NAME, Style, label_lines, narrow_label};
use crate::drawing::theme::Theme;
use crate::elements::phases::Brackets;
use crate::elements::shapes::{self, Content, DIAMOND_BOX, DIAMOND_CORNERS, ICON, LID, Paint, is_frameless};
use crate::elements::{classifier, delta, label, loops, numbers, pool, table};
use crate::model::{Change, Diagram, Edge, Group, GroupId, Node, NodeId, Role};

const FRAME_RADIUS: f64 = 32.0;
const FRAME_WIDTH: f64 = 1.5;
/// The icon in the corner of an AWS group.
pub const FRAME_ICON: f64 = 36.0;
/// Opening of a frame where a link goes through.
const DOORWAY: f64 = 24.0;
/// Space left on each side of a link that passes over another.
pub const BRIDGE: f64 = 8.0;
/// Height of a capital letter of a name.
const CAP_HEIGHT: f64 = 16.0;
/// Space between the bottom of an icon and the baseline of the name.
const ICON_LIFT: f64 = 30.0;
/// Empty border of an icon, as a share of its size.
const ICON_INSET: f64 = 0.12;
/// Space between the baseline of a name and the one of its description.
const DESCRIPTION_DROP: f64 = 27.0;

/// A laid out graph, moved to its place on the page.
struct Painter<'a> {
    diagram: &'a Diagram,
    drawing: Drawing,
    edges: Vec<&'a Edge>,
    theme: &'a Theme,
    fonts: &'a Fonts,
}

pub fn render(
    diagram: &Diagram,
    drawing: &Drawing,
    contents: &[Content],
    theme: &Theme,
    fonts: &Fonts,
    interactive: bool,
) -> String {
    let mut canvas = Canvas::new(theme, fonts).interactive(interactive);
    let flow = lanes::flow_of(diagram, &drawing.cells);
    let brackets = flow.map(|flow| Brackets::new(diagram, &drawing.nodes, &drawing.phases, flow, fonts));
    let room = brackets.as_ref().map_or(Point::new(0.0, 0.0), |brackets| brackets.room(fonts));
    let size = Size { width: drawing.size.width + room.x, height: drawing.size.height + room.y };
    let (width, top) = canvas.header(diagram, size.width);
    let shift = Point::new(((width - size.width) / 2.0).round() + room.x, top + room.y);
    let drawing = drawing.clone().translated(shift);
    let painter = Painter { diagram, drawing, edges: diagram.edges().collect(), theme, fonts };

    if let (Some(flow), Some(brackets)) = (flow, brackets) {
        brackets.draw(&mut canvas, shift);
        pool::draw_lanes(&mut canvas, &painter.drawing.groups, painter.drawing.lane_header, flow);
    }
    painter.draw_frames(&mut canvas);
    let backdrop = |point: Point| painter.backdrop(point);
    open_doorways(&mut canvas, &painter.drawing, &backdrop);
    if diagram.traits().trunk.is_some() {
        paint_joined(&mut canvas, diagram, &painter.drawing, &backdrop);
    } else {
        painter.draw_links(&mut canvas);
    }
    for (id, content) in contents.iter().enumerate() {
        painter.draw_node(&mut canvas, id, content);
    }
    if let Some(flow) = flow {
        pool::draw_titles(&mut canvas, &diagram.groups, &painter.drawing.titles, flow);
    }
    painter.draw_titles(&mut canvas);
    let ends = Ends::new(diagram, fonts);
    for (link, (edge, path)) in painter.edges.iter().zip(&painter.drawing.links).enumerate() {
        canvas.edge_label(link, |canvas| ends::write(canvas, &ends, link, edge, path.points()));
    }
    painter.draw_labels(&mut canvas);
    painter.draw_loops(&mut canvas);
    canvas.finish(diagram, Size { width, height: top + size.height + MARGIN })
}

impl<'a> Painter<'a> {
    /// The groups with a frame of their own: the lanes of a pool have none.
    fn framed(&self) -> impl Iterator<Item = (GroupId, &'a Group)> + use<'a> {
        let has_lanes = self.diagram.traits().lanes;
        self.diagram.groups.iter().enumerate().filter(move |_| !has_lanes)
    }

    fn draw_frames(&self, canvas: &mut Canvas) {
        let theme = self.theme;
        for (id, group) in self.framed() {
            let area = self.drawing.groups[id];
            if let Some(preset) = group.frame {
                let usual = preset.color.unwrap_or(&theme.ink);
                let color = group.change.map_or(usual, |change| delta::color(change, theme));
                canvas.frame(area, color, preset.stroke);
            } else {
                let usual = (theme.frame.as_str(), FRAME_WIDTH);
                let stroke = group.change.map_or(usual, |change| delta::frame_stroke(change, theme));
                canvas.rect(area, FRAME_RADIUS, theme.group(self.diagram.group_depth(id)), Some(stroke));
            }
        }
    }

    /// The color behind a point.
    fn backdrop(&self, point: Point) -> &'a str {
        // The preset frames of a group have no fill.
        let is_filled = |group: usize| self.diagram.groups[group].frame.is_none();
        let frames = self.drawing.groups.iter().enumerate();
        let mut around = frames.filter(|(group, frame)| is_filled(*group) && frame.contains(point));
        // Nested groups come after the group that holds them.
        let innermost = around.next_back();
        innermost.map_or(&self.theme.canvas, |(group, _)| self.theme.group(self.diagram.group_depth(group)))
    }

    /// The color and the width of a link.
    fn stroke(&self, edge: &Edge) -> (String, f64) {
        if self.diagram.delta { delta::link_stroke(edge, self.theme) } else { (self.theme.link.clone(), LINK_WIDTH) }
    }

    /// Draws the links from the most winding one to the straightest one, which passes over the others.
    fn draw_links(&self, canvas: &mut Canvas) {
        let links = &self.drawing.links;
        let mut order: Vec<usize> = (0..links.len()).collect();
        order.sort_by_key(|&link| (std::cmp::Reverse(winding(&links[link])), std::cmp::Reverse(link)));
        let backdrop = |point: Point| self.backdrop(point);
        for (rank, &link) in order.iter().enumerate() {
            for &under in &order[..rank] {
                bridge(canvas, links[link].points(), links[under].points(), &backdrop);
            }
            let edge = self.edges[link];
            let (color, width) = self.stroke(edge);
            canvas.edge(link, self.diagram, [(edge.from, edge.to)], |canvas| match &links[link] {
                Path::Angular(corners) => {
                    let line = Link::angular(corners, BEND_RADIUS, edge.dashed, edge.both_ways);
                    canvas.link_in(&line, &color, width);
                }
                Path::Curve(points) => {
                    canvas.link_in(&Link::curve(points, edge.dashed, edge.both_ways), &color, width);
                }
                Path::Relation(corners) => {
                    let relation = edge.relation.expect("entities are only joined by relations");
                    table::draw_relation(canvas, relation, corners, BEND_RADIUS, backdrop, (&color, width));
                }
            });
        }
    }

    fn draw_node(&self, canvas: &mut Canvas, id: NodeId, content: &Content) {
        let Self { diagram, theme, .. } = *self;
        let node = &diagram.nodes[id];
        let area = self.drawing.nodes[id].inflate(-table::halo(node));
        canvas.node(id, node, area, |canvas| {
            let behind = self.backdrop(Point::new(area.right(), area.y));
            if let Some((edge, relation)) = node.own_relation.as_ref().and_then(|edge| Some((edge, edge.relation?))) {
                let (color, width) = self.stroke(edge);
                table::draw_loop(canvas, relation, area, behind, (&color, width));
            }
            if node.role.is_disc() {
                let ink = if diagram.delta { delta::disc_color(diagram, id, theme) } else { &theme.link };
                loops::draw_disc(canvas, node.role, area, ink);
            } else if table::is_table(node) {
                table::draw(canvas, diagram, node, area);
                delta::draw_badge(canvas, node, area, None, behind);
            } else if let Some(class) = &node.class {
                classifier::draw(canvas, node, class, area, content);
            } else {
                self.draw_shape(canvas, id, content, area, behind);
            }
        });
    }

    /// Draws an element that is neither a disc, a table nor a class.
    fn draw_shape(&self, canvas: &mut Canvas, id: NodeId, content: &Content, area: Rect, behind: &str) {
        let node = &self.diagram.nodes[id];
        let paint = if self.diagram.delta { delta::paint(node, self.theme) } else { Paint::of(node, self.theme) };
        shape(canvas, node, area, &paint);
        if node.role == Role::Event && self.diagram.is_final(id) {
            let inner = area.inflate(-6.0);
            let color = if node.highlighted { &self.theme.on_accent } else { paint.line };
            canvas.rect(inner, inner.height / 2.0, "none", Some((color, OUTLINE_WIDTH)));
        }
        let icon = text(canvas, node, area, content, &paint);
        let beside = icon.filter(|_| is_frameless(node) || node.role == Role::Icon);
        delta::draw_badge(canvas, node, area, beside, behind);
        if let Some(number) = node.number {
            numbers::draw_on_corner(canvas, number, area, behind);
        }
    }

    fn draw_titles(&self, canvas: &mut Canvas) {
        let theme = self.theme;
        for (id, group) in self.framed() {
            canvas.group_title(id, &group.title, |canvas| {
                let area = self.drawing.titles[id];
                let mut ink = &theme.symbol;
                let mut at = Point::new(area.x, area.bottom() - 7.0);
                if let Some(preset) = group.frame {
                    ink = &theme.ink;
                    at = Point::new(area.x + 16.0, area.bottom() - 11.0);
                    if let Some(icon) = preset.icon {
                        let center = Point::new(area.x + FRAME_ICON / 2.0, area.y + FRAME_ICON / 2.0);
                        canvas.icon(icon, center, FRAME_ICON, ink);
                        at.x = area.x + FRAME_ICON + 12.0;
                    }
                }
                match group.change {
                    Some(change) => delta::draw_title(canvas, &group.title, change, at, GROUP_TITLE),
                    None => canvas.text(&group.title, at, GROUP_TITLE, ink, Anchor::Start),
                }
            });
        }
    }

    /// The style and the color of the labels.
    fn label_style(&self) -> (Style, &'a str) {
        if self.diagram.delta {
            (text::label(self.diagram.crowding()), &self.theme.secondary)
        } else {
            (LABEL, &self.theme.ink)
        }
    }

    fn draw_labels(&self, canvas: &mut Canvas) {
        let upstream: Vec<bool> = (0..self.edges.len()).map(|link| reads_upstream(&self.drawing, link)).collect();
        let (style, _) = self.label_style();
        for (link, (&edge, area)) in self.edges.iter().zip(&self.drawing.labels).enumerate() {
            let Some(area) = *area else { continue };
            canvas.edge_label(link, |canvas| {
                let run = nearest_run(self.drawing.links[link].points(), area);
                if edge.relation.is_some() {
                    // Two relations between the same entities both say how they read as soon as one has to.
                    let ends = |edge: &Edge| [edge.from, edge.to];
                    let is_parallel = |other: &Edge| ends(other).iter().all(|end| ends(edge).contains(end));
                    let is_marked = self.edges.iter().zip(&upstream).any(|(other, &is_up)| is_up && is_parallel(other));
                    table::draw_label(canvas, edge, area, run, is_marked, (style, &self.stroke(edge).0));
                } else {
                    self.draw_label(canvas, edge, area, run);
                }
            });
        }
    }

    /// Draws the label of a link beside this part of it.
    fn draw_label(&self, canvas: &mut Canvas, edge: &Edge, area: Rect, (from, to): (Point, Point)) {
        let limit = self.diagram.traits().label_limit;
        let label = edge.label.as_deref().unwrap_or_default();
        let wide = if label.is_empty() { Vec::new() } else { label_lines(label, limit, self.fonts) };
        // A label that changes is a little taller than its text.
        let is_narrow = area.height > label::height(edge, wide.len()) + 2.0;
        let lines = narrow_label(label, limit, self.fonts).filter(|_| is_narrow).unwrap_or(wide);
        if self.diagram.delta || edge.number.is_some() {
            let (style, ink) = self.label_style();
            label::draw(canvas, edge, &lines, area, style, ink);
        } else {
            let run = Rect::centered(from.lerp(to, 0.5), (from.x - to.x).abs(), (from.y - to.y).abs());
            write_label(canvas, &lines, area, run);
        }
    }

    /// Draws the transitions from a state to itself.
    fn draw_loops(&self, canvas: &mut Canvas) {
        let limit = self.diagram.traits().label_limit;
        let (style, ink) = self.label_style();
        let edges = self.diagram.nodes.iter().flat_map(|node| &node.loops);
        for (i, (own, edge)) in self.drawing.loops.iter().zip(edges).enumerate() {
            let link = self.edges.len() + i;
            let (color, width) = self.stroke(edge);
            canvas.edge(link, self.diagram, [(edge.from, edge.to)], |canvas| own.draw(canvas, (&color, width)));
            canvas.edge_label(link, |canvas| {
                let lines = label_lines(edge.label.as_deref().unwrap_or_default(), limit, self.fonts);
                let [line, label] = own.areas();
                if self.diagram.delta {
                    label::draw(canvas, edge, &lines, label, style, ink);
                } else {
                    write_label(canvas, &lines, label, line);
                }
            });
        }
    }
}

/// Several lines start from the link when they stand on one side of it, and are centred above or below it.
fn write_label(canvas: &mut Canvas, lines: &[String], area: Rect, link: Rect) {
    for (i, line) in lines.iter().enumerate() {
        let baseline = area.bottom() - 5.0 - LABEL.line_height * (lines.len() - 1 - i) as f64;
        let (x, anchor) = if lines.len() == 1 || (area.x < link.right() && link.x < area.right()) {
            (area.x + area.width / 2.0, Anchor::Middle)
        } else if link.x < area.x {
            (area.x, Anchor::Start)
        } else {
            (area.right() - canvas.fonts.width(line, LABEL), Anchor::Start)
        };
        canvas.text(line, Point::new(x, baseline), LABEL, &canvas.theme.ink, anchor);
    }
}

/// The straight part of a link that its label stands next to.
fn nearest_run(points: &[Point], label: Rect) -> (Point, Point) {
    let label = label.center();
    let distance = |run: &[Point]| {
        let clamp = |value: f64, a: f64, b: f64| value.clamp(a.min(b), a.max(b));
        Point::new(clamp(label.x, run[0].x, run[1].x), clamp(label.y, run[0].y, run[1].y)).distance(label)
    };
    let run = points.windows(2).min_by(|a, b| distance(a).total_cmp(&distance(b)));
    run.map(|run| (run[0], run[1])).expect("a link has two ends")
}

/// Whether the label of a link reads leftward or upward, against the habit of the reader.
fn reads_upstream(drawing: &Drawing, link: usize) -> bool {
    let Some(label) = drawing.labels[link] else { return false };
    let (from, to) = nearest_run(drawing.links[link].points(), label);
    to.x < from.x - 1.0 || to.y < from.y - 1.0
}

/// How far a link is from a straight line, in whole units so that ties fall back to source order.
fn winding(path: &Path) -> i64 {
    let points = path.points();
    let direct = points[0].distance(points[points.len() - 1]);
    (length(points) - direct).round() as i64
}

fn meetings<'a>(a: &'a [Point], b: &'a [Point]) -> impl Iterator<Item = (Point, Point)> + 'a {
    a.windows(2).flat_map(move |s| {
        b.windows(2).filter_map(move |t| {
            let point = crossing((s[0], s[1]), (t[0], t[1]))?;
            let length = s[0].distance(s[1]);
            Some((point, Point::new((s[1].x - s[0].x) / length, (s[1].y - s[0].y) / length)))
        })
    })
}

/// Opens each frame where a link crosses it.
fn open_doorways<'t>(canvas: &mut Canvas, drawing: &Drawing, backdrop: &impl Fn(Point) -> &'t str) {
    for path in &drawing.links {
        for frame in &drawing.groups {
            for (point, _) in meetings(path.points(), &frame.outline()) {
                let upright = (point.x - frame.x).abs() < 0.5 || (point.x - frame.right()).abs() < 0.5;
                let (dx, dy) = if upright { (0.0, DOORWAY / 2.0) } else { (DOORWAY / 2.0, 0.0) };
                let outside = Point::new(
                    if upright { point.x + 2.0 * (point.x - frame.center().x).signum() } else { point.x },
                    if upright { point.y } else { point.y + 2.0 * (point.y - frame.center().y).signum() },
                );
                let (a, b) = (Point::new(point.x - dx, point.y - dy), Point::new(point.x + dx, point.y + dy));
                canvas.gap(a, b, backdrop(outside), 3.0);
            }
        }
    }
}

/// Draws the links that can merge. A trunk is painted at once and never interrupted by a single link.
fn paint_joined<'t>(canvas: &mut Canvas, diagram: &Diagram, drawing: &Drawing, backdrop: &impl Fn(Point) -> &'t str) {
    let trunks = Trunks::new(diagram);
    let edges: Vec<&Edge> = diagram.edges().collect();
    let first = |link: usize| trunks.of(link).unwrap_or(link);
    let mut order: Vec<usize> = (0..edges.len()).filter(|&link| first(link) == link).collect();
    order.sort_by_key(|&link| {
        (trunks.of(link).is_some(), !edges[link].dashed, std::cmp::Reverse(winding(&drawing.links[link])))
    });
    let stroke = (canvas.theme.link.as_str(), LINK_WIDTH);
    let joined: Vec<Joined> = order
        .iter()
        .copied()
        .map(|link| {
            let branches = (0..edges.len()).filter(|&other| first(other) == link);
            Joined::new(branches.map(|branch| (edges[branch], drawing.links[branch].points())))
        })
        .collect();
    let lines: Vec<Vec<Vec<Point>>> = joined.iter().map(Joined::drawn).collect();
    for (at, own) in joined.iter().enumerate() {
        let over: Vec<&Vec<Point>> = lines[at + 1..].iter().flatten().collect();
        // Where each piece goes under another link, from its start.
        let crossed = |under: &Vec<Point>| -> Vec<f64> {
            let distance = |(run, over): (usize, &Vec<Point>)| {
                let points = meetings(&under[run..run + 2], over).map(|(point, _)| point);
                points.map(|point| length(&under[..=run]) + under[run].distance(point)).collect::<Vec<_>>()
            };
            let runs = (0..under.len() - 1).flat_map(|run| over.iter().map(move |over| (run, *over)));
            runs.flat_map(distance).collect()
        };
        let cuts = lines[at].iter().map(crossed).collect();
        let branches =
            edges.iter().enumerate().filter(|(index, _)| first(*index) == order[at]).map(|(_, e)| (e.from, e.to));
        canvas.edge(order[at], diagram, branches, |canvas| own.draw(canvas, cuts, backdrop, stroke));
    }
}

/// Interrupts the link underneath on both sides of a crossing.
fn bridge<'t>(canvas: &mut Canvas, over: &[Point], under: &[Point], backdrop: &impl Fn(Point) -> &'t str) {
    for (point, direction) in meetings(over, under) {
        let along = |distance: f64| Point::new(point.x + direction.x * distance, point.y + direction.y * distance);
        canvas.gap(along(-4.0), along(4.0), backdrop(point), LINK_WIDTH + 2.0 * BRIDGE);
    }
}

fn shape(canvas: &mut Canvas, node: &Node, rect: Rect, paint: &Paint) {
    if is_frameless(node) {
        return;
    }
    let fill = paint.fill;
    let stroke = Some((paint.line, paint.width));
    let seam = Some((paint.seam, paint.width));
    let Rect { x, y, .. } = rect;
    let (right, bottom) = (rect.right(), rect.bottom());
    match node.role {
        Role::Store => {
            let (lid, low) = (y + LID, bottom - LID);
            let body = format!(
                "M{x} {lid}C{x} {} {right} {} {right} {lid}V{low}C{right} {} {x} {} {x} {low}Z",
                y - 6.0,
                y - 6.0,
                bottom + 6.0,
                bottom + 6.0
            );
            canvas.path(&body, fill, stroke);
            canvas.path(&format!("M{x} {lid}C{x} {} {right} {} {right} {lid}", y + 42.0, y + 42.0), "none", seam);
        }
        Role::Queue => {
            canvas.rect(rect, shapes::corner_radius(node.role, rect), fill, stroke);
            let left = format!("M{} {y}C{} {y} {} {bottom} {} {bottom}", x + 34.0, x + 4.0, x + 4.0, x + 34.0);
            let mirrored =
                format!("M{} {y}C{} {y} {} {bottom} {} {bottom}", right - 34.0, right - 4.0, right - 4.0, right - 34.0);
            canvas.path(&left, "none", seam);
            canvas.path(&mirrored, "none", seam);
        }
        Role::Decision => canvas.path(&diamond(rect), fill, stroke),
        Role::Icon | Role::Start | Role::End => {}
        _ => canvas.rect(rect, shapes::corner_radius(node.role, rect), fill, stroke),
    }
}

/// A diamond with rounded corners, drawn from one quadrant mirrored three times.
fn diamond(rect: Rect) -> String {
    let center = rect.center();
    let middle = Point::new(DIAMOND_BOX.width / 2.0, DIAMOND_BOX.height / 2.0);
    let (sx, sy) = (rect.width / DIAMOND_BOX.width, rect.height / DIAMOND_BOX.height);
    let at = |point: Point, mx: f64, my: f64| {
        let (x, y) = (center.x + mx * (point.x - middle.x) * sx, center.y + my * (point.y - middle.y) * sy);
        format!("{} {}", num(x), num(y))
    };
    let quadrant = |mx: f64, my: f64, clockwise: bool| {
        let [[start, a, b], [c, d, end]] = DIAMOND_CORNERS.map(|corner| corner.map(|point| at(point, mx, my)));
        if clockwise { format!("Q{a} {b}L{c}Q{d} {end}") } else { format!("Q{d} {c}L{b}Q{a} {start}") }
    };
    format!(
        "M{}{}{}{}{}Z",
        at(DIAMOND_CORNERS[0][0], 1.0, 1.0),
        quadrant(1.0, 1.0, true),
        quadrant(1.0, -1.0, false),
        quadrant(-1.0, -1.0, true),
        quadrant(-1.0, 1.0, false)
    )
}

/// Crosses out the name of what goes away, centred on `at`.
fn strike_name(canvas: &mut Canvas, node: &Node, content: &Content, at: Point, paint: &Paint) {
    if node.change != Some(Change::Removed) {
        return;
    }
    for (row, line) in content.name.iter().enumerate() {
        let at = Point::new(at.x, at.y + NAME.line_height * row as f64);
        delta::strike(canvas, line, at, NAME, paint.seam, Anchor::Middle);
    }
}

/// Writes the icon and the texts of an element. Returns where the icon is.
fn text(canvas: &mut Canvas, node: &Node, rect: Rect, content: &Content, paint: &Paint) -> Option<Rect> {
    let Paint { name: ink, description: secondary, symbol, .. } = *paint;
    let center = rect.center();
    if node.role == Role::Icon {
        if let Some(icon) = &node.icon {
            canvas.icon(icon, center, ICON, symbol);
        }
        let below = Point::new(center.x, center.y + ICON / 2.0 + 28.0);
        strike_name(canvas, node, content, below, paint);
        let next = canvas.lines(&content.name, below, NAME, ink, Anchor::Middle);
        canvas.lines(
            &content.description,
            Point::new(center.x, next - 2.0),
            content.description_style,
            secondary,
            Anchor::Middle,
        );
        return Some(Rect::centered(center, ICON, ICON));
    }
    let roomy = rect.height >= 160.0 && node.role != Role::Store;
    let size = if is_frameless(node) || roomy { 40.0 } else { 32.0 };
    // From the first baseline: up to the top of what is visible, then down to its bottom.
    let above = if node.icon.is_some() { ICON_LIFT + size * (1.0 - ICON_INSET) } else { CAP_HEIGHT };
    let names = NAME.rise(content.name.len());
    let texts = match content.description.len() {
        0 => 0.0,
        lines => DESCRIPTION_DROP + content.description_style.line_height * (lines - 1) as f64,
    };
    let first = if is_frameless(node) {
        // The links aim at the middle of the box, between the icon and the name.
        center.y + 16.0 - (names + (texts - DESCRIPTION_DROP).max(0.0)) / 2.0
    } else {
        // The front of a store starts under its lid.
        let middle = if node.role == Role::Store { center.y + LID } else { center.y };
        middle + (above - names - texts) / 2.0
    };
    let first = first.round();
    let icon = Rect::centered(Point::new(center.x, first - ICON_LIFT - size / 2.0), size, size);
    if let Some(name) = &node.icon {
        canvas.icon(name, icon.center(), size, symbol);
    }
    strike_name(canvas, node, content, Point::new(center.x, first), paint);
    let last = canvas.lines(&content.name, Point::new(center.x, first), NAME, ink, Anchor::Middle);
    let below = Point::new(center.x, last - NAME.line_height + DESCRIPTION_DROP);
    canvas.lines(&content.description, below, content.description_style, secondary, Anchor::Middle);
    node.icon.is_some().then_some(icon)
}
