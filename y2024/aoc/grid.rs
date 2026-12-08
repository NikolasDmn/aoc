use crate::geom::{DIRS4, DIRS8, Point};
use std::ops::{Index, IndexMut};

/// Dense row-major grid indexed by [`Point`] (`x` = column, `y` = row).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid<T> {
    pub w: usize,
    pub h: usize,
    pub cells: Vec<T>,
}

impl Grid<char> {
    /// One char per cell. Panics if the lines differ in length or input is empty.
    pub fn parse(input: &str) -> Self {
        let rows: Vec<Vec<char>> = input
            .lines()
            .filter(|l| !l.is_empty())
            .map(|l| l.chars().collect())
            .collect();
        assert!(!rows.is_empty(), "empty grid");
        let w = rows[0].len();
        assert!(rows.iter().all(|r| r.len() == w), "ragged grid");
        Grid {
            w,
            h: rows.len(),
            cells: rows.into_iter().flatten().collect(),
        }
    }
}

impl<T> Grid<T> {
    pub fn from_fn(w: usize, h: usize, mut f: impl FnMut(Point) -> T) -> Self {
        let mut cells = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                cells.push(f(Point::new(x as i64, y as i64)));
            }
        }
        Grid { w, h, cells }
    }

    pub fn in_bounds(&self, p: Point) -> bool {
        p.x >= 0 && p.y >= 0 && (p.x as usize) < self.w && (p.y as usize) < self.h
    }

    fn idx(&self, p: Point) -> usize {
        p.y as usize * self.w + p.x as usize
    }

    pub fn get(&self, p: Point) -> Option<&T> {
        self.in_bounds(p).then(|| &self.cells[self.idx(p)])
    }

    pub fn get_mut(&mut self, p: Point) -> Option<&mut T> {
        if self.in_bounds(p) {
            let i = self.idx(p);
            Some(&mut self.cells[i])
        } else {
            None
        }
    }

    /// In-bounds orthogonal neighbors of `p`.
    pub fn neighbors4(&self, p: Point) -> impl Iterator<Item = Point> + '_ {
        DIRS4
            .iter()
            .map(move |&d| p + d)
            .filter(move |&q| self.in_bounds(q))
    }

    /// In-bounds neighbors of `p` including diagonals.
    pub fn neighbors8(&self, p: Point) -> impl Iterator<Item = Point> + '_ {
        DIRS8
            .iter()
            .map(move |&d| p + d)
            .filter(move |&q| self.in_bounds(q))
    }
    /// In-bounds diagonal neighbors of `p` only (the 4 that `neighbors8` has and
    /// `neighbors4` does not).
    pub fn corners(&self, p: Point) -> impl Iterator<Item = Point> + '_ {
        [(1, -1), (1, 1), (-1, 1), (-1, -1)]
            .into_iter()
            .map(move |(dx, dy)| p + Point::new(dx, dy))
            .filter(move |&q| self.in_bounds(q))
    }

    /// All cells in row-major order.
    pub fn iter(&self) -> impl Iterator<Item = (Point, &T)> + '_ {
        let w = self.w;
        self.cells
            .iter()
            .enumerate()
            .map(move |(i, c)| (Point::new((i % w) as i64, (i / w) as i64), c))
    }

    pub fn points(&self) -> impl Iterator<Item = Point> + '_ {
        self.iter().map(|(p, _)| p)
    }
}

impl<T: PartialEq> Grid<T> {
    pub fn find(&self, target: &T) -> Option<Point> {
        self.iter().find(|(_, c)| *c == target).map(|(p, _)| p)
    }
}

impl<T> Index<Point> for Grid<T> {
    type Output = T;
    fn index(&self, p: Point) -> &T {
        self.get(p).unwrap_or_else(|| panic!("{p:?} out of bounds"))
    }
}

impl<T> IndexMut<Point> for Grid<T> {
    fn index_mut(&mut self, p: Point) -> &mut T {
        self.get_mut(p)
            .unwrap_or_else(|| panic!("{p:?} out of bounds"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Grid<char> {
        Grid::parse("ab#\ncde\n")
    }

    #[test]
    fn parse_and_index() {
        let g = sample();
        assert_eq!((g.w, g.h), (3, 2));
        assert_eq!(g[Point::new(2, 0)], '#');
        assert_eq!(g[Point::new(0, 1)], 'c');
        assert_eq!(g.get(Point::new(3, 0)), None);
        assert_eq!(g.get(Point::new(-1, 0)), None);
    }

    #[test]
    fn find_and_iter() {
        let g = sample();
        assert_eq!(g.find(&'e'), Some(Point::new(2, 1)));
        assert_eq!(g.find(&'z'), None);
        assert_eq!(g.iter().count(), 6);
    }

    #[test]
    fn neighbors() {
        let g = sample();
        let corner: Vec<_> = g.neighbors4(Point::new(0, 0)).collect();
        assert_eq!(corner.len(), 2);
        assert_eq!(g.neighbors8(Point::new(1, 1)).count(), 5);
    }

    #[test]
    fn mutate() {
        let mut g = sample();
        g[Point::new(0, 0)] = 'X';
        assert_eq!(g.cells[0], 'X');
    }

    #[test]
    fn from_fn_layout() {
        let g = Grid::from_fn(2, 2, |p| p.x + 10 * p.y);
        assert_eq!(g.cells, vec![0, 1, 10, 11]);
    }
}
