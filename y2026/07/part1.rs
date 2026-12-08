use aoc::prelude::*;

type Answer = Point<isize>;
const EXPECTED: Answer = Point::new(10185, 13797);

enum Location {
    STATIC(Point<isize>),
    RELATIVE((String, Point<isize>)),
    BETWEEN((String, String)),
}

fn resolve(
    name: &str,
    locs: &HashMap<String, Location>,
    memo: &mut HashMap<String, Point<isize>>,
) -> Point<isize> {
    if let Some(&p) = memo.get(name) {
        return p;
    }
    let p = match &locs[name] {
        Location::STATIC(p) => *p,
        Location::RELATIVE((a, off)) => resolve(a, locs, memo) + *off,
        Location::BETWEEN((a, b)) => {
            let (pa, pb) = (resolve(a, locs, memo), resolve(b, locs, memo));
            Point::new((pa.x + pb.x) / 2, (pa.y + pb.y) / 2)
        }
    };
    memo.insert(name.to_string(), p);
    p
}

fn solve(input: &str) -> Res<Answer> {
    let locations = input.lines().fold(
        HashMap::default(),
        |mut acc: HashMap<String, Location>, l| {
            if l.contains("between") {
                let (p, a, b): (String, String, String) =
                    scan!(l, "{} is between {} and {}").unwrap();
                acc.insert(p, Location::BETWEEN((a, b)));
            } else if l.contains("from") {
                let (p, x, y, a): (String, isize, isize, String) =
                    scan!(l, "{} is {},{} from {}").unwrap();
                acc.insert(p, Location::RELATIVE((a, Point::new(x, y))));
            } else {
                let (p, x, y): (String, isize, isize) = scan!(l, "{} is at {},{}").unwrap();
                acc.insert(p, Location::STATIC(Point::new(x, y)));
            }
            return acc;
        },
    );
    let mut memo = HashMap::default();
    Ok(resolve("SHOVEL", &locations, &mut memo))
}

aoc::solution!(EXPECTED, solve);
