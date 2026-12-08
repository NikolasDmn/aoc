use crate::ds::UnionFind;
use crate::{HashMap, HashSet};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};
use std::hash::Hash;

/// Adjacency-list graph over any hashable node type (default `usize`).
///
/// `add_edge` stores both directions, `add_arc` only one. Adding the same
/// connection twice is a no-op (checked in O(degree)).
#[derive(Clone, Debug)]
pub struct Graph<N = usize> {
    adj: HashMap<N, Vec<N>>,
}

impl<N> Default for Graph<N> {
    fn default() -> Self {
        Self {
            adj: HashMap::default(),
        }
    }
}

impl<N: Hash + Eq + Clone> Graph<N> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_edges(edges: impl IntoIterator<Item = (N, N)>) -> Self {
        let mut g = Self::new();
        for (a, b) in edges {
            g.add_edge(a, b);
        }
        g
    }

    pub fn add_node(&mut self, n: N) {
        self.adj.entry(n).or_default();
    }

    /// Directed connection `from -> to`. Both nodes exist afterwards.
    pub fn add_arc(&mut self, from: N, to: N) {
        let list = self.adj.entry(from).or_default();
        if !list.contains(&to) {
            list.push(to.clone());
        }
        self.adj.entry(to).or_default();
    }

    /// Undirected connection: stored in both directions.
    pub fn add_edge(&mut self, a: N, b: N) {
        self.add_arc(a.clone(), b.clone());
        self.add_arc(b, a);
    }

    pub fn contains(&self, n: &N) -> bool {
        self.adj.contains_key(n)
    }

    pub fn len(&self) -> usize {
        self.adj.len()
    }

    pub fn is_empty(&self) -> bool {
        self.adj.is_empty()
    }

    pub fn nodes(&self) -> impl Iterator<Item = &N> {
        self.adj.keys()
    }

    /// Neighbors of `n`. Empty slice if `n` is unknown.
    pub fn neighbors(&self, n: &N) -> &[N] {
        self.adj.get(n).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn degree(&self, n: &N) -> usize {
        self.neighbors(n).len()
    }

    /// Steps from `start` to every reachable node (unweighted).
    pub fn bfs_distances(&self, start: &N) -> HashMap<N, usize> {
        let mut dist = HashMap::default();
        dist.insert(start.clone(), 0);
        let mut queue = VecDeque::from([start.clone()]);
        while let Some(n) = queue.pop_front() {
            let d = dist[&n];
            for m in self.neighbors(&n) {
                if !dist.contains_key(m) {
                    dist.insert(m.clone(), d + 1);
                    queue.push_back(m.clone());
                }
            }
        }
        dist
    }

    /// Fewest-steps path from `start` to `goal`, both included.
    pub fn shortest_path(&self, start: &N, goal: &N) -> Option<Vec<N>> {
        let mut parent: HashMap<N, N> = HashMap::default();
        let mut seen: HashSet<N> = HashSet::default();
        seen.insert(start.clone());
        let mut queue = VecDeque::from([start.clone()]);
        while let Some(n) = queue.pop_front() {
            if &n == goal {
                let mut path = vec![n.clone()];
                let mut cur = n;
                while let Some(p) = parent.get(&cur) {
                    path.push(p.clone());
                    cur = p.clone();
                }
                path.reverse();
                return Some(path);
            }
            for m in self.neighbors(&n) {
                if seen.insert(m.clone()) {
                    parent.insert(m.clone(), n.clone());
                    queue.push_back(m.clone());
                }
            }
        }
        None
    }

    /// Connected components (follows edges in the stored direction).
    /// Order of components and of nodes within them is unspecified.
    pub fn components(&self) -> Vec<Vec<N>> {
        let mut seen: HashSet<N> = HashSet::default();
        let mut out = Vec::new();
        for start in self.nodes() {
            if seen.contains(start) {
                continue;
            }
            let mut comp = Vec::new();
            let mut queue = VecDeque::from([start.clone()]);
            seen.insert(start.clone());
            while let Some(n) = queue.pop_front() {
                for m in self.neighbors(&n) {
                    if seen.insert(m.clone()) {
                        queue.push_back(m.clone());
                    }
                }
                comp.push(n);
            }
            out.push(comp);
        }
        out
    }

    /// Topological order of a directed graph (`add_arc`), or `None` if it has a cycle.
    pub fn toposort(&self) -> Option<Vec<N>> {
        let mut indeg: HashMap<&N, usize> = self.adj.keys().map(|k| (k, 0)).collect();
        for list in self.adj.values() {
            for m in list {
                *indeg.get_mut(m).unwrap() += 1;
            }
        }
        let mut queue: VecDeque<&N> = indeg
            .iter()
            .filter(|&(_, &d)| d == 0)
            .map(|(&k, _)| k)
            .collect();
        let mut order = Vec::with_capacity(self.adj.len());
        while let Some(n) = queue.pop_front() {
            order.push(n.clone());
            for m in &self.adj[n] {
                let d = indeg.get_mut(m).unwrap();
                *d -= 1;
                if *d == 0 {
                    queue.push_back(m);
                }
            }
        }
        (order.len() == self.adj.len()).then_some(order)
    }
}

impl<N: Hash + Eq + Clone + Ord> Graph<N> {
    /// A* with every edge costing 1. `heuristic(n)` must never overestimate
    /// the steps from `n` to `goal`. Returns the path including both ends.
    pub fn astar(&self, start: &N, goal: &N, heuristic: impl FnMut(&N) -> u64) -> Option<Vec<N>> {
        astar(
            start.clone(),
            |n| n == goal,
            |n| {
                self.neighbors(n)
                    .iter()
                    .map(|m| (m.clone(), 1u64))
                    .collect::<Vec<_>>()
            },
            heuristic,
        )
        .map(|(_, path)| path)
    }
}

/// A* over any implicit graph. `neighbors(&state)` yields `(next, edge_cost)`,
/// `heuristic` must not overestimate the remaining cost (use `|_| 0` for
/// Dijkstra). Returns `(total_cost, path)` including the start state.
pub fn astar<N, FN, IN, FH, FG>(
    start: N,
    mut is_goal: FG,
    mut neighbors: FN,
    mut heuristic: FH,
) -> Option<(u64, Vec<N>)>
where
    N: Hash + Eq + Clone + Ord,
    FN: FnMut(&N) -> IN,
    IN: IntoIterator<Item = (N, u64)>,
    FH: FnMut(&N) -> u64,
    FG: FnMut(&N) -> bool,
{
    let mut best: HashMap<N, u64> = HashMap::default();
    let mut parent: HashMap<N, N> = HashMap::default();
    let mut heap = BinaryHeap::new();
    best.insert(start.clone(), 0);
    heap.push(Reverse((heuristic(&start), 0u64, start)));
    while let Some(Reverse((_, cost, node))) = heap.pop() {
        if best.get(&node).is_some_and(|&b| cost > b) {
            continue;
        }
        if is_goal(&node) {
            let mut path = vec![node.clone()];
            let mut cur = node;
            while let Some(p) = parent.get(&cur) {
                path.push(p.clone());
                cur = p.clone();
            }
            path.reverse();
            return Some((cost, path));
        }
        for (next, w) in neighbors(&node) {
            let nc = cost + w;
            if best.get(&next).map_or(true, |&b| nc < b) {
                best.insert(next.clone(), nc);
                parent.insert(next.clone(), node.clone());
                let f = nc + heuristic(&next);
                heap.push(Reverse((f, nc, next)));
            }
        }
    }
    None
}

/// Weighted adjacency-list graph (`u64` edge weights).
#[derive(Clone, Debug)]
pub struct WeightedGraph<N = usize> {
    adj: HashMap<N, Vec<(N, u64)>>,
}

impl<N> Default for WeightedGraph<N> {
    fn default() -> Self {
        Self {
            adj: HashMap::default(),
        }
    }
}

impl<N: Hash + Eq + Clone> WeightedGraph<N> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_edges(edges: impl IntoIterator<Item = (N, N, u64)>) -> Self {
        let mut g = Self::new();
        for (a, b, w) in edges {
            g.add_edge(a, b, w);
        }
        g
    }

    /// Directed edge `from -> to` with weight `w`.
    pub fn add_arc(&mut self, from: N, to: N, w: u64) {
        self.adj.entry(from).or_default().push((to.clone(), w));
        self.adj.entry(to).or_default();
    }

    /// Undirected edge: stored in both directions.
    pub fn add_edge(&mut self, a: N, b: N, w: u64) {
        self.add_arc(a.clone(), b.clone(), w);
        self.add_arc(b, a, w);
    }

    pub fn len(&self) -> usize {
        self.adj.len()
    }

    pub fn is_empty(&self) -> bool {
        self.adj.is_empty()
    }

    pub fn nodes(&self) -> impl Iterator<Item = &N> {
        self.adj.keys()
    }

    pub fn neighbors(&self, n: &N) -> &[(N, u64)] {
        self.adj.get(n).map(Vec::as_slice).unwrap_or(&[])
    }

    /// Minimum spanning tree (Kruskal) of an undirected graph built with
    /// `add_edge`. Returns `(total_weight, edges)`, or `None` if the graph is
    /// not connected (use [`mst_forest`](Self::mst_forest) for that case).
    pub fn mst(&self) -> Option<(u64, Vec<(N, N, u64)>)> {
        let (total, edges) = self.mst_forest();
        (edges.len() + 1 >= self.adj.len()).then_some((total, edges))
    }

    /// Minimum spanning forest: one tree per connected component.
    pub fn mst_forest(&self) -> (u64, Vec<(N, N, u64)>) {
        let nodes: Vec<&N> = self.adj.keys().collect();
        let index: HashMap<&N, usize> = nodes.iter().enumerate().map(|(i, &n)| (n, i)).collect();
        let mut edges: Vec<(u64, usize, usize)> = Vec::new();
        for (a, list) in &self.adj {
            for (b, w) in list {
                edges.push((*w, index[a], index[b]));
            }
        }
        edges.sort();
        let mut uf = UnionFind::new(nodes.len());
        let (mut total, mut chosen) = (0, Vec::new());
        for (w, a, b) in edges {
            if uf.union(a, b) {
                total += w;
                chosen.push((nodes[a].clone(), nodes[b].clone(), w));
            }
        }
        (total, chosen)
    }
}

impl<N: Hash + Eq + Clone + Ord> WeightedGraph<N> {
    /// Cheapest cost from `start` to every reachable node.
    pub fn dijkstra(&self, start: &N) -> HashMap<N, u64> {
        dijkstra(start.clone(), |n| self.neighbors(n).to_vec())
    }

    /// A* from `start` to `goal`: `(cost, path)`.
    pub fn astar(
        &self,
        start: &N,
        goal: &N,
        heuristic: impl FnMut(&N) -> u64,
    ) -> Option<(u64, Vec<N>)> {
        astar(
            start.clone(),
            |n| n == goal,
            |n| self.neighbors(n).to_vec(),
            heuristic,
        )
    }
}

/// Dijkstra over any implicit graph. `neighbors(&state)` yields
/// `(next_state, edge_cost)`. Returns the cheapest cost to every reachable state.
pub fn dijkstra<N, F, I>(start: N, mut neighbors: F) -> HashMap<N, u64>
where
    N: Hash + Eq + Clone + Ord,
    F: FnMut(&N) -> I,
    I: IntoIterator<Item = (N, u64)>,
{
    let mut best: HashMap<N, u64> = HashMap::default();
    let mut heap = BinaryHeap::new();
    best.insert(start.clone(), 0);
    heap.push(Reverse((0u64, start)));
    while let Some(Reverse((cost, node))) = heap.pop() {
        if best.get(&node).is_some_and(|&b| cost > b) {
            continue;
        }
        for (next, w) in neighbors(&node) {
            let nc = cost + w;
            if best.get(&next).map_or(true, |&b| nc < b) {
                best.insert(next.clone(), nc);
                heap.push(Reverse((nc, next)));
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 4--9--2
    /// |  |  |
    /// 1--6--5     (AoC 2026 day 6 example, edges listed once)
    /// |  |  |
    /// 3--8--7
    fn example() -> Graph {
        let mut g = Graph::new();
        for (a, bs) in [
            (7, vec![8]),
            (6, vec![9, 8]),
            (1, vec![4, 6]),
            (5, vec![7, 6, 2]),
            (9, vec![2, 4]),
            (3, vec![1]),
            (8, vec![3]),
        ] {
            for b in bs {
                g.add_edge(a, b);
            }
        }
        g
    }

    #[test]
    fn symmetric_and_deduped() {
        let g = example();
        assert_eq!(g.len(), 9);
        assert_eq!(g.degree(&6), 4);
        assert_eq!(g.degree(&2), 2); // 2 never starts a line
        let mut g2 = g.clone();
        g2.add_edge(6, 9);
        assert_eq!(g2.degree(&6), 4);
    }

    #[test]
    fn directed_arc() {
        let mut g: Graph = Graph::new();
        g.add_arc(1, 2);
        assert_eq!(g.neighbors(&1), &[2]);
        assert_eq!(g.neighbors(&2), &[] as &[usize]);
        assert!(g.contains(&2));
    }

    #[test]
    fn bfs_from_corner() {
        let d = example().bfs_distances(&4);
        assert_eq!(d[&4], 0);
        assert_eq!(d[&6], 2);
        assert_eq!(d[&7], 4);
        assert_eq!(d.len(), 9);
    }

    #[test]
    fn center_by_corner_distances() {
        let g = example();
        let dists: Vec<_> = g
            .nodes()
            .filter(|n| g.degree(n) == 2)
            .map(|c| g.bfs_distances(c))
            .collect();
        assert_eq!(dists.len(), 4);
        let center = g
            .nodes()
            .min_by_key(|n| dists.iter().map(|d| d[n]).max().unwrap())
            .unwrap();
        assert_eq!(*center, 6);
    }

    #[test]
    fn path_and_none() {
        let mut g = example();
        let p = g.shortest_path(&4, &7).unwrap();
        assert_eq!(p.len(), 5);
        assert_eq!((p[0], p[4]), (4, 7));
        g.add_node(100);
        assert_eq!(g.shortest_path(&4, &100), None);
    }

    #[test]
    fn components() {
        let mut g = example();
        g.add_edge(100, 101);
        let mut sizes: Vec<_> = g.components().iter().map(Vec::len).collect();
        sizes.sort();
        assert_eq!(sizes, vec![2, 9]);
    }

    #[test]
    fn dijkstra_weighted() {
        // a -1-> b -1-> c, and a -5-> c
        let edges: HashMap<&str, Vec<(&str, u64)>> = [
            ("a", vec![("b", 1), ("c", 5)]),
            ("b", vec![("c", 1)]),
            ("c", vec![]),
        ]
        .into_iter()
        .collect();
        let d = dijkstra("a", |n| edges[n].clone());
        assert_eq!(d["c"], 2);
        assert_eq!(d.len(), 3);
    }

    #[test]
    fn toposort_dag_and_cycle() {
        let mut g: Graph = Graph::new();
        for (a, b) in [(1, 2), (1, 3), (2, 4), (3, 4), (4, 5)] {
            g.add_arc(a, b);
        }
        let order = g.toposort().unwrap();
        let pos = |n: usize| order.iter().position(|&x| x == n).unwrap();
        assert!(
            pos(1) < pos(2)
                && pos(1) < pos(3)
                && pos(2) < pos(4)
                && pos(3) < pos(4)
                && pos(4) < pos(5)
        );
        g.add_arc(5, 1);
        assert_eq!(g.toposort(), None);
    }

    #[test]
    fn astar_graph_and_implicit() {
        let g = example();
        let path = g.astar(&4, &7, |_| 0).unwrap();
        assert_eq!(path.len(), 5);

        // 5x5 open grid, walls in column x=2 except y=4; Manhattan heuristic.
        let wall = |x: i32, y: i32| x == 2 && y != 4;
        let goal = (4, 0);
        let (cost, path) = astar(
            (0, 0),
            |&n| n == goal,
            |&(x, y): &(i32, i32)| {
                let mut v = Vec::new();
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, ny) = (x + dx, y + dy);
                    if (0..5).contains(&nx) && (0..5).contains(&ny) && !wall(nx, ny) {
                        v.push(((nx, ny), 1u64));
                    }
                }
                v
            },
            |&(x, y)| ((goal.0 - x).abs() + (goal.1 - y).abs()) as u64,
        )
        .unwrap();
        assert_eq!(cost, 12); // down 4, across 4, up 4
        assert_eq!(path.len(), 13);
        assert_eq!(path[0], (0, 0));
        assert_eq!(*path.last().unwrap(), goal);
    }

    #[test]
    fn weighted_dijkstra_astar_mst() {
        //   a -1- b -4- d
        //   |     |     |
        //   3     2     1
        //   |     |     |
        //   c --5-+     e -2- d
        let g = WeightedGraph::from_edges([
            ("a", "b", 1),
            ("a", "c", 3),
            ("b", "c", 2),
            ("b", "d", 4),
            ("d", "e", 1),
            ("c", "d", 5),
        ]);
        let d = g.dijkstra(&"a");
        assert_eq!(d["c"], 3);
        assert_eq!(d["d"], 5);
        assert_eq!(d["e"], 6);
        let (cost, path) = g.astar(&"a", &"e", |_| 0).unwrap();
        assert_eq!(cost, 6);
        assert_eq!(path, vec!["a", "b", "d", "e"]);
        let (total, edges) = g.mst().unwrap();
        assert_eq!(total, 1 + 2 + 4 + 1);
        assert_eq!(edges.len(), 4);
    }

    #[test]
    fn mst_disconnected() {
        let g = WeightedGraph::from_edges([(1, 2, 5), (3, 4, 7)]);
        assert!(g.mst().is_none());
        let (total, edges) = g.mst_forest();
        assert_eq!(total, 12);
        assert_eq!(edges.len(), 2);
    }
}
