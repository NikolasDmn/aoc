use aoc;
use aoc::Kind;
use itertools::Itertools;
use std::collections::{HashMap, HashSet, VecDeque};

const EXPECTED: (i64, i64) = (12, 22);

aoc::solution!(EXPECTED, solve);

fn solve(input: &str, kind: Kind) -> (i64, i64) {
    let looking_for = match kind {
        Kind::Sample => 7,
        Kind::Real => 2026,
    };
    let t1 = match kind {
        Kind::Sample => (11, 20),
        Kind::Real => (47, 30),
    };
    let t2 = match kind {
        Kind::Sample => (10, 22),
        Kind::Real => (29, 59),
    };
    let t3 = match kind {
        Kind::Sample => (12, 20),
        Kind::Real => (56, 35),
    };

    let graph = input
        .lines()
        .map(|l| {
            let mut split = l.split('-');
            let id = split.next().unwrap().parse::<usize>().unwrap();
            let connected = split
                .next()
                .unwrap()
                .split(',')
                .map(|c| c.parse::<usize>().unwrap())
                .collect::<Vec<usize>>();
            (id, connected)
        })
        .fold(
            HashMap::new(),
            |mut acc: HashMap<usize, Vec<usize>>, (id, connected)| {
                for id2 in &connected {
                    acc.entry(*id2).or_default().push(id);
                }
                acc.entry(id).or_default().extend(connected);
                acc
            },
        );
    let corners: Vec<usize> = graph
        .iter()
        .filter(|(node, n)| n.len() == 2)
        .map(|(&n, _)| n)
        .collect();
    let mut distances: HashMap<usize, [usize; 4]> = HashMap::new();
    for (i, &corner) in corners.iter().enumerate() {
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        distances.entry(corner).or_default()[i] = 0;
        queue.push_back(corner);
        while let Some(node) = queue.pop_front() {
            if visited.insert(node) {
                if let Some(neighbors) = graph.get(&node) {
                    let distance = distances.get(&node).unwrap()[i];
                    for &neighbor in neighbors {
                        if !visited.contains(&neighbor) {
                            distances.entry(neighbor).or_default()[i] = distance + 1;
                            queue.push_back(neighbor);
                        }
                    }
                }
            }
        }
    }
    let ia = 0;
    let a = corners[ia];
    let b = *corners[1..]
        .iter()
        .min_by_key(|&x| distances[x][ia])
        .unwrap();
    let ib = corners.iter().position(|&c| c == b).unwrap();
    let side_dist = distances[&b][ia] as i64;
    let coord = |n: usize| -> (i64, i64) {
        let da = distances[&n][ia] as i64;
        let db = distances[&n][ib] as i64;
        let y = (da + db - side_dist) / 2;
        (da - y, y)
    };
    let sub_two_points = |p: (i64, i64), q: (i64, i64)| (p.0 - q.0, p.1 - q.1);
    let p1 = coord(1);
    let v2 = sub_two_points(coord(2), p1);
    let v3 = sub_two_points(coord(3), p1);
    let v2026 = sub_two_points(coord(looking_for), p1);
    let w2 = sub_two_points(t2, t1);
    let w3 = sub_two_points(t3, t1);
    let mut candidates: Vec<[[i64; 2]; 2]> = vec![];
    for sx in [-1, 1] {
        for sy in [-1, 1] {
            candidates.push([[sx, 0], [0, sy]]);
            candidates.push([[0, sx], [sy, 0]]);
        }
    }

    let apply = |m: [[i64; 2]; 2], v: (i64, i64)| {
        (m[0][0] * v.0 + m[0][1] * v.1, m[1][0] * v.0 + m[1][1] * v.1)
    };
    let m = candidates
        .into_iter()
        .filter(|&m| apply(m, v2) == w2 && apply(m, v3) == w3)
        .next()
        .unwrap();
    (t1.0 + apply(m, v2026).0, t1.1 + apply(m, v2026).1)
}
