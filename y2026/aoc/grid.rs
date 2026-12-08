use crate::geom::{DIRS4, DIRS8, Point};
use std::fmt::{self, Display};
use std::ops::{Index, IndexMut};

/// Dense row-major grid indexed by [`Point`] (`x` = column, `y` = row).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid<T> {
    /// Number of columns.
    pub w: usize,
    /// Number of rows.
    pub h: usize,
    /// Cells in row-major order: `cells[y * w + x]`.
    pub cells: Vec<T>,
}

impl Grid<char> {
    /// One char per cell. Blank lines are skipped. Panics if the lines differ
    /// in length or the input is empty.
    pub fn parse(input: &str) -> Self {
        Grid::parse_with(input, |c| c)
    }
}

impl Grid<u8> {
    /// One byte per cell: 4x smaller and faster than `Grid<char>`. ASCII input
    /// only. Panics if the lines differ in length or input is empty.
    pub fn parse_bytes(input: &str) -> Self {
        let rows: Vec<&[u8]> = input
            .lines()
            .filter(|l| !l.is_empty())
            .map(|l| l.as_bytes())
            .collect();
        assert!(!rows.is_empty(), "empty grid");
        let w = rows[0].len();
        assert!(rows.iter().all(|r| r.len() == w), "ragged grid");
        Grid {
            w,
            h: rows.len(),
            cells: rows.concat(),
        }
    }
}

impl<T> Grid<T> {
    /// Like [`Grid::parse`], but `f` turns each char into a cell of any type:
    /// `Grid::parse_with(input, |c| c == '#')` or
    /// `Grid::parse_with(input, |c| c.to_digit(10).unwrap())`.
    pub fn parse_with(input: &str, mut f: impl FnMut(char) -> T) -> Self {
        let mut w = None;
        let mut h = 0;
        let mut cells = Vec::with_capacity(input.len());
        for line in input.lines().filter(|l| !l.is_empty()) {
            let before = cells.len();
            cells.extend(line.chars().map(&mut f));
            let len = cells.len() - before;
            assert_eq!(*w.get_or_insert(len), len, "ragged grid (row {h})");
            h += 1;
        }
        let w = w.expect("empty grid");
        Grid { w, h, cells }
    }

    /// `w` x `h` grid whose cell at `p` is `f(p)`.
    pub fn from_fn(w: usize, h: usize, mut f: impl FnMut(Point) -> T) -> Self {
        let mut cells = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                cells.push(f(Point::new(x as i64, y as i64)));
            }
        }
        Grid { w, h, cells }
    }

    /// Whether `p` lies inside the grid.
    pub fn in_bounds(&self, p: Point) -> bool {
        p.x >= 0 && p.y >= 0 && (p.x as usize) < self.w && (p.y as usize) < self.h
    }

    fn idx(&self, p: Point) -> usize {
        p.y as usize * self.w + p.x as usize
    }

    fn point_at(&self, i: usize) -> Point {
        Point::new((i % self.w) as i64, (i / self.w) as i64)
    }

    /// The cell at `p`, or `None` out of bounds.
    pub fn get(&self, p: Point) -> Option<&T> {
        self.in_bounds(p).then(|| &self.cells[self.idx(p)])
    }

    /// Mutable cell at `p`, or `None` out of bounds.
    pub fn get_mut(&mut self, p: Point) -> Option<&mut T> {
        if self.in_bounds(p) {
            let i = self.idx(p);
            Some(&mut self.cells[i])
        } else {
            None
        }
    }

    /// `p` wrapped into the grid as on a torus: `x mod w`, `y mod h` (always
    /// non-negative). Use it as `g[g.wrap(p)]`. Panics on an empty grid.
    pub fn wrap(&self, p: Point) -> Point {
        assert!(self.w > 0 && self.h > 0, "wrap on an empty grid");
        Point::new(p.x.rem_euclid(self.w as i64), p.y.rem_euclid(self.h as i64))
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

    /// Cells seen walking from `p` in steps of `d` (a [`Point`] or a
    /// [`Dir`](crate::geom::Dir)): starts at `p + d` (not `p` itself) and
    /// stops at the edge. `g.ray(p, d).take(3)` gives the next three cells.
    /// Panics if `d` is zero.
    pub fn ray(&self, p: Point, d: impl Into<Point>) -> impl Iterator<Item = (Point, &T)> + '_ {
        let d = d.into();
        assert!(d != Point::new(0, 0), "ray with a zero step");
        std::iter::successors(Some(p + d), move |&q| Some(q + d))
            .map_while(move |q| self.get(q).map(|c| (q, c)))
    }

    /// All cells in row-major order.
    pub fn iter(&self) -> impl Iterator<Item = (Point, &T)> + '_ {
        let w = self.w;
        self.cells
            .iter()
            .enumerate()
            .map(move |(i, c)| (Point::new((i % w) as i64, (i / w) as i64), c))
    }

    /// Every point of the grid in row-major order.
    pub fn points(&self) -> impl Iterator<Item = Point> + '_ {
        self.iter().map(|(p, _)| p)
    }

    /// The rows, top to bottom, as slices.
    pub fn rows(&self) -> impl DoubleEndedIterator<Item = &[T]> + ExactSizeIterator + '_ {
        self.cells.chunks_exact(self.w.max(1))
    }

    /// Column `x`, top to bottom. Panics if `x >= w`.
    pub fn col(&self, x: usize) -> impl Iterator<Item = &T> + '_ {
        assert!(x < self.w, "column {x} out of bounds (w = {})", self.w);
        self.cells.iter().skip(x).step_by(self.w)
    }

    /// Number of cells for which `f` is true.
    pub fn count(&self, mut f: impl FnMut(&T) -> bool) -> usize {
        self.cells.iter().filter(|c| f(c)).count()
    }

    /// Connected groups of points (4-connectivity): two neighbors `a`, `b`
    /// share a group when `same(&g[a], &g[b])` is true. Every point lands in
    /// exactly one group. Groups come in row-major order of their first
    /// point, and each lists its points in BFS order from that point.
    ///
    /// `g.regions(|a, b| a == b)` gives the regions of equal cells.
    pub fn regions(&self, mut same: impl FnMut(&T, &T) -> bool) -> Vec<Vec<Point>> {
        let mut seen = vec![false; self.cells.len()];
        let mut out = Vec::new();
        for i in 0..self.cells.len() {
            if !seen[i] {
                let start = self.point_at(i);
                out.push(self.fill(start, &mut seen, |a, b| same(&self[a], &self[b])));
            }
        }
        out
    }

    /// Points reachable from `start` through orthogonal steps onto cells for
    /// which `passable` is true, in BFS order (`start` first). Empty if
    /// `start` is out of bounds or not passable itself.
    pub fn flood_fill(&self, start: Point, mut passable: impl FnMut(&T) -> bool) -> Vec<Point> {
        if !self.get(start).is_some_and(&mut passable) {
            return Vec::new();
        }
        let mut seen = vec![false; self.cells.len()];
        self.fill(start, &mut seen, |_, q| passable(&self[q]))
    }

    /// BFS from `start` over unseen neighbors `q` of `p` with `link(p, q)`.
    fn fill(
        &self,
        start: Point,
        seen: &mut [bool],
        mut link: impl FnMut(Point, Point) -> bool,
    ) -> Vec<Point> {
        seen[self.idx(start)] = true;
        let mut out = vec![start];
        let mut i = 0;
        while let Some(&p) = out.get(i) {
            i += 1;
            for q in self.neighbors4(p) {
                let j = self.idx(q);
                if !seen[j] && link(p, q) {
                    seen[j] = true;
                    out.push(q);
                }
            }
        }
        out
    }
}

impl<T: Clone> Grid<T> {
    /// Rows become columns: the cell at `(x, y)` moves to `(y, x)`.
    pub fn transpose(&self) -> Self {
        Grid::from_fn(self.h, self.w, |p| self[Point::new(p.y, p.x)].clone())
    }

    /// Rotated 90° clockwise: the top row becomes the right column.
    pub fn rotate_cw(&self) -> Self {
        let h = self.h as i64;
        Grid::from_fn(self.h, self.w, |p| {
            self[Point::new(p.y, h - 1 - p.x)].clone()
        })
    }
}

impl<T: PartialEq> Grid<T> {
    /// First point (row-major) holding `target`.
    pub fn find(&self, target: &T) -> Option<Point> {
        self.iter().find(|(_, c)| *c == target).map(|(p, _)| p)
    }

    /// Every point holding `target`, in row-major order.
    pub fn points_of<'a>(&'a self, target: &'a T) -> impl Iterator<Item = Point> + 'a {
        self.iter()
            .filter(move |(_, c)| *c == target)
            .map(|(p, _)| p)
    }

    /// Same as [`Grid::points_of`]: every point holding `target`.
    pub fn find_all<'a>(&'a self, target: &'a T) -> impl Iterator<Item = Point> + 'a {
        self.points_of(target)
    }
}

/// One row per line (no trailing newline), cells printed with `Display`, so
/// `Grid::parse(&g.to_string()) == g` for a char grid.
impl<T: Display> Display for Grid<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (y, row) in self.rows().enumerate() {
            if y > 0 {
                writeln!(f)?;
            }
            for c in row {
                write!(f, "{c}")?;
            }
        }
        Ok(())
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
    use crate::geom::{DOWN, Dir, RIGHT};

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
    #[should_panic(expected = "ragged")]
    fn parse_rejects_ragged() {
        Grid::parse("ab\nc\n");
    }

    #[test]
    fn find_and_iter() {
        let g = sample();
        assert_eq!(g.find(&'e'), Some(Point::new(2, 1)));
        assert_eq!(g.find(&'z'), None);
        assert_eq!(g.iter().count(), 6);
    }

    #[test]
    fn points_of_and_find_all() {
        let g = Grid::parse("#.#\n.##\n");
        let hashes: Vec<_> = g.points_of(&'#').collect();
        assert_eq!(
            hashes,
            [(0, 0), (2, 0), (1, 1), (2, 1)].map(Point::from).to_vec()
        );
        assert_eq!(g.find_all(&'.').count(), 2);
        assert_eq!(g.find_all(&'x').count(), 0);
    }

    #[test]
    fn neighbors() {
        let g = sample();
        let corner: Vec<_> = g.neighbors4(Point::new(0, 0)).collect();
        assert_eq!(corner.len(), 2);
        assert_eq!(g.neighbors8(Point::new(1, 1)).count(), 5);
        assert_eq!(g.corners(Point::new(1, 1)).count(), 2);
    }

    #[test]
    fn ray_walks_to_the_edge() {
        let g = Grid::parse("abcd\nefgh\nijkl\n");
        let right: String = g.ray(Point::new(0, 0), RIGHT).map(|(_, c)| *c).collect();
        assert_eq!(right, "bcd");
        let diag: Vec<_> = g.ray(Point::new(0, 0), Point::new(1, 1)).collect();
        assert_eq!(
            diag,
            vec![(Point::new(1, 1), &'f'), (Point::new(2, 2), &'k')]
        );
        assert_eq!(g.ray(Point::new(0, 0), DOWN).take(1).count(), 1);
        assert_eq!(g.ray(Point::new(0, 0), Dir::N).count(), 0);
        assert_eq!(
            g.ray(Point::new(3, 0), Point::new(-1, 0)).take(4).count(),
            3
        );
    }

    #[test]
    fn parse_with_other_types() {
        let g = Grid::parse_with("12\n34\n", |c| c.to_digit(10).unwrap());
        assert_eq!(g.cells, vec![1, 2, 3, 4]);
        let walls = Grid::parse_with("#.\n.#\n", |c| c == '#');
        assert_eq!(walls.count(|&b| b), 2);
    }

    #[test]
    fn transpose_and_rotate() {
        let g = Grid::parse("abc\ndef\n");
        assert_eq!(g.transpose(), Grid::parse("ad\nbe\ncf\n"));
        assert_eq!(g.rotate_cw(), Grid::parse("da\neb\nfc\n"));
        let mut r = g.clone();
        for _ in 0..4 {
            r = r.rotate_cw();
        }
        assert_eq!(r, g);
        assert_eq!(g.transpose().transpose(), g);
    }

    #[test]
    fn rows_cols_count() {
        let g = Grid::parse("abc\ndef\n");
        let rows: Vec<String> = g.rows().map(|r| r.iter().collect()).collect();
        assert_eq!(rows, ["abc", "def"]);
        assert_eq!(g.rows().len(), 2);
        assert_eq!(g.col(1).collect::<String>(), "be");
        assert_eq!(g.count(|&c| c > 'b'), 4);
    }

    #[test]
    fn wrap_is_toroidal() {
        let g = Grid::parse("abc\ndef\n");
        assert_eq!(g.wrap(Point::new(3, 0)), Point::new(0, 0));
        assert_eq!(g.wrap(Point::new(-1, -1)), Point::new(2, 1));
        assert_eq!(g[g.wrap(Point::new(-4, 5))], 'f');
    }

    #[test]
    fn display_round_trips() {
        let g = sample();
        assert_eq!(g.to_string(), "ab#\ncde");
        assert_eq!(Grid::parse(&g.to_string()), g);
        let nums = Grid::from_fn(2, 2, |p| p.x + p.y);
        assert_eq!(format!("{nums}"), "01\n12");
    }

    #[test]
    fn regions_and_flood_fill() {
        let g = Grid::parse("AAB\nABB\nCCB\n");
        let regions = g.regions(|a, b| a == b);
        let sizes: Vec<usize> = regions.iter().map(Vec::len).collect();
        assert_eq!(sizes, [3, 4, 2]);
        assert_eq!(regions[0][0], Point::new(0, 0));
        assert_eq!(regions.iter().map(Vec::len).sum::<usize>(), 9);
        // diagonal 'A's are separate regions (4-connectivity)
        assert_eq!(Grid::parse("A.\n.A\n").regions(|a, b| a == b).len(), 4);

        let maze = Grid::parse("..#\n#.#\n..#\n");
        let reach = maze.flood_fill(Point::new(0, 0), |&c| c == '.');
        assert_eq!(reach.len(), 5);
        assert_eq!(reach[0], Point::new(0, 0));
        assert!(maze.flood_fill(Point::new(2, 0), |&c| c == '.').is_empty());
        assert!(maze.flood_fill(Point::new(9, 9), |&c| c == '.').is_empty());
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
