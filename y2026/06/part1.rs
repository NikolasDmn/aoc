use aoc::graph::Graph;
use aoc::parse::ints;
use itertools::Itertools;
use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;

const EXPECTED: usize = 6;

aoc::solution!(EXPECTED, solve);

fn solve(input: &str) -> usize {
    let graph = Graph::from_edges(input.lines().flat_map(|l| {
        let n = ints::<usize>(l);
        let id = n[0];
        n.into_iter().skip(1).map(move |c| (id, c))
    }));
    let dists: Vec<_> = graph
        .nodes()
        .filter(|n| graph.degree(n) == 2)
        .map(|c| graph.bfs_distances(c))
        .collect();
    *graph
        .nodes()
        .max_by_key(|n| dists.iter().map(|d| d[n]).min().unwrap())
        .unwrap()
}
