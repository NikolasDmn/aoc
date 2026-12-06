use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

/// 2D integer point/vector. `x` is the column, `y` is the row (down is +y).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

impl Point {
    pub const fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    pub fn manhattan(self, other: Point) -> i64 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }
}

pub const UP: Point = Point::new(0, -1);
pub const DOWN: Point = Point::new(0, 1);
pub const LEFT: Point = Point::new(-1, 0);
pub const RIGHT: Point = Point::new(1, 0);

/// Up, right, down, left (clockwise).
pub const DIRS4: [Point; 4] = [UP, RIGHT, DOWN, LEFT];
/// Clockwise from up.
pub const DIRS8: [Point; 8] = [
    Point::new(0, -1),
    Point::new(1, -1),
    Point::new(1, 0),
    Point::new(1, 1),
    Point::new(0, 1),
    Point::new(-1, 1),
    Point::new(-1, 0),
    Point::new(-1, -1),
];

impl Add for Point {
    type Output = Point;
    fn add(self, o: Point) -> Point {
        Point::new(self.x + o.x, self.y + o.y)
    }
}
impl Sub for Point {
    type Output = Point;
    fn sub(self, o: Point) -> Point {
        Point::new(self.x - o.x, self.y - o.y)
    }
}
impl Neg for Point {
    type Output = Point;
    fn neg(self) -> Point {
        Point::new(-self.x, -self.y)
    }
}
impl Mul<i64> for Point {
    type Output = Point;
    fn mul(self, k: i64) -> Point {
        Point::new(self.x * k, self.y * k)
    }
}
impl AddAssign for Point {
    fn add_assign(&mut self, o: Point) {
        *self = *self + o;
    }
}
impl SubAssign for Point {
    fn sub_assign(&mut self, o: Point) {
        *self = *self - o;
    }
}
impl From<(i64, i64)> for Point {
    fn from((x, y): (i64, i64)) -> Point {
        Point::new(x, y)
    }
}
impl From<Point> for (i64, i64) {
    fn from(p: Point) -> (i64, i64) {
        (p.x, p.y)
    }
}

// ---------------------------------------------------------------------------
// N-dimensional points (dimension fixed at compile time)
// ---------------------------------------------------------------------------

/// Integer point in `N` dimensions. `PointN<3>` is available as [`Point3`].
/// (`Point` stays the 2D type with named `x`/`y` fields; `PointN<2>` converts
/// to and from it.)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PointN<const N: usize>(pub [i64; N]);

pub type Point3 = PointN<3>;
pub type Point4 = PointN<4>;

impl<const N: usize> Default for PointN<N> {
    fn default() -> Self {
        Self([0; N])
    }
}

impl<const N: usize> PointN<N> {
    pub const ZERO: Self = Self([0; N]);

    pub fn new(coords: [i64; N]) -> Self {
        Self(coords)
    }

    pub fn manhattan(self, o: Self) -> i64 {
        (0..N).map(|i| (self.0[i] - o.0[i]).abs()).sum()
    }

    pub fn chebyshev(self, o: Self) -> i64 {
        (0..N)
            .map(|i| (self.0[i] - o.0[i]).abs())
            .max()
            .unwrap_or(0)
    }

    /// Squared Euclidean distance (exact, no floats).
    pub fn dist_sq(self, o: Self) -> i64 {
        (0..N).map(|i| (self.0[i] - o.0[i]).pow(2)).sum()
    }

    /// The `2N` unit steps along the axes.
    pub fn axis_dirs() -> Vec<Self> {
        let mut out = Vec::with_capacity(2 * N);
        for i in 0..N {
            for s in [-1, 1] {
                let mut c = [0; N];
                c[i] = s;
                out.push(Self(c));
            }
        }
        out
    }

    /// All `3^N - 1` neighbor offsets, diagonals included.
    pub fn all_dirs() -> Vec<Self> {
        let total = 3usize.pow(N as u32);
        let mut out = Vec::with_capacity(total - 1);
        for code in 0..total {
            let (mut c, mut k) = ([0i64; N], code);
            for slot in c.iter_mut() {
                *slot = (k % 3) as i64 - 1;
                k /= 3;
            }
            if c.iter().any(|&v| v != 0) {
                out.push(Self(c));
            }
        }
        out
    }

    /// Axis neighbors of this point.
    pub fn neighbors(self) -> impl Iterator<Item = Self> {
        Self::axis_dirs().into_iter().map(move |d| self + d)
    }

    /// Neighbors including diagonals.
    pub fn neighbors_all(self) -> impl Iterator<Item = Self> {
        Self::all_dirs().into_iter().map(move |d| self + d)
    }
}

impl<const N: usize> Add for PointN<N> {
    type Output = Self;
    fn add(mut self, o: Self) -> Self {
        for i in 0..N {
            self.0[i] += o.0[i];
        }
        self
    }
}
impl<const N: usize> Sub for PointN<N> {
    type Output = Self;
    fn sub(mut self, o: Self) -> Self {
        for i in 0..N {
            self.0[i] -= o.0[i];
        }
        self
    }
}
impl<const N: usize> Neg for PointN<N> {
    type Output = Self;
    fn neg(mut self) -> Self {
        for v in self.0.iter_mut() {
            *v = -*v;
        }
        self
    }
}
impl<const N: usize> Mul<i64> for PointN<N> {
    type Output = Self;
    fn mul(mut self, k: i64) -> Self {
        for v in self.0.iter_mut() {
            *v *= k;
        }
        self
    }
}
impl<const N: usize> AddAssign for PointN<N> {
    fn add_assign(&mut self, o: Self) {
        *self = *self + o;
    }
}
impl<const N: usize> SubAssign for PointN<N> {
    fn sub_assign(&mut self, o: Self) {
        *self = *self - o;
    }
}
impl<const N: usize> std::ops::Index<usize> for PointN<N> {
    type Output = i64;
    fn index(&self, i: usize) -> &i64 {
        &self.0[i]
    }
}
impl<const N: usize> From<[i64; N]> for PointN<N> {
    fn from(c: [i64; N]) -> Self {
        Self(c)
    }
}

impl PointN<2> {
    pub fn x(self) -> i64 {
        self.0[0]
    }
    pub fn y(self) -> i64 {
        self.0[1]
    }
}
impl PointN<3> {
    pub fn x(self) -> i64 {
        self.0[0]
    }
    pub fn y(self) -> i64 {
        self.0[1]
    }
    pub fn z(self) -> i64 {
        self.0[2]
    }
}
impl From<Point> for PointN<2> {
    fn from(p: Point) -> Self {
        Self([p.x, p.y])
    }
}
impl From<PointN<2>> for Point {
    fn from(p: PointN<2>) -> Self {
        Point::new(p.0[0], p.0[1])
    }
}

/// 2x2 integer matrix, row-major: `[[a, b], [c, d]]` maps `(x, y)` to
/// `(a*x + b*y, c*x + d*y)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mat2(pub [[i64; 2]; 2]);

impl Mat2 {
    pub const IDENTITY: Mat2 = Mat2([[1, 0], [0, 1]]);

    pub fn apply(self, p: Point) -> Point {
        let m = self.0;
        Point::new(m[0][0] * p.x + m[0][1] * p.y, m[1][0] * p.x + m[1][1] * p.y)
    }

    /// The 8 symmetries of the square: 4 rotations and 4 reflections.
    pub fn symmetries() -> [Mat2; 8] {
        [
            Mat2([[1, 0], [0, 1]]),
            Mat2([[-1, 0], [0, 1]]),
            Mat2([[1, 0], [0, -1]]),
            Mat2([[-1, 0], [0, -1]]),
            Mat2([[0, 1], [1, 0]]),
            Mat2([[0, -1], [1, 0]]),
            Mat2([[0, 1], [-1, 0]]),
            Mat2([[0, -1], [-1, 0]]),
        ]
    }
}

/// A symmetry of the grid plus a shift: `p -> to[0] + M * (p - from[0])`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Isometry {
    pub m: Mat2,
    pub from: Point,
    pub to: Point,
}

impl Isometry {
    /// Find the rotation/reflection + shift that sends every `from[i]` to
    /// `to[i]`. Needs at least two non-identical points to pin the matrix
    /// down. If several matrices fit (collinear points), the first is
    /// returned. `None` if nothing fits (for example the spacing differs).
    pub fn fit(from: &[Point], to: &[Point]) -> Option<Isometry> {
        assert_eq!(from.len(), to.len(), "from/to length mismatch");
        assert!(!from.is_empty(), "need at least one point");
        Mat2::symmetries().into_iter().find_map(|m| {
            let ok = from
                .iter()
                .zip(to)
                .all(|(&f, &t)| m.apply(f - from[0]) == t - to[0]);
            ok.then_some(Isometry {
                m,
                from: from[0],
                to: to[0],
            })
        })
    }

    pub fn apply(&self, p: Point) -> Point {
        self.to + self.m.apply(p - self.from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_ops() {
        let a = Point::new(1, 2);
        let b = Point::new(4, -3);
        assert_eq!(a + b, Point::new(5, -1));
        assert_eq!(a - b, Point::new(-3, 5));
        assert_eq!(-a, Point::new(-1, -2));
        assert_eq!(a * 3, Point::new(3, 6));
        assert_eq!(a.manhattan(b), 8);
    }

    #[test]
    fn point_n() {
        let a = Point3::new([1, 2, 3]);
        let b = Point3::new([4, -2, 0]);
        assert_eq!(a + b, Point3::new([5, 0, 3]));
        assert_eq!(a - b, Point3::new([-3, 4, 3]));
        assert_eq!(-a, Point3::new([-1, -2, -3]));
        assert_eq!(a * 2, Point3::new([2, 4, 6]));
        assert_eq!(a.manhattan(b), 3 + 4 + 3);
        assert_eq!(a.chebyshev(b), 4);
        assert_eq!(a.dist_sq(b), 9 + 16 + 9);
        assert_eq!((a.x(), a.y(), a.z()), (1, 2, 3));
        assert_eq!(Point3::axis_dirs().len(), 6);
        assert_eq!(Point3::all_dirs().len(), 26);
        assert_eq!(PointN::<2>::all_dirs().len(), 8);
        assert_eq!(PointN::<4>::all_dirs().len(), 80);
        assert!(!Point3::all_dirs().contains(&Point3::ZERO));
        assert_eq!(a.neighbors().count(), 6);
        assert_eq!(
            Point::from(PointN::<2>::from(Point::new(7, 8))),
            Point::new(7, 8)
        );
    }

    #[test]
    fn symmetries_are_distinct_and_preserve_length() {
        let all = Mat2::symmetries();
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert_ne!(a, b);
            }
            let p = Point::new(3, 5);
            let q = a.apply(p);
            assert_eq!(p.x * p.x + p.y * p.y, q.x * q.x + q.y * q.y);
        }
    }

    // AoC 2026 day 6 part 2 example:
    //   4 9 2
    //   1 6 5      1 -> (11,20), 2 -> (10,22), 3 -> (12,20), expect 7 -> (12,22)
    //   3 8 7
    #[test]
    fn aoc_2026_day6_example() {
        let from = [Point::new(0, 1), Point::new(2, 0), Point::new(0, 2)];
        let to = [Point::new(11, 20), Point::new(10, 22), Point::new(12, 20)];
        let iso = Isometry::fit(&from, &to).expect("fit");
        assert_eq!(iso.apply(Point::new(2, 2)), Point::new(12, 22));
    }

    #[test]
    fn fit_none_when_spacing_differs() {
        let from = [Point::new(0, 0), Point::new(1, 0)];
        let to = [Point::new(0, 0), Point::new(2, 0)];
        assert_eq!(Isometry::fit(&from, &to), None);
    }
}
