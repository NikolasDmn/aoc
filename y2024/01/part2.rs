use aoc::prelude::*;
use std::collections::BinaryHeap;

type Answer = usize;
const EXPECTED: Answer = 31;

fn solve(input: &str) -> Res<Answer> {
    let (mut left, mut right) = input.lines().fold(
        (BinaryHeap::new(), BinaryHeap::new()),
        |(mut left, mut right), l| {
            let nums = ints::<usize>(l);
            left.push(nums[0]);
            right.push(nums[1]);
            (left, right)
        },
    );
    let right_propabilities = right.into_iter().counts();
    Ok(left
        .into_iter()
        .map(|i| i * right_propabilities.get(&i).copied().unwrap_or(0))
        .sum())
}

aoc::solution!(EXPECTED, solve);
