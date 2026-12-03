use aoc;
use itertools::Itertools;
use std::collections::HashMap;
use std::collections::HashSet;

const EXPECTED: usize = 0;

aoc::solution!(EXPECTED, solve);

fn solve(input: &str) -> usize {
    let points: Vec<(f32, f32)> = input
        .lines()
        .map(|l| {
            l.chars()
                .enumerate()
                .filter(|(_, c)| c == &'#')
                .map(|(i, _)| i)
        })
        .enumerate()
        .map(|(x, ys)| {
            ys.map(|y| (x as f32, y as f32))
                .collect::<Vec<(f32, f32)>>()
        })
        .flatten()
        .collect();
    let mut distances = vec![];
    for point in &points {
        distances.push(vec![]);
        let len = distances.len() - 1;
        for point2 in &points {
            distances[len].push(
                (((point.0 * point.0 + point2.0 * point2.0)
                    + (point.1 * point.1 + point2.1 * point2.1))
                    .sqrt()
                    * 1000.0) as usize,
            );
        }
    }
    let mut counter = 0;
    let mut seen: HashSet<Vec<usize>> = HashSet::new();
    for p in 0..points.len() {
        let mut groups: HashMap<usize, Vec<usize>> = HashMap::new();
        for p2 in 0..points.len() {
            groups.entry(distances[p][p2]).or_default().push(p2);
        }
        for l in groups.keys() {
            if groups[l].len() < 2 {
                continue;
            }
            for perm in groups[l].iter().permutations(2).unique() {
                let &[p2, p3] = perm.as_slice() else {
                    unreachable!()
                };
                for p4 in 0..points.len() {
                    if distances[*p2][p4] == *l && distances[*p3][p4] == *l {
                        if HashSet::from_list(vec![p, *p2, *p3, p4]).len() != 4 {
                            continue;
                        }
                        seen.insert(vec![p, *p2, *p3, p4].into_iter().sorted().collect());
                    }
                }
            }
        }
    }
    println!("{seen:?}");
    seen.len()
}
