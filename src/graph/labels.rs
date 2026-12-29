//! Label placement along the links.
//!
//! Each label tries positions along its own link, on both sides. A position is valid only when the
//! label touches nothing: no node, no title, no frame, no link, no other label.

use std::ops::{Range, RangeInclusive};

use crate::drawing::geometry::{Point, Rect, Size, resample};

/// Space between a label and its own link.
const GAP: f64 = 9.0;
const SIDE_GAP: f64 = 15.0;
const LINK_CLEARANCE: f64 = 5.0;
const NODE_CLEARANCE: f64 = 9.0;
const FRAME_CLEARANCE: f64 = 9.0;
const SYMBOL_CLEARANCE: f64 = 5.0;
/// Below this distance from a node or a frame, a label starts to look cramped.
const COMFORT: f64 = 16.0;
const STRANGER_CLEARANCE: f64 = 16.0;
/// Space under an element where a text seems to describe it.
const CAPTION: f64 = 32.0;
/// Room that a label takes between its own upright link and the next one.
pub const BESIDE: f64 = SIDE_GAP + STRANGER_CLEARANCE + 1.0;
/// Distance between two positions tried for a label.
const SAMPLING: f64 = 4.0;
/// From a decision to its outcome, along the branch: the reader knows it before following the arrow.
const OUTCOME: f64 = 16.0;
/// Space that two labels always need.
pub const LABEL_CLEARANCE: Size = Size { width: 6.0, height: 6.0 };
/// Room kept free of labels at both ends of a link.
const END: f64 = 10.0;
/// Shortest distance from a sign on its link to both ends, where the arrowheads are.
const SIGN_END: f64 = 28.0;
/// Cost of a sign beside its link instead of on it.
const ASIDE: f64 = 60.0;
/// Cost of a label in a group that holds only one end of its link.
const ENTERED: f64 = 20.0;
/// Cost of a label on two lines that could take one.
const BROKEN: f64 = 5.0;

pub struct Obstacles<'a> {
    pub nodes: &'a [Rect],
    /// The elements whose text is written in the open, under an icon.
    pub captioned: &'a [Rect],
    pub titles: &'a [Rect],
    pub frames: &'a [Rect],
    /// The labels that are written once for several links.
    pub shared: &'a [Shared],
    /// For each link, the group of the ones that say the same thing: a label close to one of them is theirs too.
    pub alike: &'a [Option<usize>],
    /// The labels that already have a place.
    pub labels: &'a [Rect],
    /// The symbols at the ends of the links.
    pub symbols: &'a [Rect],
    /// For each link, whether its label is a sign without a text, which stands on the line.
    pub bare_signs: &'a [bool],
    /// For each link, the frames that hold neither of its ends.
    pub foreign: &'a [Vec<usize>],
    /// For each link, the frames that hold only one of its ends.
    pub entered: &'a [Vec<usize>],
    /// The drawing without its labels.
    pub bounds: Rect,
    /// Space to leave between two labels when there is room, side by side and one above the other.
    pub between_labels: Size,
}

/// A label that several links share, on the line they have in common.
#[derive(Debug, Clone)]
pub struct Shared {
    /// The link it is written for.
    pub link: usize,
    /// The others, which go without a label.
    pub others: Vec<usize>,
    pub line: Vec<Point>,
}

/// Finds the labels to write once: those of links that say the same thing on a common line long enough for it.
pub fn shared(links: &[Vec<Point>], sizes: &[Option<Size>], alike: &[Option<usize>]) -> Vec<Shared> {
    let mut found: Vec<Shared> = Vec::new();
    for (link, size) in sizes.iter().enumerate() {
        let (Some(group), Some(size)) = (alike[link], size) else { continue };
        if found.iter().any(|shared| shared.others.contains(&link)) {
            continue;
        }
        let holds = |line: &[Point]| {
            line.windows(2).any(|run| {
                let (along, across) = ((run[0].x - run[1].x).abs(), (run[0].y - run[1].y).abs());
                along >= size.width + 2.0 * END || across >= size.height + 2.0 * END
            })
        };
        for is_reversed in [true, false] {
            let from_end = |link: usize| -> Vec<Point> {
                let points = links[link].iter().copied();
                if is_reversed { points.rev().collect() } else { points.collect() }
            };
            let (mut line, mut others) = (from_end(link), Vec::new());
            for other in (link + 1..links.len()).filter(|&other| alike[other] == Some(group)) {
                let common = common_start(&line, &from_end(other));
                if holds(&common) {
                    line = common;
                    others.push(other);
                }
            }
            if !others.is_empty() {
                found.push(Shared { link, others, line });
                break;
            }
        }
    }
    found
}

/// The line that two others follow together from their first point.
fn common_start(a: &[Point], b: &[Point]) -> Vec<Point> {
    const SAME: f64 = 0.5;
    let mut at = a[0];
    let mut common = vec![at];
    if at.distance(b[0]) > SAME {
        return common;
    }
    let (mut i, mut j) = (1, 1);
    while let (Some(&next), Some(&other)) = (a.get(i), b.get(j)) {
        let (long, short) = if at.distance(next) > at.distance(other) { (next, other) } else { (other, next) };
        if short.distance_to_segment(at, long) > SAME {
            break;
        }
        at = short;
        common.push(at);
        i += usize::from(at.distance(next) <= SAME);
        j += usize::from(at.distance(other) <= SAME);
    }
    common
}

/// A link and the box around it, which spares most of the intersection tests.
struct Line<'a> {
    points: &'a [Point],
    bounds: Rect,
}

impl<'a> Line<'a> {
    fn new(points: &'a [Point]) -> Self {
        let (mut low, mut high) = (points[0], points[0]);
        for point in points {
            low = Point::new(low.x.min(point.x), low.y.min(point.y));
            high = Point::new(high.x.max(point.x), high.y.max(point.y));
        }
        Self { points, bounds: Rect::new(low.x, low.y, high.x - low.x, high.y - low.y).inflate(1.0) }
    }

    fn hits(&self, rect: Rect) -> bool {
        self.bounds.overlaps(rect) && rect.hit_by_line(self.points)
    }
}

/// Places every label, or returns the links whose label has no valid position.
///
/// When `strict`, a position that another link could claim is not valid either, nor one right under another label.
pub fn place(
    links: &[Vec<Point>],
    [sizes, narrow]: [&[Option<Size>]; 2],
    conditions: &[bool],
    obstacles: &Obstacles,
    strict: bool,
) -> Result<Vec<Option<Rect>>, Vec<usize>> {
    let lines: Vec<Line> = links.iter().map(|link| Line::new(link)).collect();
    let spaces: Vec<(usize, Vec<Space>)> = (0..links.len())
        .filter_map(|link| {
            let wide = Space::new(link, sizes[link]?, false, &lines, obstacles);
            let narrow = narrow[link].map(|size| Space::new(link, size, true, &lines, obstacles));
            Some((link, std::iter::once(wide).chain(narrow).collect()))
        })
        .collect();
    // Most calls end here, so nothing is compared before every label is known to have a position.
    let is_stuck = |spaces: &[Space]| spaces.iter().all(|space| space.positions(strict).next().is_none());
    let stuck: Vec<usize> = spaces.iter().filter(|(_, spaces)| is_stuck(spaces)).map(|(link, _)| *link).collect();
    if !stuck.is_empty() {
        return Err(stuck);
    }
    let mut choices: Vec<(usize, Vec<(f64, Rect)>)> = spaces
        .iter()
        .map(|(link, spaces)| {
            let ranked = |space: &Space| space.ranked(conditions[*link], strict, obstacles);
            let mut found: Vec<(f64, Rect)> = spaces.iter().flat_map(ranked).collect();
            found.sort_by(|a, b| a.0.total_cmp(&b.0));
            (*link, found)
        })
        .collect();
    // The label with the fewest options chooses first.
    choices.sort_by_key(|(link, candidates)| (candidates.len(), *link));
    let mut placed: Vec<Option<Rect>> = vec![None; links.len()];
    let mut failed = Vec::new();
    for (link, candidates) in choices {
        let find = |Size { width, height }: Size| {
            let around =
                |rect: Rect| Rect::centered(rect.center(), rect.width + 2.0 * width, rect.height + 2.0 * height);
            let others = || placed.iter().flatten().chain(obstacles.labels);
            let is_free = |rect: &Rect| others().all(|other| !around(*other).overlaps(*rect));
            candidates.iter().map(|(_, rect)| *rect).find(is_free)
        };
        // Two labels side by side can do with less, but one under the other they would read as a single text.
        let stacked = Size { height: obstacles.between_labels.height, ..LABEL_CLEARANCE };
        let least = if strict { stacked } else { LABEL_CLEARANCE };
        match find(obstacles.between_labels).or_else(|| find(least)) {
            Some(rect) => placed[link] = Some(rect),
            None => failed.push(link),
        }
    }
    if failed.is_empty() { Ok(placed) } else { Err(failed) }
}

/// The surroundings of a link, where its label looks for a position.
struct Space<'a> {
    link: usize,
    size: Size,
    /// A narrow label is on two lines to fit beside its link, where nothing is comfortable.
    is_narrow: bool,
    is_bare_sign: bool,
    sampled: Vec<Point>,
    /// The longest distance between two points in a row.
    stride: f64,
    stretches: Vec<Stretch>,
    /// What stands close enough to the link to touch its label.
    nodes: Vec<Rect>,
    titles: Vec<Rect>,
    symbols: Vec<Rect>,
    frames: Vec<Rect>,
    own: &'a Line<'a>,
    others: Vec<&'a Line<'a>>,
    /// The links that share its line.
    partners: Vec<&'a Line<'a>>,
}

/// A place where a label touches nothing.
struct Position {
    /// Index of the point of the line that the label sits next to.
    anchor: usize,
    rect: Rect,
    penalty: f64,
    detachment: f64,
    is_ambiguous: bool,
}

impl<'a> Space<'a> {
    fn new(link: usize, size: Size, is_narrow: bool, lines: &'a [Line<'a>], obstacles: &Obstacles) -> Self {
        let own = &lines[link];
        let reach = own.bounds.inflate(size.width.max(size.height) + SIDE_GAP + 2.0 * STRANGER_CLEARANCE);
        let near = |rects: &[Rect]| rects.iter().copied().filter(|rect| rect.overlaps(reach)).collect::<Vec<_>>();
        let near_lines = lines.iter().enumerate().filter(|(other, line)| *other != link && line.bounds.overlaps(reach));
        let is_partner = |(other, _): &(usize, &Line)| {
            obstacles.alike[link].is_some() && obstacles.alike[link] == obstacles.alike[*other]
        };
        let (partners, others): (Vec<_>, Vec<_>) = near_lines.partition(is_partner);
        // The label of several links stands beside the part that they share, and clear of the whole line.
        let part = obstacles.shared.iter().find(|shared| shared.link == link);
        let whole = part.map(|_| (link, own));
        let sampled = resample(part.map_or(own.points, |shared| &shared.line), SAMPLING);
        Self {
            link,
            size,
            is_narrow,
            is_bare_sign: obstacles.bare_signs[link],
            stride: sampled.windows(2).map(|pair| pair[0].distance(pair[1])).fold(1.0, f64::max),
            stretches: stretches(&sampled),
            sampled,
            nodes: near(obstacles.nodes),
            titles: near(obstacles.titles),
            symbols: near(obstacles.symbols),
            frames: near(obstacles.frames),
            own,
            others: others.into_iter().map(|(_, line)| line).collect(),
            partners: partners.into_iter().chain(whole).map(|(_, line)| line).collect(),
        }
    }

    /// The valid positions along the link. When `strict`, none of them is close to another link.
    fn positions(&self, strict: bool) -> impl Iterator<Item = Position> {
        let line = &self.sampled;
        let (start, end) = (line[0], line[line.len() - 1]);
        let on_the_line = self.positions_on_the_line(strict);
        let aside = if self.is_bare_sign { ASIDE } else { 0.0 };
        let inner = move |(_, anchor): &(usize, &Point)| anchor.distance(start) >= END && anchor.distance(end) >= END;
        let beside = line.iter().enumerate().filter(inner).flat_map(move |(i, &anchor)| {
            let ways = around(anchor, self.size, line, &self.stretches, self.stride)
                .into_iter()
                .skip(if self.is_narrow { 2 } else { 0 });
            ways.filter_map(move |(penalty, rect)| {
                // A label far from the point it annotates reads as someone else's.
                let detachment = distance_to(rect, anchor) - GAP;
                if detachment > 12.0 || !self.is_free(rect) {
                    return None;
                }
                // Between two links, a narrow label would be halfway.
                if self.is_narrow && self.is_ambiguous(rect.inflate(STRANGER_CLEARANCE)) {
                    return None;
                }
                let is_ambiguous = self.is_ambiguous(rect);
                let penalty = penalty + aside;
                (!(strict && is_ambiguous)).then_some(Position { anchor: i, rect, penalty, detachment, is_ambiguous })
            })
        });
        on_the_line.chain(beside)
    }

    /// The straight parts of the link where a sign without a text can stand.
    fn positions_on_the_line(&self, strict: bool) -> impl Iterator<Item = Position> {
        let line = &self.sampled;
        let (start, end) = (line[0], line[line.len() - 1]);
        let is_straight = move |anchor: Point| {
            let mut around = line.iter().filter(|point| point.distance(anchor) <= 2.0 * self.size.width);
            around.clone().all(|point| (point.x - anchor.x).abs() < 0.5)
                || around.all(|point| (point.y - anchor.y).abs() < 0.5)
        };
        let anchors = line.iter().enumerate().filter(|_| self.is_bare_sign);
        anchors.filter_map(move |(i, &anchor)| {
            let rect = Rect::centered(anchor, self.size.width, self.size.height);
            let is_ambiguous = self.is_ambiguous(rect);
            let is_inside = anchor.distance(start) >= SIGN_END && anchor.distance(end) >= SIGN_END;
            let is_valid = is_inside && is_straight(anchor) && self.is_clear(rect) && !(strict && is_ambiguous);
            is_valid.then_some(Position { anchor: i, rect, penalty: 0.0, detachment: 0.0, is_ambiguous })
        })
    }

    /// The valid positions with their costs.
    fn ranked(&self, is_condition: bool, strict: bool, obstacles: &Obstacles) -> Vec<(f64, Rect)> {
        let steps = self.sampled.len() - 1;
        let cost = |position: &Position| {
            let Position { anchor, rect, penalty, detachment, is_ambiguous } = *position;
            let t = anchor as f64 / steps as f64;
            let cramped = match self.is_narrow {
                true => BROKEN,
                false if self.is_cramped(rect) => 24.0,
                false => 0.0,
            };
            let ambiguous = if is_ambiguous || self.is_caption(rect, obstacles.captioned) { 45.0 } else { 0.0 };
            // Inside a group that the link only goes through, the label seems to belong to it.
            let is_in = |frame: &&usize| obstacles.frames[**frame].overlaps(rect);
            let strays = obstacles.foreign[self.link].iter().any(|frame| is_in(&frame));
            // Between two groups, it belongs to neither of them, as the link does.
            let entered = ENTERED * obstacles.entered[self.link].iter().filter(is_in).count() as f64;
            let astray = if strays { 45.0 } else { 0.0 };
            // A label outside makes the whole drawing larger.
            let outside = if inside(obstacles.bounds, rect) { 0.0 } else { 40.0 };
            let away = if is_condition { self.strays_from_start(rect) } else { 60.0 * (t - 0.5).abs() };
            away + penalty + cramped + ambiguous + astray + entered + outside + 1.5 * detachment.max(0.0)
        };
        self.positions(strict).map(|position| (cost(&position), position.rect)).collect()
    }

    /// How far a label is from the place of an outcome: along the first run of the link, and away from this run.
    fn strays_from_start(&self, rect: Rect) -> f64 {
        let (start, next) = (self.sampled[0], self.sampled[1]);
        let is_flat = (next.x - start.x).abs() > (next.y - start.y).abs();
        let lead = match is_flat {
            true if next.x > start.x => rect.x - start.x,
            true => start.x - rect.right(),
            false if next.y > start.y => rect.y - start.y,
            false => start.y - rect.bottom(),
        };
        let aside = match is_flat {
            true => (rect.y - start.y).max(start.y - rect.bottom()),
            false => (rect.x - start.x).max(start.x - rect.right()),
        };
        (lead - OUTCOME).abs() + (aside - SIDE_GAP).max(0.0)
    }

    fn is_free(&self, rect: Rect) -> bool {
        !self.own.hits(rect.inflate(LINK_CLEARANCE)) && self.is_clear(rect)
    }

    /// Whether nothing but the link itself touches the label.
    fn is_clear(&self, rect: Rect) -> bool {
        let near_node = rect.inflate(NODE_CLEARANCE);
        if self.nodes.iter().chain(&self.titles).any(|node| node.overlaps(near_node)) {
            return false;
        }
        if self.symbols.iter().any(|symbol| symbol.overlaps(rect.inflate(SYMBOL_CLEARANCE))) {
            return false;
        }
        let near_line = rect.inflate(LINK_CLEARANCE);
        if self.others.iter().chain(&self.partners).any(|link| link.hits(near_line)) {
            return false;
        }
        !self.touches_frame(rect.inflate(FRAME_CLEARANCE))
    }

    /// Whether another link passes close enough to claim the label.
    fn is_ambiguous(&self, rect: Rect) -> bool {
        let around = rect.inflate(STRANGER_CLEARANCE);
        self.others.iter().any(|line| line.hits(around))
    }

    /// Whether the label is right under the text of an icon that its link does not join, where it reads as its next line.
    fn is_caption(&self, rect: Rect, captioned: &[Rect]) -> bool {
        let above = Rect::new(rect.x, rect.y - CAPTION, rect.width, CAPTION);
        let (start, end) = (self.sampled[0], self.sampled[self.sampled.len() - 1]);
        let is_end = |node: &Rect| [start, end].iter().any(|&point| node.inflate(COMFORT).contains(point));
        captioned.iter().any(|node| node.bottom() <= rect.y && node.overlaps(above) && !is_end(node))
    }

    fn is_cramped(&self, rect: Rect) -> bool {
        let around = rect.inflate(COMFORT);
        self.nodes.iter().any(|node| node.overlaps(around)) || self.touches_frame(around)
    }

    fn touches_frame(&self, rect: Rect) -> bool {
        // Most labels are well inside a frame, or well outside.
        let is_near = |frame: &Rect| frame.inflate(1.0).overlaps(rect) && !inside(frame.inflate(-1.0), rect);
        self.frames.iter().any(|frame| is_near(frame) && rect.hit_by_line(&frame.outline()))
    }
}

/// Consecutive points of a link: a straight run, flat or upright and always in the same direction, or what stands between
/// two of them.
struct Stretch {
    points: Range<usize>,
    is_straight: bool,
}

/// Shorter runs are not worth a stretch of their own.
const SHORTEST_STRETCH: usize = 8;

fn stretches(line: &[Point]) -> Vec<Stretch> {
    let mut found: Vec<Stretch> = Vec::new();
    let mut start = 0;
    while start < line.len() {
        let way = |i: usize| (line[i + 1].x - line[i].x, line[i + 1].y - line[i].y);
        let turns = |i: usize| {
            let ((dx, dy), (next_x, next_y)) = (way(start), way(i));
            let is_same =
                (dy == 0.0 && next_y == 0.0 && dx * next_x > 0.0) || (dx == 0.0 && next_x == 0.0 && dy * next_y > 0.0);
            !is_same
        };
        let last = (start..line.len() - 1).find(|&i| turns(i)).unwrap_or(line.len() - 1);
        let points = start..last + 1;
        start = points.end;
        let is_straight = points.len() >= SHORTEST_STRETCH;
        match found.last_mut() {
            Some(before) if !is_straight && !before.is_straight => before.points.end = points.end,
            _ => found.push(Stretch { points, is_straight }),
        }
    }
    found
}

impl Stretch {
    /// The point of a straight run nearest to `anchor`, and all the ones within `reach`.
    fn within(
        &self,
        points: &[Point],
        anchor: Point,
        reach: f64,
        is_near: impl Fn(Point) -> bool,
    ) -> Option<(usize, RangeInclusive<usize>)> {
        let last = points.len() - 1;
        let is_flat = points[0].y == points[last].y;
        let along = |point: Point| if is_flat { point.x } else { point.y };
        let (from, to, target) = (along(points[0]), along(points[last]), along(anchor));
        let step = (to - from) / last as f64;
        let away = |i: usize| (along(points[i]) - target).abs();
        // The points are evenly spaced, so each index is one or two steps from its estimate at most.
        let mut nearest = (((target - from) / step).round().max(0.0) as usize).min(last);
        while nearest > 0 && away(nearest - 1) < away(nearest) {
            nearest -= 1;
        }
        while nearest < last && away(nearest + 1) < away(nearest) {
            nearest += 1;
        }
        if !is_near(points[nearest]) {
            return None;
        }
        let across = if is_flat { points[0].y - anchor.y } else { points[0].x - anchor.x };
        let count = ((reach * reach - across * across).max(0.0).sqrt() / step.abs()) as usize;
        let (mut first, mut end) = (nearest.saturating_sub(count), (nearest + count).min(last));
        while !is_near(points[first]) {
            first += 1;
        }
        while first > 0 && is_near(points[first - 1]) {
            first -= 1;
        }
        while !is_near(points[end]) {
            end -= 1;
        }
        while end < last && is_near(points[end + 1]) {
            end += 1;
        }
        Some((nearest, first..=end))
    }
}

/// The four ways to sit next to a point of the line without touching the line: above, below, then on each side.
fn around(anchor: Point, size: Size, line: &[Point], stretches: &[Stretch], stride: f64) -> [(f64, Rect); 4] {
    let Size { width, height } = size;
    let beside_x = Rect::new(anchor.x - width / 2.0, f64::MIN / 4.0, width, f64::MAX / 2.0);
    let beside_y = Rect::new(f64::MIN / 4.0, anchor.y - height / 2.0, f64::MAX / 2.0, height);
    let reach = width + 24.0;
    // Under this square, a point is within reach for sure: no need for its exact distance.
    let close = (reach - 1e-6).powi(2);
    let (mut top, mut bottom) = (anchor.y, anchor.y);
    let (mut left, mut right) = (anchor.x, anchor.x);
    let is_near = |p: Point| {
        let (dx, dy) = (p.x - anchor.x, p.y - anchor.y);
        dx * dx + dy * dy < close || p.distance(anchor) < reach
    };
    let mut include = |p: Point| {
        if p.x >= beside_x.x && p.x <= beside_x.right() {
            (top, bottom) = (top.min(p.y), bottom.max(p.y));
        }
        if p.y >= beside_y.y && p.y <= beside_y.bottom() {
            (left, right) = (left.min(p.x), right.max(p.x));
        }
    };
    for stretch in stretches {
        let points = &line[stretch.points.clone()];
        if stretch.is_straight {
            // Only the ends of what is within reach count, and the points right beside the anchor.
            let Some((nearest, within)) = stretch.within(points, anchor, reach, is_near) else { continue };
            let beside = nearest.saturating_sub(1).max(*within.start())..=(nearest + 1).min(*within.end());
            points[beside].iter().copied().for_each(&mut include);
            include(points[*within.start()]);
            include(points[*within.end()]);
            continue;
        }
        let mut i = 0;
        while let Some(&p) = points.get(i) {
            if is_near(p) {
                include(p);
                i += 1;
            } else {
                // Points are at most a stride apart, so the next ones are out of reach too.
                i += (((p.distance(anchor) - reach) / stride) as usize).max(1);
            }
        }
    }
    [
        (0.0, Rect::new(anchor.x - width / 2.0, top - GAP - height, width, height)),
        (5.0, Rect::new(anchor.x - width / 2.0, bottom + GAP, width, height)),
        (3.0, Rect::new(right + SIDE_GAP, anchor.y - height / 2.0, width, height)),
        (6.0, Rect::new(left - SIDE_GAP - width, anchor.y - height / 2.0, width, height)),
    ]
}

fn distance_to(rect: Rect, point: Point) -> f64 {
    let dx = (rect.x - point.x).max(point.x - rect.right()).max(0.0);
    let dy = (rect.y - point.y).max(point.y - rect.bottom()).max(0.0);
    if dx == 0.0 || dy == 0.0 { dx.max(dy) } else { dx.hypot(dy) }
}

fn inside(bounds: Rect, rect: Rect) -> bool {
    rect.x >= bounds.x && rect.y >= bounds.y && rect.right() <= bounds.right() && rect.bottom() <= bounds.bottom()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The straight runs only spare work: every point of the line gives the same places.
    #[test]
    fn straight_runs_leave_the_same_places_around_a_link() {
        let line = |corners: &[(f64, f64)]| {
            resample(&corners.iter().map(|&(x, y)| Point::new(x, y)).collect::<Vec<_>>(), SAMPLING)
        };
        let lines = [
            line(&[(0.0, 0.0), (300.0, 0.0)]),
            line(&[(0.0, 400.0), (0.0, 0.0)]),
            line(&[(0.0, 0.0), (90.0, 0.0), (97.0, 3.0), (100.0, 10.0), (100.0, 120.0), (20.0, 120.0)]),
            line(&[(50.0, 0.0), (50.0, 60.0), (-40.0, 60.0), (-40.0, 30.0), (200.0, 30.0)]),
            line(&[(0.0, 0.0), (120.0, 70.0), (120.0, 71.0)]),
        ];
        for line in &lines {
            let stride = line.windows(2).map(|pair| pair[0].distance(pair[1])).fold(1.0, f64::max);
            let whole = [Stretch { points: 0..line.len(), is_straight: false }];
            assert_eq!(stretches(line).iter().map(|stretch| stretch.points.len()).sum::<usize>(), line.len());
            for (width, height) in [(20.0, 16.0), (90.0, 16.0), (64.0, 48.0)] {
                for &anchor in line {
                    let size = Size { width, height };
                    let usual = around(anchor, size, line, &whole, stride);
                    assert_eq!(around(anchor, size, line, &stretches(line), stride), usual, "around {anchor:?}");
                }
            }
        }
    }

    #[test]
    fn an_outcome_starts_at_the_same_distance_from_its_decision_on_every_side() {
        let obstacles = Obstacles {
            nodes: &[],
            captioned: &[],
            titles: &[],
            frames: &[],
            shared: &[],
            alike: &[None],
            labels: &[],
            symbols: &[],
            bare_signs: &[false],
            foreign: &[Vec::new()],
            entered: &[Vec::new()],
            bounds: Rect::new(-600.0, -600.0, 1200.0, 1200.0),
            between_labels: LABEL_CLEARANCE,
        };
        for length in [120.0, 500.0] {
            for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                // The branch turns at half of its length.
                let turn = Point::new(dx * length / 2.0, dy * length / 2.0);
                let end = Point::new(turn.x + dy * length / 2.0, turn.y + dx * length / 2.0);
                let link = vec![Point::new(0.0, 0.0), turn, end];
                let size = Some(Size { width: 26.0, height: 16.0 });
                let placed = place(&[link], [&[size], &[None]], &[true], &obstacles, true).unwrap();
                let rect = placed[0].expect("the outcome has a place");
                let lead = match (dx, dy) {
                    (1.0, _) => rect.x,
                    (-1.0, _) => -rect.right(),
                    (_, 1.0) => rect.y,
                    _ => -rect.bottom(),
                };
                assert!((lead - OUTCOME).abs() <= SAMPLING / 2.0, "{lead} from the decision towards {dx}, {dy}");
            }
        }
    }
}
