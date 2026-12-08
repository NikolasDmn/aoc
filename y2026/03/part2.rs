use aoc::prelude::*;

const EXPECTED: usize = 6;

aoc::solution!(EXPECTED, solve);

fn solve(input: &str) -> usize {
    let g = Grid::parse_bytes(input);
    let has = |p: Point| g.get(p) == Some(&b'#');
    let points: Vec<Point> = g.points().filter(|&p| has(p)).collect();

    let counts: usize = points
        .par_iter()
        .enumerate()
        .map(|(i, &a)| {
            let mut local = 0;
            for &b in &points[i + 1..] {
                let s = a + b;
                let d = b - a;
                if ((s.x - d.y) & 1) != 0 || ((s.y + d.x) & 1) != 0 {
                    continue;
                }
                let c = Point::new((s.x - d.y) / 2, (s.y + d.x) / 2);
                let e = Point::new((s.x + d.y) / 2, (s.y - d.x) / 2);
                if has(c) && has(e) {
                    local += 1;
                }
            }
            local
        })
        .sum();
    counts / 2
}
