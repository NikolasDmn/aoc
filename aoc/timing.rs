//! `aoc::time!("label", expr)`: time part of a solver.
//!
//! Prints `⏱  label: 1.23ms` and returns the value of `expr`. Silent unless
//! the binary was run with `--time` (or `-t`, or `--verbose`), and always
//! silent during `--bench` loops and `--machine` runs.
//!
//! ```ignore
//! let grid = aoc::time!("parse", Grid::parse(input));
//! let n = aoc::time!("search", { /* any block */ 42 });
//! ```
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

static ENABLED: AtomicBool = AtomicBool::new(false);

pub fn set_enabled(on: bool) {
    ENABLED.store(on, Relaxed);
}

pub fn enabled() -> bool {
    ENABLED.load(Relaxed)
}

#[macro_export]
macro_rules! time {
    ($label:expr, $body:expr) => {{
        let __start = ::std::time::Instant::now();
        let __out = $body;
        if $crate::timing::enabled() {
            println!("   ⏱  {}: {:.2?}", $label, __start.elapsed());
        }
        __out
    }};
}

#[cfg(test)]
mod tests {
    #[test]
    fn returns_the_value_with_and_without_printing() {
        super::set_enabled(false);
        assert_eq!(crate::time!("a", 1 + 2), 3);
        super::set_enabled(true);
        let v = crate::time!("b", {
            let x = vec![1, 2, 3];
            x.len()
        });
        assert_eq!(v, 3);
        super::set_enabled(false);
    }
}
