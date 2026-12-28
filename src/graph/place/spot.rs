//! The cells of the elements, as the search moves them.

use crate::graph::memo::{self, Key};
use crate::model::{Cells, Flow};

/// The cells a node covers, both bounds included. The origin moves freely during the search.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) struct Spot {
    pub(super) x: (i32, i32),
    pub(super) y: (i32, i32),
}

impl Spot {
    pub(super) fn covering(cells: &Cells) -> Self {
        let range = |low: usize, high: usize| (low as i32, high as i32);
        Self { x: range(cells.left, cells.right), y: range(cells.top, cells.bottom) }
    }

    /// Whether it stands on the straight line that joins two others.
    pub(super) fn is_between(self, a: Self, b: Self) -> bool {
        let covers = |own: (i32, i32), a: (i32, i32), b: (i32, i32)| steps(own, a) == 0 && steps(own, b) == 0;
        let splits =
            |own: (i32, i32), a: (i32, i32), b: (i32, i32)| steps(a, own).signum() * steps(own, b).signum() > 0;
        (covers(self.y, a.y, b.y) && splits(self.x, a.x, b.x)) || (covers(self.x, a.x, b.x) && splits(self.y, a.y, b.y))
    }

    pub(super) fn single(x: i32, y: i32) -> Self {
        Self { x: (x, x), y: (y, y) }
    }

    pub(super) fn moved(self, dx: i32, dy: i32) -> Self {
        Self { x: (self.x.0 + dx, self.x.1 + dx), y: (self.y.0 + dy, self.y.1 + dy) }
    }

    /// The same size, with its first cell where `other` has its own.
    pub(super) fn at(self, other: Spot) -> Self {
        self.moved(other.x.0 - self.x.0, other.y.0 - self.y.0)
    }

    /// The same size, touching `other` on the side that the direction points to.
    pub(super) fn beside(self, other: Spot, (dx, dy): (i32, i32)) -> Self {
        let first = |own: (i32, i32), other: (i32, i32), direction: i32| match direction {
            1 => other.1 + 1,
            -1 => other.0 - 1 - (own.1 - own.0),
            _ => other.0,
        };
        self.at(Self::single(first(self.x, other.x, dx), first(self.y, other.y, dy)))
    }

    pub(super) fn overlaps(self, other: Spot) -> bool {
        self.x.0 <= other.x.1 && other.x.0 <= self.x.1 && self.y.0 <= other.y.1 && other.y.0 <= self.y.1
    }

    pub(super) fn area(self) -> i32 {
        (self.x.1 - self.x.0 + 1) * (self.y.1 - self.y.0 + 1)
    }

    pub(super) fn union(self, other: Spot) -> Self {
        let join = |a: (i32, i32), b: (i32, i32)| (a.0.min(b.0), a.1.max(b.1));
        Self { x: join(self.x, other.x), y: join(self.y, other.y) }
    }

    pub(super) fn extra(self) -> i32 {
        self.x.1 - self.x.0 + self.y.1 - self.y.0
    }

    /// Exchanges rows and columns, to judge a downward composition with the rules of a rightward one.
    pub(super) fn turned(self) -> Self {
        Self { x: self.y, y: self.x }
    }
}

/// Steps from one range to the other, zero when they share a position.
pub(super) fn steps(from: (i32, i32), to: (i32, i32)) -> i32 {
    if to.0 > from.1 {
        to.0 - from.1
    } else if to.1 < from.0 {
        to.1 - from.0
    } else {
        0
    }
}

/// Twice the middle, to stay with whole numbers.
pub(super) fn middle(range: (i32, i32)) -> i32 {
    range.0 + range.1
}

/// Where a link leaves a node and reaches the other, in half cells. Nodes that share a row or a column
/// are joined straight.
pub(super) fn joint(a: Spot, b: Spot) -> ((i32, i32), (i32, i32)) {
    let along = |a: (i32, i32), b: (i32, i32)| {
        let (low, high) = (a.0.max(b.0), a.1.min(b.1));
        if low <= high { (low + high, low + high) } else { (middle(a), middle(b)) }
    };
    let (x, y) = (along(a.x, b.x), along(a.y, b.y));
    ((x.0, y.0), (x.1, y.1))
}

/// First and last column, first and last row.
pub(super) fn extent(spots: &[Spot]) -> ((i32, i32), (i32, i32)) {
    let start = ((i32::MAX, i32::MIN), (i32::MAX, i32::MIN));
    spots
        .iter()
        .fold(start, |(x, y), spot| ((x.0.min(spot.x.0), x.1.max(spot.x.1)), (y.0.min(spot.y.0), y.1.max(spot.y.1))))
}

/// Exchanges a row or a column with the next one, unless this would tear a node apart.
pub(super) fn exchange(spots: &mut [Spot], first: i32, count: i32, axis: fn(&mut Spot) -> &mut (i32, i32)) {
    let torn = |range: (i32, i32)| range.0 != range.1 && (range.0 == first + 1 || range.1 == first);
    if first + 1 >= count || spots.iter_mut().any(|spot| torn(*axis(spot))) {
        return;
    }
    for spot in spots {
        let range = axis(spot);
        if range.0 == range.1 && (range.0 == first || range.0 == first + 1) {
            let other = 2 * first + 1 - range.0;
            *range = (other, other);
        }
    }
}

/// The place of an end after several elements: in the middle of them, between two cells when it falls there.
pub(super) fn after(before: impl Iterator<Item = Spot>, flow: Flow) -> Spot {
    let turned = |spot: Spot| if flow == Flow::Downward { spot.turned() } else { spot };
    let bounds = before.map(turned).fold((i32::MIN, i32::MAX, i32::MIN), |(last, low, high), spot| {
        let at = middle(spot.y);
        (last.max(spot.x.1), low.min(at), high.max(at))
    });
    let (last, low, high) = bounds;
    let doubled = (low + high).div_euclid(2);
    turned(Spot { x: (last + 1, last + 1), y: (doubled.div_euclid(2), (doubled + 1).div_euclid(2)) })
}

/// The digest of a composition.
pub(super) fn key(spots: &[Spot]) -> Key {
    memo::key(spots.iter().map(|spot| {
        let [left, right, top, bottom] = [spot.x.0, spot.x.1, spot.y.0, spot.y.1].map(|value| u64::from(value as u16));
        left | right << 16 | top << 32 | bottom << 48
    }))
}

/// Drops the empty rows and columns, and starts at the origin.
pub(super) fn normalized(spots: &[Spot]) -> Vec<Spot> {
    let compact = |axis: fn(&Spot) -> (i32, i32)| {
        let mut used: Vec<i32> = spots.iter().flat_map(|spot| axis(spot).0..=axis(spot).1).collect();
        used.sort_unstable();
        used.dedup();
        used
    };
    let (columns, rows) = (compact(|spot| spot.x), compact(|spot| spot.y));
    let index = |used: &[i32], value: i32| used.binary_search(&value).expect("value comes from the spots") as i32;
    let range = |used: &[i32], range: (i32, i32)| (index(used, range.0), index(used, range.1));
    spots.iter().map(|spot| Spot { x: range(&columns, spot.x), y: range(&rows, spot.y) }).collect()
}

/// Cells counted from the first row and the first column.
pub(super) fn to_cells(spots: &[Spot]) -> Vec<Cells> {
    let shift = spots.iter().fold((0, 0), |s, spot| (s.0.min(spot.x.0), s.1.min(spot.y.0)));
    let index = |value: i32, shift: i32| (value - shift) as usize;
    spots
        .iter()
        .map(|spot| Cells {
            left: index(spot.x.0, shift.0),
            right: index(spot.x.1, shift.0),
            top: index(spot.y.0, shift.1),
            bottom: index(spot.y.1, shift.1),
        })
        .collect()
}
