use aoc;
use itertools::Itertools;

const EXPECTED: usize = 16;

aoc::solution!(EXPECTED, solve, "sample2.txt");

fn solve(input: &str) -> usize {
    let c: Vec<char> = input.chars().filter(|ch| !ch.is_whitespace()).collect();
    (1..=c.len())
        .filter(|&k| {
            let mut unit: Vec<Option<char>> = vec![None; k];
            for (pos, &ch) in c.iter().enumerate() {
                if ch == '?' {
                    continue;
                }
                match unit[pos % k] {
                    None => unit[pos % k] = Some(ch),
                    Some(u) if u == ch => {}
                    Some(_) => return false,
                }
            }
            true
        })
        .next()
        .unwrap()
}
