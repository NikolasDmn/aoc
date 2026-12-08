use aoc::prelude::*;

type Answer = usize;
const EXPECTED: Answer = 18;

fn solve(input: &str) -> Res<Answer> {
    let g = Grid::parse(input);
    Ok(g.points()
        .filter(|&p| g[p] == 'X')
        .map(|p| {
            g.neighbors8(p)
                .filter(|&n| g[n] == 'M')
                .filter(|&n| {
                    let d = n - p;
                    g.get(p + d * 2) == Some(&'A') && g.get(p + d * 3) == Some(&'S')
                })
                .count()
        })
        .sum())
}

aoc::solution!(EXPECTED, solve);
