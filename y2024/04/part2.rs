use aoc::prelude::*;

type Answer = usize;
const EXPECTED: Answer = 9;

fn solve(input: &str) -> Res<Answer> {
    let g = Grid::parse(input);
    Ok(g.points()
        .filter(|&p| g[p] == 'A')
        .filter(|&p| {
            g.corners(p)
                .filter(|&n| g[n] == 'M')
                .filter(|&n| g.get(p + (p - n)) == Some(&'S'))
                .count()
                == 2
        })
        .count())
}

aoc::solution!(EXPECTED, solve);
