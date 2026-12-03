use aoc;
use itertools::Itertools;

const EXPECTED: usize = 5;

aoc::solution!(EXPECTED, solve);

fn solve(input: &str) -> usize {
    let grid: Vec<Vec<bool>> = input
        .lines()
        .map(|l| l.chars().map(|c| c == '#').collect::<Vec<bool>>())
        .collect();

    let mut count = 0;

    for length in 1..grid.len() {
        for x in 0..(grid.len() - length) {
            for y in 0..(grid[0].len() - length) {
                if grid[x][y]
                    && grid[x + length][y]
                    && grid[x][y + length]
                    && grid[x + length][y + length]
                {
                    println!("x: {}, y: {}, l: {}", x, y, length);
                    count += 1
                }
            }
        }
    }
    count
}
