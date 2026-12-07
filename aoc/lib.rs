//! Advent of Code toolkit.
//!
//! - [`runner`]: `solution!` macro, sample/real runner, flags, bench,
//!   `--watch`, `debug!`; `solution!` also adds a sample test per part, so
//!   `cargo test` checks every day's sample against `EXPECTED`
//! - [`graph`]:  `Graph`, `WeightedGraph`, BFS, A*, Dijkstra, MST, toposort
//! - [`grid`]:   `Grid<T>` with `Point` indexing, neighbor iterators, rays,
//!   `parse_with`, transpose/rotate, `regions`, `flood_fill`, `Display`
//! - [`geom`]:   `Point`, `PointN<N>`, directions (`Dir`, `DIRS4`), symmetry
//!   matrices, `Isometry`
//! - [`cycle`]:  `find_cycle` (Brent) and `nth_iter` for huge step counts
//! - [`parse`]:  `ints`, `paragraphs`, `scan!`
//! - [`math`]:   gcd/lcm, CRT, modular arithmetic, primes
//! - [`interval`]: `Interval`, `IntervalSet`
//! - [`ds`]:     `UnionFind`
//! - [`viz`]:    terminal frames and grid rendering (`--viz`)
//! - [`memtrack`]: exact peak-heap measurement (counting allocator)
//! - [`submit`]: answer submission (`--submit`)
//! - [`timing`]: `time!("label", expr)` section timer (`--time`)
//! - [`prelude`]: `use aoc::prelude::*;` brings in the commonly used items
//!
//! `aoc::HashMap` / `aoc::HashSet` are Fx-hashed (much faster for small keys,
//! and deterministic iteration order). Create them with `HashMap::default()`,
//! since `HashMap::new()` only exists for the default std hasher.

pub mod cycle;
pub mod ds;
pub mod geom;
pub mod graph;
pub mod grid;
pub mod interval;
pub mod math;
pub mod memtrack;
pub mod parse;
mod runner;
pub mod submit;
pub mod timing;
pub mod viz;

// Keep `aoc::run`, `aoc::Kind`, `aoc::solution!`, `aoc::debug!` etc. at the root.
pub use runner::*;

pub use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet};
pub type HashMap<K, V> = FxHashMap<K, V>;
pub type HashSet<T> = FxHashSet<T>;

pub use itertools;
pub use rayon;

/// `Result` with a boxed error: lets a solver use `?` on parse errors, and
/// `.ok_or("message")?` on `Option`s.
pub type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// `use aoc::prelude::*;` at the top of a day.
pub mod prelude {
    pub use crate::cycle::{find_cycle, nth_iter};
    pub use crate::ds::UnionFind;
    pub use crate::geom::{
        Coord, DIRS4, DIRS8, DOWN, Dir, Isometry, LEFT, Mat2, Point, Point3, Point4, PointN, RIGHT,
        UP,
    };
    pub use crate::graph::{Graph, WeightedGraph, astar, dijkstra};
    pub use crate::grid::Grid;
    pub use crate::interval::{Interval, IntervalSet};
    pub use crate::math::{
        crt, factorize, gcd, gcd_all, is_prime, isqrt, lcm, lcm_all, mod_inv, mod_pow, mul_mod,
        sieve,
    };
    pub use crate::parse::{ints, paragraphs};
    pub use crate::{HashMap, HashSet, Res};
    pub use crate::{Kind, debug, scan, time, viz};
    pub use itertools::Itertools;
    pub use rayon::prelude::*;
    pub use std::collections::VecDeque;
}
