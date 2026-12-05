use aoc;
use itertools::Itertools;

const EXPECTED: usize = 32;

aoc::solution!(EXPECTED, solve, "sample2.txt");

fn solve(input: &str) -> usize {
    let mut instructions = input
        .trim()
        .chars()
        .map(|c| match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            x => panic!("Got character: {}", x),
        } as usize)
        .fold([0usize; 6], |mut acc, next| {
            acc[next] += 1;
            acc
        });
    let mut curr = 0;
    let mut total_steps = 0;
    for k in 0..6 {
        let c = (6 - k) % 6;
        let n = instructions[c];
        if n == 0 {
            continue;
        }
        total_steps += (c + 6 - curr - 1) % 6 + 1 + (n - 1) * 6;
        curr = c;
    }
    total_steps
}
