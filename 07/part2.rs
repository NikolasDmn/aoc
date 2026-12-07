use aoc::prelude::*;
use num_rational::Ratio;

type R = Ratio<i64>;
type Answer = (i64, i64);

enum Line {
    At(String, i64, i64),
    From(String, i64, i64, String),
    Between(String, String, String),
}

fn solve(input: &str) -> Res<Answer> {
    let mut lines = Vec::new();
    for l in input.lines().filter(|l| !l.trim().is_empty()) {
        let bad = || format!("bad line: {l:?}");
        let line = if l.contains("between") {
            let (p, a, b): (String, String, String) =
                scan!(l, "{} is between {} and {}").ok_or_else(bad)?;
            Line::Between(p, a, b)
        } else if l.contains("from") {
            let (p, x, y, a): (String, i64, i64, String) =
                scan!(l, "{} is {},{} from {}").ok_or_else(bad)?;
            Line::From(p, x, y, a)
        } else {
            let (p, x, y): (String, i64, i64) = scan!(l, "{} is at {},{}").ok_or_else(bad)?;
            Line::At(p, x, y)
        };
        lines.push(line);
    }

    let mut ids: HashMap<String, usize> = HashMap::default();
    for line in &lines {
        let names = match line {
            Line::At(p, ..) => vec![p],
            Line::From(p, .., a) => vec![p, a],
            Line::Between(p, a, b) => vec![p, a, b],
        };
        for n in names {
            let next = ids.len();
            ids.entry(n.clone()).or_insert(next);
        }
    }
    let mut uf = UnionFind::new(ids.len());
    for line in &lines {
        match line {
            Line::At(..) => {}
            Line::From(p, _, _, a) => {
                uf.union(ids[p], ids[a]);
            }
            Line::Between(p, a, b) => {
                uf.union(ids[p], ids[a]);
                uf.union(ids[p], ids[b]);
            }
        }
    }
    let x = ids["X"];
    let r = |n: i64| R::from_integer(n);
    let mut sys = LinearSystem::<R>::new(ids.len(), 2);
    for line in &lines {
        let anchor = match line {
            Line::At(p, ..) | Line::From(p, ..) | Line::Between(p, ..) => ids[p],
        };
        if !uf.connected(anchor, x) {
            continue;
        }
        match line {
            Line::At(p, x, y) => sys.add(&[(ids[p], r(1))], &[r(*x), r(*y)]),
            Line::From(p, x, y, a) => sys.add(&[(ids[p], r(1)), (ids[a], r(-1))], &[r(*x), r(*y)]),
            Line::Between(p, a, b) => sys.add(
                &[(ids[p], r(2)), (ids[a], r(-1)), (ids[b], r(-1))],
                &[r(0), r(0)],
            ),
        }
    }

    let sol = sys.solve();
    if !sol.consistent {
        return Err("lines contradict each other".into());
    }

    let coord = |k: usize| -> Res<i64> {
        let v = sol.value(x, k).ok_or("X is not determined")?;
        if !v.is_integer() {
            return Err(format!("X is not a whole number: {v}").into());
        }
        Ok(v.to_integer())
    };
    Ok((coord(0)?, coord(1)?))
}

aoc::solution!((8, 2), solve);
