use aoc;
use itertools::Itertools;
use rayon::prelude::*;
use std::collections::HashMap;
use std::collections::HashSet;

const EXPECTED: usize = 6;

aoc::solution!(EXPECTED, solve);

fn solve(input: &str) -> usize {
    let grid: Vec<&[u8]> = input.lines().map(|l| l.as_bytes()).collect();
    let h = grid.len() as i64;
    let w = grid.iter().map(|r| r.len()).max().unwrap_or(0) as i64;
    let has = |x: i64, y: i64| {
        x >= 0 && y >= 0 && x < h && y < w && grid[x as usize].get(y as usize) == Some(&b'#')
    };

    let points: Vec<(i64, i64)> = (0..h)
        .flat_map(|x| (0..w).map(move |y| (x, y)))
        .filter(|&(x, y)| has(x, y))
        .collect();

    let counts: usize = points
        .par_iter()
        .enumerate()
        .map(|(i, &a)| {
            let mut local = 0;
            for &b in &points[i + 1..] {
                let (sx, sy) = (a.0 + b.0, a.1 + b.1);
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                if ((sx - dy) & 1) != 0 || ((sy + dx) & 1) != 0 {
                    continue;
                }
                if has((sx - dy) / 2, (sy + dx) / 2) && has((sx + dy) / 2, (sy - dx) / 2) {
                    local += 1;
                }
            }
            local
        })
        .sum();
    counts / 2
}
