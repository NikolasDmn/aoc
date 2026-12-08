use std::collections::BinaryHeap;

use aoc::prelude::*;

type Answer = isize;
const EXPECTED: Answer = 11;

fn solve(input: &str) -> Res<Answer> {
    let (mut left, mut right) = input.lines().fold(
        (BinaryHeap::new(), BinaryHeap::new()),
        |(mut left, mut right), l| {
            let nums = ints::<isize>(l);
            left.push(nums[0]);
            right.push(nums[1]);
            (left, right)
        },
    );
    let mut count = 0;
    while let Some(l) = left.pop()
        && let Some(r) = right.pop()
    {
        count += (l - r).abs();
    }
    Ok(count)
}

aoc::solution!(EXPECTED, solve);
