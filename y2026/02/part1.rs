use aoc;
use itertools::Itertools;

const EXPECTED: usize = 16;

aoc::solution!(EXPECTED, solve);

fn solve(input: &str) -> usize {
    input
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
        .fold((0_usize, 0_usize), |(acc, last), curr: usize| {
            let steps = (curr + 6 - last - 1) % 6 + 1;
            (acc + steps, curr)
        })
        .0
}
