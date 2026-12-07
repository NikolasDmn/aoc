use aoc::prelude::*;

const EXPECTED: usize = 5;

aoc::solution!(EXPECTED, solve);

fn solve(input: &str) -> Res<usize> {
    let g = Grid::parse_bytes(input);
    let has = |p: Point| g.get(p) == Some(&b'#');

    let points: Vec<Point> = g.points().filter(|&p| has(p)).collect();

    Ok(points
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            points[i + 1..]
                .iter()
                .take_while(|q| q.y == p.y)
                .filter(|&&q| {
                    let down = Point::new(0, q.x - p.x);
                    has(p + down) && has(q + down)
                })
                .count()
        })
        .sum())
}
