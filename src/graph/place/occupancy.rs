//! What a composition covers: the cells of the elements, and the ends of the links between them.

use super::spot::{Spot, extent, joint};
use crate::model::NodeId;

/// The cells that hold an element.
pub(super) struct Occupancy {
    left: i32,
    top: i32,
    width: usize,
    /// The element on each cell, or `FREE`.
    cells: Vec<u16>,
}

const FREE: u16 = u16::MAX;

impl Occupancy {
    pub(super) fn new(spots: &[Spot]) -> Self {
        let ((left, right), (top, bottom)) = extent(spots);
        let width = (right - left + 1) as usize;
        let mut cells = vec![FREE; width * (bottom - top + 1) as usize];
        for (node, spot) in spots.iter().enumerate() {
            for y in spot.y.0..=spot.y.1 {
                let row = (y - top) as usize * width;
                cells[row + (spot.x.0 - left) as usize..=row + (spot.x.1 - left) as usize].fill(node as u16);
            }
        }
        Self { left, top, width, cells }
    }

    pub(super) fn at(&self, x: i32, y: i32) -> Option<NodeId> {
        let (column, row) = (usize::try_from(x - self.left).ok()?, usize::try_from(y - self.top).ok()?);
        let node = *self.cells.get(row * self.width + column).filter(|_| column < self.width)?;
        (node != FREE).then_some(usize::from(node))
    }

    /// Rows and columns of three cells or more that are less than 40 % full.
    pub(super) fn sparse_lines(&self) -> usize {
        let height = self.cells.len() / self.width;
        let is_sparse = |filled: usize, length: usize| length >= 3 && filled > 0 && 5 * filled < 2 * length;
        let count = |line: &mut dyn Iterator<Item = &u16>| line.filter(|&&node| node != FREE).count();
        let rows = self.cells.chunks(self.width).filter(|row| is_sparse(count(&mut row.iter()), self.width));
        let column = |x: &usize| is_sparse(count(&mut self.cells.iter().skip(*x).step_by(self.width)), height);
        rows.count() + (0..self.width).filter(column).count()
    }

    /// Share of an area, or of the whole page, that its largest rectangle without any element takes.
    pub(super) fn void_within(&self, area: Option<Spot>) -> f64 {
        let (columns, rows) = area.map_or((0..=self.width - 1, 0..=self.cells.len() / self.width - 1), |area| {
            let range = |(first, last): (i32, i32), origin: i32| (first - origin) as usize..=(last - origin) as usize;
            (range(area.x, self.left), range(area.y, self.top))
        });
        let size = columns.clone().count() * rows.clone().count();
        // For each row, how many free cells stand above each column, that one included.
        let mut heights = vec![0; columns.clone().count()];
        let mut largest = 0;
        for row in rows.map(|row| &self.cells[row * self.width..][columns.clone()]) {
            for (height, &node) in heights.iter_mut().zip(row) {
                *height = if node == FREE { *height + 1 } else { 0 };
            }
            for start in 0..heights.len() {
                let mut lowest = usize::MAX;
                for (width, &height) in heights[start..].iter().enumerate().take_while(|(_, height)| **height > 0) {
                    lowest = lowest.min(height);
                    largest = largest.max(lowest * (width + 1));
                }
            }
        }
        largest as f64 / size as f64
    }

    /// Squares of two by two cells without any element.
    pub(super) fn empty_blocks(&self) -> usize {
        let pairs = self.cells.chunks(self.width).zip(self.cells.chunks(self.width).skip(1));
        let empty = |(a, b): (&[u16], &[u16])| {
            a.windows(2).zip(b.windows(2)).filter(|(a, b)| [a[0], a[1], b[0], b[1]] == [FREE; 4]).count()
        };
        pairs.map(empty).sum()
    }
}

/// The ends of every link in half cells, one list per coordinate.
pub(super) struct Joints {
    pub(super) from_x: Vec<i16>,
    pub(super) from_y: Vec<i16>,
    pub(super) to_x: Vec<i16>,
    pub(super) to_y: Vec<i16>,
}

impl Joints {
    pub(super) fn new(links: &[(NodeId, NodeId)], spots: &[Spot]) -> Self {
        let list = || Vec::with_capacity(links.len());
        let mut joints = Self { from_x: list(), from_y: list(), to_x: list(), to_y: list() };
        for &(from, to) in links {
            let (a, b) = joint(spots[from], spots[to]);
            joints.from_x.push(a.0 as i16);
            joints.from_y.push(a.1 as i16);
            joints.to_x.push(b.0 as i16);
            joints.to_y.push(b.1 as i16);
        }
        joints
    }

    pub(super) fn of(&self, link: usize) -> ((i32, i32), (i32, i32)) {
        let point = |x: &[i16], y: &[i16]| (i32::from(x[link]), i32::from(y[link]));
        (point(&self.from_x, &self.from_y), point(&self.to_x, &self.to_y))
    }
}

/// Free cells between two elements of the same row or column of a frame.
pub(super) fn holes(nodes: &[NodeId], cover: Spot, spots: &[Spot]) -> i32 {
    let gaps = |lines: (i32, i32), across: fn(Spot) -> (i32, i32), along: fn(Spot) -> (i32, i32)| {
        let gap = |line: i32| {
            let on_line =
                nodes.iter().map(|&node| spots[node]).filter(|&spot| across(spot).0 <= line && line <= across(spot).1);
            let (first, last, filled) =
                on_line.map(along).fold((i32::MAX, i32::MIN, 0), |(first, last, filled), range| {
                    (first.min(range.0), last.max(range.1), filled + range.1 - range.0 + 1)
                });
            if filled == 0 { 0 } else { last - first + 1 - filled }
        };
        (lines.0..=lines.1).map(gap).sum::<i32>()
    };
    gaps(cover.y, |spot| spot.y, |spot| spot.x) + gaps(cover.x, |spot| spot.x, |spot| spot.y)
}
