use aoc;
use itertools::Itertools;
use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;

const EXPECTED: usize = 6;

aoc::solution!(EXPECTED, solve);

fn solve(input: &str) -> usize {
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
                        distances.entry(neighbor).or_default()[i] = distance + 1;
                        queue.push_back(neighbor);
                    }
                }
            }
        }
    }
    distances
        .into_iter()
        .max_by_key(|(_, dist)| *dist.iter().min().unwrap())
        .unwrap()
        .0
}
