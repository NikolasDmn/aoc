use num_traits::{NumCast, PrimInt, Signed};
use std::fmt::Debug;
use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

/// Coordinate type for the geometry types: any signed primitive integer
/// (`i8` .. `i128`, `isize`). Everything defaults to `i64`, so plain `Point`
/// means `Point<i64>`.
pub trait Coord: PrimInt + Signed + Debug {}
impl<T: PrimInt + Signed + Debug> Coord for T {}

fn c<T: Coord>(v: i64) -> T {
    NumCast::from(v).expect("direction constant does not fit the coordinate type")
}

/// 2D integer point/vector. `x` is the column, `y` is the row (down is +y).
/// `Point` is `Point<i64>`; use e.g. `Point<i32>` for a smaller type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Point<T = i64> {
    pub x: T,
    pub y: T,
}

impl<T> Point<T> {
    pub const fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T: Coord> Point<T> {
    pub fn manhattan(self, other: Self) -> T {
        Signed::abs(&(self.x - other.x)) + Signed::abs(&(self.y - other.y))
    }

    /// Convert to another coordinate type. `None` if a value does not fit.
    pub fn cast<U: Coord>(self) -> Option<Point<U>> {
        Some(Point::new(NumCast::from(self.x)?, NumCast::from(self.y)?))
    }

    /// Up, right, down, left (clockwise), in this coordinate type.
    pub fn dirs4() -> [Self; 4] {
        DIRS4.map(|d| Point::new(c(d.x), c(d.y)))
    }

    /// Clockwise from up, in this coordinate type.
    pub fn dirs8() -> [Self; 8] {
        DIRS8.map(|d| Point::new(c(d.x), c(d.y)))
    }
}

pub const UP: Point = Point::new(0, -1);
pub const DOWN: Point = Point::new(0, 1);
pub const LEFT: Point = Point::new(-1, 0);
pub const RIGHT: Point = Point::new(1, 0);

/// Up, right, down, left (clockwise). `i64`; see [`Point::dirs4`] for other types.
pub const DIRS4: [Point; 4] = [UP, RIGHT, DOWN, LEFT];
/// Clockwise from up. `i64`; see [`Point::dirs8`] for other types.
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

impl<T: Coord> Add for Point<T> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Point::new(self.x + o.x, self.y + o.y)
    }
}
impl<T: Coord> Sub for Point<T> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Point::new(self.x - o.x, self.y - o.y)
    }
}
impl<T: Coord> Neg for Point<T> {
    type Output = Self;
    fn neg(self) -> Self {
        Point::new(-self.x, -self.y)
    }
}
impl<T: Coord> Mul<T> for Point<T> {
    type Output = Self;
    fn mul(self, k: T) -> Self {
        Point::new(self.x * k, self.y * k)
    }
}
impl<T: Coord> AddAssign for Point<T> {
    fn add_assign(&mut self, o: Self) {
        *self = *self + o;
    }
}
impl<T: Coord> SubAssign for Point<T> {
    fn sub_assign(&mut self, o: Self) {
        *self = *self - o;
    }
}
impl<T> From<(T, T)> for Point<T> {
    fn from((x, y): (T, T)) -> Self {
        Point::new(x, y)
    }
}
impl<T> From<Point<T>> for (T, T) {
    fn from(p: Point<T>) -> (T, T) {
        (p.x, p.y)
    }
}

// ---------------------------------------------------------------------------
// Compass directions
// ---------------------------------------------------------------------------

/// One of the four grid directions, clockwise from north (same order as
/// [`DIRS4`], so `Dir::ALL[i]` matches `DIRS4[i]`). North is up (-y).
///
/// Parse one with [`Dir::from_char`] (or `Dir::try_from(c)`): `^ > v <` and
/// `U R D L` are understood.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Dir {
    /// Up, `(0, -1)`.
    N,
    /// Right, `(1, 0)`.
    E,
    /// Down, `(0, 1)`.
    S,
    /// Left, `(-1, 0)`.
    W,
}

impl Dir {
    /// All four, clockwise from north.
    pub const ALL: [Dir; 4] = [Dir::N, Dir::E, Dir::S, Dir::W];

    /// Position in [`Dir::ALL`] / [`DIRS4`] (N = 0, E = 1, S = 2, W = 3).
    pub const fn index(self) -> usize {
        self as usize
    }

    /// 90° clockwise.
    pub const fn turn_right(self) -> Self {
        Self::ALL[(self as usize + 1) % 4]
    }

    /// 90° counter-clockwise.
    pub const fn turn_left(self) -> Self {
        Self::ALL[(self as usize + 3) % 4]
    }

    /// 180°.
    pub const fn opposite(self) -> Self {
        Self::ALL[(self as usize + 2) % 4]
    }

    /// Unit step as an `i64` [`Point`]. For other coordinate types use
    /// `Point::<i32>::from(dir)`.
    pub const fn delta(self) -> Point {
        DIRS4[self as usize]
    }

    /// `^ > v <` or `U R D L`; `None` for anything else.
    pub const fn from_char(c: char) -> Option<Self> {
        match c {
            '^' | 'U' => Some(Dir::N),
            '>' | 'R' => Some(Dir::E),
            'v' | 'D' => Some(Dir::S),
            '<' | 'L' => Some(Dir::W),
            _ => None,
        }
    }

    /// The arrow for this direction: `^ > v <`.
    pub const fn to_char(self) -> char {
        ['^', '>', 'v', '<'][self as usize]
    }
}

impl TryFrom<char> for Dir {
    type Error = String;
    /// Same as [`Dir::from_char`], with an error message for `?`.
    fn try_from(c: char) -> Result<Self, String> {
        Dir::from_char(c).ok_or_else(|| format!("not a direction: {c:?}"))
    }
}

impl<T: Coord> From<Dir> for Point<T> {
    fn from(d: Dir) -> Self {
        let p = d.delta();
        Point::new(c(p.x), c(p.y))
    }
}

/// `p + dir` steps one cell in that direction.
impl<T: Coord> Add<Dir> for Point<T> {
    type Output = Self;
    fn add(self, d: Dir) -> Self {
        self + Point::from(d)
    }
}

/// `p += dir` steps one cell in that direction.
impl<T: Coord> AddAssign<Dir> for Point<T> {
    fn add_assign(&mut self, d: Dir) {
        *self = *self + d;
    }
}

// ---------------------------------------------------------------------------
// N-dimensional points (dimension fixed at compile time)
// ---------------------------------------------------------------------------

/// Integer point in `N` dimensions. `PointN<3>` is available as [`Point3`].
/// The coordinate type defaults to `i64`: `PointN<3, i32>` for another one.
/// (`Point` stays the 2D type with named `x`/`y` fields; `PointN<2>` converts
/// to and from it.)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PointN<const N: usize, T = i64>(pub [T; N]);

pub type Point3 = PointN<3>;
pub type Point4 = PointN<4>;

impl<const N: usize, T: Coord> Default for PointN<N, T> {
    fn default() -> Self {
        Self::zero()
    }
}

impl<const N: usize> PointN<N, i64> {
    /// The origin, for `i64` coordinates (see [`PointN::zero`] for other types).
    pub const ZERO: Self = Self([0; N]);
}

impl<const N: usize, T: Coord> PointN<N, T> {
    pub fn new(coords: [T; N]) -> Self {
        Self(coords)
    }

    /// The origin.
    pub fn zero() -> Self {
        Self([T::zero(); N])
    }

    pub fn manhattan(self, o: Self) -> T {
        (0..N).fold(T::zero(), |acc, i| acc + Signed::abs(&(self.0[i] - o.0[i])))
    }

    pub fn chebyshev(self, o: Self) -> T {
        (0..N)
            .map(|i| Signed::abs(&(self.0[i] - o.0[i])))
            .max()
            .unwrap_or_else(T::zero)
    }

    /// Squared Euclidean distance (exact, no floats).
    pub fn dist_sq(self, o: Self) -> T {
        (0..N).fold(T::zero(), |acc, i| {
            let d = self.0[i] - o.0[i];
            acc + d * d
        })
    }

    /// Convert to another coordinate type. `None` if a value does not fit.
    pub fn cast<U: Coord>(self) -> Option<PointN<N, U>> {
        let mut out = [U::zero(); N];
        for i in 0..N {
            out[i] = NumCast::from(self.0[i])?;
        }
        Some(PointN(out))
    }

    /// The `2N` unit steps along the axes.
    pub fn axis_dirs() -> Vec<Self> {
        let mut out = Vec::with_capacity(2 * N);
        for i in 0..N {
            for s in [-T::one(), T::one()] {
                let mut co = [T::zero(); N];
                co[i] = s;
                out.push(Self(co));
            }
        }
        out
    }

    /// All `3^N - 1` neighbor offsets, diagonals included.
    pub fn all_dirs() -> Vec<Self> {
        let total = 3usize.pow(N as u32);
        let mut out = Vec::with_capacity(total - 1);
        for code in 0..total {
            let (mut co, mut k) = ([T::zero(); N], code);
            for slot in co.iter_mut() {
                *slot = c::<T>((k % 3) as i64) - T::one();
                k /= 3;
            }
            if co.iter().any(|&v| v != T::zero()) {
                out.push(Self(co));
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

impl<const N: usize, T: Coord> Add for PointN<N, T> {
    type Output = Self;
    fn add(mut self, o: Self) -> Self {
        for i in 0..N {
            self.0[i] = self.0[i] + o.0[i];
        }
        self
    }
}
impl<const N: usize, T: Coord> Sub for PointN<N, T> {
    type Output = Self;
    fn sub(mut self, o: Self) -> Self {
        for i in 0..N {
            self.0[i] = self.0[i] - o.0[i];
        }
        self
    }
}
impl<const N: usize, T: Coord> Neg for PointN<N, T> {
    type Output = Self;
    fn neg(mut self) -> Self {
        for v in self.0.iter_mut() {
            *v = -*v;
        }
        self
    }
}
impl<const N: usize, T: Coord> Mul<T> for PointN<N, T> {
    type Output = Self;
    fn mul(mut self, k: T) -> Self {
        for v in self.0.iter_mut() {
            *v = *v * k;
        }
        self
    }
}
impl<const N: usize, T: Coord> AddAssign for PointN<N, T> {
    fn add_assign(&mut self, o: Self) {
        *self = *self + o;
    }
}
impl<const N: usize, T: Coord> SubAssign for PointN<N, T> {
    fn sub_assign(&mut self, o: Self) {
        *self = *self - o;
    }
}
impl<const N: usize, T> std::ops::Index<usize> for PointN<N, T> {
    type Output = T;
    fn index(&self, i: usize) -> &T {
        &self.0[i]
    }
}
impl<const N: usize, T> From<[T; N]> for PointN<N, T> {
    fn from(co: [T; N]) -> Self {
        Self(co)
    }
}

impl<T: Copy> PointN<2, T> {
    pub fn x(self) -> T {
        self.0[0]
    }
    pub fn y(self) -> T {
        self.0[1]
    }
}
impl<T: Copy> PointN<3, T> {
    pub fn x(self) -> T {
        self.0[0]
    }
    pub fn y(self) -> T {
        self.0[1]
    }
    pub fn z(self) -> T {
        self.0[2]
    }
}
impl<T> From<Point<T>> for PointN<2, T> {
    fn from(p: Point<T>) -> Self {
        Self([p.x, p.y])
    }
}
impl<T: Copy> From<PointN<2, T>> for Point<T> {
    fn from(p: PointN<2, T>) -> Self {
        Point::new(p.0[0], p.0[1])
    }
}

/// 2x2 integer matrix, row-major: `[[a, b], [c, d]]` maps `(x, y)` to
/// `(a*x + b*y, c*x + d*y)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mat2<T = i64>(pub [[T; 2]; 2]);

impl Mat2<i64> {
    /// Identity for `i64` (see [`Mat2::identity`] for other types).
    pub const IDENTITY: Mat2 = Mat2([[1, 0], [0, 1]]);
}

impl<T: Coord> Mat2<T> {
    pub fn identity() -> Self {
        let (o, i) = (T::zero(), T::one());
        Mat2([[i, o], [o, i]])
    }

    pub fn apply(self, p: Point<T>) -> Point<T> {
        let m = self.0;
        Point::new(m[0][0] * p.x + m[0][1] * p.y, m[1][0] * p.x + m[1][1] * p.y)
    }

    /// The 8 symmetries of the square: 4 rotations and 4 reflections.
    pub fn symmetries() -> [Self; 8] {
        let (o, i) = (T::zero(), T::one());
        let n = -i;
        [
            Mat2([[i, o], [o, i]]),
            Mat2([[n, o], [o, i]]),
            Mat2([[i, o], [o, n]]),
            Mat2([[n, o], [o, n]]),
            Mat2([[o, i], [i, o]]),
            Mat2([[o, n], [i, o]]),
            Mat2([[o, i], [n, o]]),
            Mat2([[o, n], [n, o]]),
        ]
    }
}

/// A symmetry of the grid plus a shift: `p -> to[0] + M * (p - from[0])`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Isometry<T = i64> {
    pub m: Mat2<T>,
    pub from: Point<T>,
    pub to: Point<T>,
}

impl<T: Coord> Isometry<T> {
    /// Find the rotation/reflection + shift that sends every `from[i]` to
    /// `to[i]`. Needs at least two non-identical points to pin the matrix
    /// down. If several matrices fit (collinear points), the first is
    /// returned. `None` if nothing fits (for example the spacing differs).
    pub fn fit(from: &[Point<T>], to: &[Point<T>]) -> Option<Self> {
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

    pub fn apply(&self, p: Point<T>) -> Point<T> {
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
    fn dir_turns_and_parsing() {
        for (i, d) in Dir::ALL.into_iter().enumerate() {
            assert_eq!(Point::from(d), DIRS4[i]);
            assert_eq!(d.index(), i);
            assert_eq!(d.turn_right().turn_left(), d);
            assert_eq!(d.turn_right().turn_right(), d.opposite());
            assert_eq!(d.opposite().opposite(), d);
            assert_eq!(Dir::from_char(d.to_char()), Some(d));
        }
        assert_eq!(Dir::N.turn_right(), Dir::E);
        assert_eq!(Dir::N.turn_left(), Dir::W);
        let parsed: Vec<Dir> = "^>v<URDL"
            .chars()
            .map(|c| Dir::try_from(c).unwrap())
            .collect();
        assert_eq!(&parsed[..4], &Dir::ALL);
        assert_eq!(&parsed[4..], &Dir::ALL);
        assert!(Dir::try_from('x').is_err());
        assert_eq!(Point::new(2, 2) + Dir::W, Point::new(1, 2));
        let mut p = Point::<i32>::new(0, 0);
        p += Dir::S;
        assert_eq!(p, Point::new(0, 1));
        assert_eq!(Point::<i8>::from(Dir::N), Point::new(0, -1));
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
        let all = Mat2::<i64>::symmetries();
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

    #[test]
    fn other_coordinate_types() {
        let a = Point::<i32>::new(1, 2);
        let b = Point::<i32>::new(4, -3);
        assert_eq!(a + b, Point::new(5, -1));
        assert_eq!(a.manhattan(b), 8);
        assert_eq!(a * 3, Point::new(3, 6));
        assert_eq!(Point::<i8>::dirs4()[1], Point::new(1i8, 0));
        assert_eq!(Point::<i16>::dirs8().len(), 8);
        assert_eq!(a.cast::<i64>(), Some(Point::new(1i64, 2)));
        assert_eq!(Point::<i64>::new(300, 0).cast::<i8>(), None);

        let p = PointN::<3, i32>::new([1, 2, 3]);
        let q = PointN::<3, i32>::new([4, -2, 0]);
        assert_eq!(p + q, PointN::new([5, 0, 3]));
        assert_eq!(p.manhattan(q), 10);
        assert_eq!(p.chebyshev(q), 4);
        assert_eq!(p.dist_sq(q), 34);
        assert_eq!(PointN::<3, i8>::all_dirs().len(), 26);
        assert_eq!(PointN::<3, i32>::zero(), PointN::default());
        assert_eq!(p.cast::<i64>(), Some(Point3::new([1, 2, 3])));

        let from = [Point::<i32>::new(0, 1), Point::new(2, 0), Point::new(0, 2)];
        let to = [
            Point::<i32>::new(11, 20),
            Point::new(10, 22),
            Point::new(12, 20),
        ];
        let iso = Isometry::fit(&from, &to).unwrap();
        assert_eq!(iso.apply(Point::new(2, 2)), Point::new(12, 22));
        assert_eq!(Mat2::<i32>::identity().apply(a), a);
    }
}
