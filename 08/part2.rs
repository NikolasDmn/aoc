use aoc::prelude::*;

type Answer = String;

fn solve(input: &str) -> Res<Answer> {
    let (seed_str, mut start, length): (String, usize, usize) =
        scan!(input, "Seed: {}\nPassword start: {}\nPassword length: {}")
            .ok_or_else(|| "couldnt parse")?;
    let seed: Vec<char> = seed_str.chars().collect();
    let s = seed.len();
    start += 100000000000000;
    Ok((start..start + length)
        .map(|mut p| {
            while p > s {
                let n = (1 + isqrt(8 * (p - s) - 7)) / 2;
                let k = p - (s + (n - 1) * n / 2);
                p = 2 * n - k;
            }
            seed[p - 1]
        })
        .collect::<String>())
}

aoc::solution!("edebcaac".to_string(), solve);

