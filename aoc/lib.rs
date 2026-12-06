//! A//! Advent of Code toolkit.
//!
//! - [`runner`]: `solution!` macro, sample/real runner, flags, bench, `debug!`
//! - [`graph`]:  `Graph`, `WeightedGraph`, BFS, A*, Dijkstra, MST, toposort
//! - [`grid`]:   `Grid<T>` with `Point` indexing and neighbor iterators
//! - [`geom`]:   `Point`, `PointN<N>`, directions, symmetry matrices, `Isometry`
//! - [`parse`]:  `ints`, `paragraphs`, `scan!`
//! - [`math`]:   gcd/lcm, CRT, modular arithmetic, primes
//! - [`interval`]: `Interval`, `IntervalSet`
//! - [`ds`]:     `UnionFind`
//! - [`viz`]:    terminal frames and grid rendering (`--viz`)
//! - [`memtrack`]: exact peak-heap measurement (counting allocator)
//! - [`submit`]: answer submission (`--submit`)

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
pub mod viz;

// Keep `aoc::run`, `aoc::Kind`, `aoc::solution!`, `aoc::debug!` etc. at the root.
pub use runner::*;
