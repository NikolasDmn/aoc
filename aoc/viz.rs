//! Terminal visualization. Everything is a no-op unless `--viz` was passed,
//! so `aoc::viz::show(&grid)` can stay in your solver.
use crate::geom::Point;
use crate::grid::Grid;
use std::fmt::{Display, Write as _};
use std::io::Write as _;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::Duration;

pub const RED: &str = "\x1b[31m";
pub const GREEN: &str = "\x1b[32m";
pub const YELLOW: &str = "\x1b[33m";
pub const BLUE: &str = "\x1b[34m";
pub const MAGENTA: &str = "\x1b[35m";
pub const CYAN: &str = "\x1b[36m";
const RESET: &str = "\x1b[0m";

static ENABLED: AtomicBool = AtomicBool::new(false);
static DELAY_MS: AtomicU64 = AtomicU64::new(60);

pub fn set_enabled(on: bool) {
    ENABLED.store(on, Relaxed);
}

pub fn enabled() -> bool {
    ENABLED.load(Relaxed)
}

pub fn set_delay_ms(ms: u64) {
    DELAY_MS.store(ms, Relaxed);
}

/// Clear the terminal, print `text`, wait one frame. No-op unless `--viz`.
pub fn frame(text: &str) {
    if !enabled() {
        return;
    }
    print!("\x1b[2J\x1b[H{text}\n");
    let _ = std::io::stdout().flush();
    std::thread::sleep(Duration::from_millis(DELAY_MS.load(Relaxed)));
}

/// Grid as text, one row per line.
pub fn render<T: Display>(g: &Grid<T>) -> String {
    render_with(g, |_, _| None)
}

/// Like `render`, but `style(point, cell)` may return an ANSI color for a cell.
pub fn render_with<T: Display>(
    g: &Grid<T>,
    mut style: impl FnMut(Point, &T) -> Option<&'static str>,
) -> String {
    let mut out = String::with_capacity(g.w * g.h * 2);
    for y in 0..g.h {
        for x in 0..g.w {
            let p = Point::new(x as i64, y as i64);
            let cell = &g[p];
            match style(p, cell) {
                Some(color) => write!(out, "{color}{cell}{RESET}").unwrap(),
                None => write!(out, "{cell}").unwrap(),
            }
        }
        out.push('\n');
    }
    out
}

/// Show a grid as one frame (only if `--viz`).
pub fn show<T: Display>(g: &Grid<T>) {
    if enabled() {
        frame(&render(g));
    }
}

/// Draw a point set inside its bounding box: `on` for members, `off` elsewhere.
/// Handy for puzzles whose answer is letters drawn by points.
pub fn points(pts: impl IntoIterator<Item = Point>, on: char, off: char) -> String {
    let pts: Vec<Point> = pts.into_iter().collect();
    if pts.is_empty() {
        return String::new();
    }
    let (min_x, max_x) = (
        pts.iter().map(|p| p.x).min().unwrap(),
        pts.iter().map(|p| p.x).max().unwrap(),
    );
    let (min_y, max_y) = (
        pts.iter().map(|p| p.y).min().unwrap(),
        pts.iter().map(|p| p.y).max().unwrap(),
    );
    let set: std::collections::HashSet<Point> = pts.into_iter().collect();
    let mut out = String::new();
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            out.push(if set.contains(&Point::new(x, y)) {
                on
            } else {
                off
            });
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_grid() {
        let g = Grid::parse("ab\ncd");
        assert_eq!(render(&g), "ab\ncd\n");
    }

    #[test]
    fn render_with_color() {
        let g = Grid::parse("ab");
        let s = render_with(&g, |p, _| (p.x == 1).then_some(RED));
        assert_eq!(s, format!("a{RED}b{RESET}\n"));
    }

    #[test]
    fn point_picture() {
        let pts = [Point::new(5, 2), Point::new(7, 2), Point::new(6, 3)];
        assert_eq!(points(pts, '#', '.'), "#.#\n.#.\n");
    }

    #[test]
    fn frame_is_noop_when_disabled() {
        set_enabled(false);
        frame("should not print or sleep");
    }
}
