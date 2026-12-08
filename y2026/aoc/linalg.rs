//! Linear systems: build equations term by term, solve with Gauss-Jordan
//! elimination, ask whether a variable is pinned down.
//!
//! Works over `f64` (tolerance based) or exact fractions
//! (`num_rational::Ratio<i64>` / `Ratio<i128>`), so integer puzzles can stay
//! exact. Several right-hand sides are solved at once, handy when `x` and `y`
//! share their coefficients.
//!
//! ```
//! use aoc::linalg::LinearSystem;
//!
//! // x + y = 3,  x - y = 1
//! let mut sys = LinearSystem::<f64>::new(2, 1);
//! sys.add(&[(0, 1.0), (1, 1.0)], &[3.0]);
//! sys.add(&[(0, 1.0), (1, -1.0)], &[1.0]);
//! let sol = sys.solve();
//! let v = sol.unique(0).unwrap();
//! assert!((v[0] - 2.0).abs() < 1e-9 && (v[1] - 1.0).abs() < 1e-9);
//! ```

use num_rational::Ratio;
use num_traits::{Num, Signed};

/// Number type usable in a [`LinearSystem`].
pub trait Scalar: Clone + PartialOrd + Num + Signed {
    /// "Is this zero?" `f64` uses a tolerance, exact types test for real zero.
    fn is_zero_approx(&self) -> bool {
        self.is_zero()
    }
}

impl Scalar for f64 {
    fn is_zero_approx(&self) -> bool {
        self.abs() < 1e-9
    }
}
impl Scalar for f32 {
    fn is_zero_approx(&self) -> bool {
        self.abs() < 1e-5
    }
}
impl<T: Clone + num_integer::Integer + Signed> Scalar for Ratio<T> {}

/// `A * v = B` where `A` has one column per variable and `B` has `rhs_cols`
/// columns (one independent solution vector per column).
#[derive(Clone, Debug)]
pub struct LinearSystem<T> {
    vars: usize,
    rhs_cols: usize,
    rows: Vec<Vec<T>>,
}

impl<T: Scalar> LinearSystem<T> {
    /// `vars` unknowns, `rhs_cols` right-hand-side columns (use 1 for the
    /// usual `A v = b`).
    pub fn new(vars: usize, rhs_cols: usize) -> Self {
        Self {
            vars,
            rhs_cols,
            rows: Vec::new(),
        }
    }

    /// Add one equation: `sum(coef * var) = rhs`. Variables not listed have
    /// coefficient 0, a variable listed twice is summed. `rhs` has one value
    /// per right-hand-side column.
    pub fn add(&mut self, terms: &[(usize, T)], rhs: &[T]) {
        assert_eq!(rhs.len(), self.rhs_cols, "rhs length must equal rhs_cols");
        let mut row = vec![T::zero(); self.vars + self.rhs_cols];
        for (v, c) in terms {
            assert!(*v < self.vars, "variable id {v} out of range");
            row[*v] = row[*v].clone() + c.clone();
        }
        for (k, r) in rhs.iter().enumerate() {
            row[self.vars + k] = r.clone();
        }
        self.rows.push(row);
    }

    pub fn equations(&self) -> usize {
        self.rows.len()
    }

    /// Gauss-Jordan elimination with partial pivoting.
    pub fn solve(&self) -> Solved<T> {
        let (n, k) = (self.vars, self.rhs_cols);
        let w = n + k;
        let mut rows = self.rows.clone();
        let m = rows.len();
        let mut pivot_row: Vec<Option<usize>> = vec![None; n];
        let mut r = 0;

        for c in 0..n {
            if r >= m {
                break;
            }
            let mut best: Option<(usize, T)> = None;
            for i in r..m {
                if rows[i][c].is_zero_approx() {
                    continue;
                }
                let a = rows[i][c].abs();
                if best.as_ref().is_none_or(|(_, b)| a > *b) {
                    best = Some((i, a));
                }
            }
            let Some((p, _)) = best else { continue };
            rows.swap(r, p);

            let pv = rows[r][c].clone();
            for j in c..w {
                rows[r][j] = rows[r][j].clone() / pv.clone();
            }
            for i in 0..m {
                if i == r {
                    continue;
                }
                let f = rows[i][c].clone();
                if f.is_zero_approx() {
                    continue;
                }
                for j in c..w {
                    rows[i][j] = rows[i][j].clone() - f.clone() * rows[r][j].clone();
                }
            }
            pivot_row[c] = Some(r);
            r += 1;
        }

        // Rows with no pivot have all-zero coefficients: they must have a
        // zero right-hand side too, otherwise the system contradicts itself.
        let consistent = rows[r..]
            .iter()
            .all(|row| row[n..].iter().all(|v| v.is_zero_approx()));

        Solved {
            vars: n,
            rank: r,
            consistent,
            rows,
            pivot_row,
        }
    }
}

/// Result of [`LinearSystem::solve`].
#[derive(Clone, Debug)]
pub struct Solved<T> {
    vars: usize,
    /// Number of independent equations (pivots found).
    pub rank: usize,
    /// `false` if the equations contradict each other (no solution at all).
    pub consistent: bool,
    rows: Vec<Vec<T>>,
    pivot_row: Vec<Option<usize>>,
}

impl<T: Scalar> Solved<T> {
    /// Variables that are not pinned down (they can take any value).
    pub fn free_vars(&self) -> Vec<usize> {
        (0..self.vars)
            .filter(|&v| self.pivot_row[v].is_none())
            .collect()
    }

    /// `true` if the system is consistent and `var` has exactly one possible
    /// value. A variable can be determined even when others are not.
    pub fn is_determined(&self, var: usize) -> bool {
        if !self.consistent {
            return false;
        }
        let Some(r) = self.pivot_row[var] else {
            return false;
        };
        // In reduced form, a pivot row only mentions free variables besides its own.
        (0..self.vars)
            .filter(|&c| c != var)
            .all(|c| self.rows[r][c].is_zero_approx())
    }

    /// Value of `var` in right-hand-side column `rhs`, or `None` if it is not
    /// determined (or the system is inconsistent).
    pub fn value(&self, var: usize, rhs: usize) -> Option<T> {
        if !self.is_determined(var) {
            return None;
        }
        let r = self.pivot_row[var]?;
        Some(self.rows[r][self.vars + rhs].clone())
    }

    /// All variables for right-hand-side column `rhs`, if the whole system has
    /// exactly one solution.
    pub fn unique(&self, rhs: usize) -> Option<Vec<T>> {
        (0..self.vars).map(|v| self.value(v, rhs)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use num_rational::Ratio;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn unique_2x2() {
        let mut s = LinearSystem::<f64>::new(2, 1);
        s.add(&[(0, 1.0), (1, 1.0)], &[3.0]);
        s.add(&[(0, 1.0), (1, -1.0)], &[1.0]);
        let sol = s.solve();
        assert!(sol.consistent);
        assert_eq!(sol.rank, 2);
        let v = sol.unique(0).unwrap();
        assert!(close(v[0], 2.0) && close(v[1], 1.0));
    }

    #[test]
    fn needs_row_swap() {
        let mut s = LinearSystem::<f64>::new(2, 1);
        s.add(&[(1, 1.0)], &[5.0]);
        s.add(&[(0, 2.0), (1, 1.0)], &[9.0]);
        let v = s.solve().unique(0).unwrap();
        assert!(close(v[0], 2.0) && close(v[1], 5.0));
    }

    #[test]
    fn underdetermined_and_partly_determined() {
        // a = 4 pins a; b + c = 1 pins neither.
        let mut s = LinearSystem::<f64>::new(3, 1);
        s.add(&[(0, 1.0)], &[4.0]);
        s.add(&[(1, 1.0), (2, 1.0)], &[1.0]);
        let sol = s.solve();
        assert!(sol.consistent);
        assert_eq!(sol.rank, 2);
        assert!(sol.is_determined(0));
        assert!(!sol.is_determined(1));
        assert_eq!(sol.free_vars(), vec![2]);
        assert!(close(sol.value(0, 0).unwrap(), 4.0));
        assert_eq!(sol.value(1, 0), None);
        assert_eq!(sol.unique(0), None);
    }

    #[test]
    fn inconsistent() {
        let mut s = LinearSystem::<f64>::new(1, 1);
        s.add(&[(0, 1.0)], &[1.0]);
        s.add(&[(0, 1.0)], &[2.0]);
        let sol = s.solve();
        assert!(!sol.consistent);
        assert_eq!(sol.value(0, 0), None);
    }

    #[test]
    fn redundant_equation_is_fine() {
        let mut s = LinearSystem::<f64>::new(1, 1);
        s.add(&[(0, 1.0)], &[3.0]);
        s.add(&[(0, 2.0)], &[6.0]);
        let sol = s.solve();
        assert!(sol.consistent);
        assert_eq!(sol.rank, 1);
        assert!(close(sol.value(0, 0).unwrap(), 3.0));
    }

    #[test]
    fn several_right_hand_sides() {
        // same coefficients, x and y columns
        let mut s = LinearSystem::<f64>::new(2, 2);
        s.add(&[(0, 1.0), (1, 1.0)], &[3.0, 10.0]);
        s.add(&[(0, 1.0), (1, -1.0)], &[1.0, 4.0]);
        let sol = s.solve();
        let (x, y) = (sol.unique(0).unwrap(), sol.unique(1).unwrap());
        assert!(close(x[0], 2.0) && close(x[1], 1.0));
        assert!(close(y[0], 7.0) && close(y[1], 3.0));
    }

    #[test]
    fn exact_fractions() {
        type R = Ratio<i64>;
        let r = |n: i64| R::from_integer(n);
        // 3a + b = 1,  a + 3b = 0  ->  a = 3/8, b = -1/8
        let mut s = LinearSystem::<R>::new(2, 1);
        s.add(&[(0, r(3)), (1, r(1))], &[r(1)]);
        s.add(&[(0, r(1)), (1, r(3))], &[r(0)]);
        let v = s.solve().unique(0).unwrap();
        assert_eq!(v[0], R::new(3, 8));
        assert_eq!(v[1], R::new(-1, 8));
    }

    // F is static, LZ = LX + 10, F = (LX + LZ) / 2  =>  LX = F - 5.
    // Plain rule propagation cannot do this, elimination can.
    #[test]
    fn mutually_dependent_midpoint() {
        type R = Ratio<i64>;
        let r = |n: i64| R::from_integer(n);
        let (lx, lz, f) = (0, 1, 2);
        let mut s = LinearSystem::<R>::new(3, 1);
        s.add(&[(f, r(1))], &[r(9960)]);
        s.add(&[(lz, r(1)), (lx, r(-1))], &[r(10)]);
        s.add(&[(f, r(2)), (lx, r(-1)), (lz, r(-1))], &[r(0)]);
        let sol = s.solve();
        assert_eq!(sol.value(lx, 0), Some(r(9955)));
        assert_eq!(sol.value(lz, 0), Some(r(9965)));
    }
}
