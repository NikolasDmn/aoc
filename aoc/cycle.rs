//! Cycle detection for "run this a billion times" puzzles.
//!
//! A state machine `x, step(x), step(step(x)), ...` with finitely many states
//! must eventually repeat. [`find_cycle`] finds where the loop starts and how
//! long it is (Brent's algorithm: only `PartialEq` on the state, no hashing,
//! O(1) extra memory). [`nth_iter`] uses that to jump straight to the n-th
//! state.
//!
//! Both diverge if the sequence never repeats.

/// `(cycle_start, cycle_len)` of the sequence `start, step(start), ...`:
/// state number `cycle_start` is the first one that comes back, and it comes
/// back every `cycle_len` steps. So the state at index `i >= cycle_start`
/// equals the one at `cycle_start + (i - cycle_start) % cycle_len`.
///
/// `step` is called about `2 * (cycle_start + cycle_len)` times.
pub fn find_cycle<S: Clone + PartialEq>(
    start: S,
    mut step: impl FnMut(&S) -> S,
) -> (usize, usize) {
    // Phase 1: find the cycle length. The tortoise teleports to the hare at
    // every power of two; the hare meets it once the window covers a cycle.
    let mut power = 1;
    let mut len = 1;
    let mut tortoise = start.clone();
    let mut hare = step(&start);
    while tortoise != hare {
        if power == len {
            tortoise = hare.clone();
            power *= 2;
            len = 0;
        }
        hare = step(&hare);
        len += 1;
    }

    // Phase 2: with the hare `len` steps ahead, walk both until they meet;
    // they meet exactly at the start of the cycle.
    let mut tortoise = start.clone();
    let mut hare = start;
    for _ in 0..len {
        hare = step(&hare);
    }
    let mut mu = 0;
    while tortoise != hare {
        tortoise = step(&tortoise);
        hare = step(&hare);
        mu += 1;
    }
    (mu, len)
}

/// The state after `n` steps from `start` (`n = 0` gives `start`), found by
/// detecting the cycle with [`find_cycle`] instead of stepping `n` times, so
/// `n = 1_000_000_000_000` is fine.
pub fn nth_iter<S: Clone + PartialEq>(start: S, mut step: impl FnMut(&S) -> S, n: usize) -> S {
    let (mu, len) = find_cycle(start.clone(), &mut step);
    let k = if n < mu { n } else { mu + (n - mu) % len };
    let mut s = start;
    for _ in 0..k {
        s = step(&s);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    // 0 1 2 3 4 5 6 3 4 5 6 ...: the loop starts at index 3 and has length 4.
    fn rho(x: &u32) -> u32 {
        if *x == 6 { 3 } else { x + 1 }
    }

    #[test]
    fn finds_tail_and_loop() {
        assert_eq!(find_cycle(0, rho), (3, 4));
        assert_eq!(find_cycle(5, rho), (0, 4));
        assert_eq!(find_cycle(0u8, |x| (x + 1) % 7), (0, 7));
        assert_eq!(find_cycle(1, |_: &i32| 9), (1, 1));
        assert_eq!(find_cycle(9, |_: &i32| 9), (0, 1));
    }

    #[test]
    fn nth_matches_brute_force() {
        for n in 0..50 {
            let mut s = 0;
            for _ in 0..n {
                s = rho(&s);
            }
            assert_eq!(nth_iter(0, rho, n), s, "n = {n}");
        }
        let huge = 1_000_000_000_000;
        assert_eq!(nth_iter(0, rho, huge), 3 + ((huge - 3) % 4) as u32);
    }

    #[test]
    fn works_on_compound_states() {
        // A small grid-like state: rotate a vector left by one each step.
        let start = vec!['a', 'b', 'c'];
        let rot = |v: &Vec<char>| {
            let mut v = v.clone();
            v.rotate_left(1);
            v
        };
        assert_eq!(find_cycle(start.clone(), rot), (0, 3));
        assert_eq!(nth_iter(start, rot, 1_000_000_001), vec!['c', 'a', 'b']);
    }
}
