use aoc;
use itertools::Itertools;

const EXPECTED: usize = 193050;

aoc::solution!(EXPECTED, solve);
fn solve(input: &str) -> usize {
    input
        .lines()
        .map(|f| f.parse::<usize>().unwrap())
        .counts()
        .into_iter()
        .k_smallest_by_key(3, |(_, x)| *x)
        .map(|(x, _)| x)
        .product()
}
