//! Inclusive integer intervals and sets of them.
use std::ops::RangeInclusive;

/// Inclusive interval `[start, end]`, `start <= end`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Interval {
    pub start: i64,
    pub end: i64,
}

impl Interval {
    pub fn new(start: i64, end: i64) -> Self {
        assert!(start <= end, "interval {start}..={end} is empty");
        Self { start, end }
    }

    /// Number of integers inside.
    pub fn len(&self) -> i64 {
        self.end - self.start + 1
    }

    pub fn contains(&self, x: i64) -> bool {
        self.start <= x && x <= self.end
    }

    pub fn overlaps(&self, o: &Interval) -> bool {
        self.start <= o.end && o.start <= self.end
    }

    /// Overlapping or directly adjacent (`[1,3]` touches `[4,6]`).
    pub fn touches(&self, o: &Interval) -> bool {
        self.start <= o.end + 1 && o.start <= self.end + 1
    }

    pub fn intersect(&self, o: &Interval) -> Option<Interval> {
        let (s, e) = (self.start.max(o.start), self.end.min(o.end));
        (s <= e).then(|| Interval::new(s, e))
    }

    /// The parts of `self` not covered by `o` (0, 1 or 2 intervals).
    pub fn subtract(&self, o: &Interval) -> Vec<Interval> {
        if !self.overlaps(o) {
            return vec![*self];
        }
        let mut out = Vec::new();
        if self.start < o.start {
            out.push(Interval::new(self.start, o.start - 1));
        }
        if o.end < self.end {
            out.push(Interval::new(o.end + 1, self.end));
        }
        out
    }
}

impl From<RangeInclusive<i64>> for Interval {
    fn from(r: RangeInclusive<i64>) -> Self {
        Interval::new(*r.start(), *r.end())
    }
}

/// A set of integers stored as sorted, disjoint, non-touching intervals.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IntervalSet {
    v: Vec<Interval>,
}

impl IntervalSet {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add an interval, merging anything it overlaps or touches.
    pub fn insert(&mut self, iv: impl Into<Interval>) {
        let iv = iv.into();
        self.v.push(iv);
        self.v.sort();
        let mut merged: Vec<Interval> = Vec::with_capacity(self.v.len());
        for cur in self.v.drain(..) {
            match merged.last_mut() {
                Some(last) if last.touches(&cur) => last.end = last.end.max(cur.end),
                _ => merged.push(cur),
            }
        }
        self.v = merged;
    }

    /// Remove every integer in `iv` from the set.
    pub fn remove(&mut self, iv: impl Into<Interval>) {
        let iv = iv.into();
        self.v = self.v.iter().flat_map(|x| x.subtract(&iv)).collect();
    }

    pub fn contains(&self, x: i64) -> bool {
        // binary search on the sorted intervals
        match self.v.binary_search_by(|iv| {
            if x < iv.start {
                std::cmp::Ordering::Greater
            } else if x > iv.end {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Equal
            }
        }) {
            Ok(_) => true,
            Err(_) => false,
        }
    }

    /// Total number of integers in the set.
    pub fn total_len(&self) -> i64 {
        self.v.iter().map(Interval::len).sum()
    }

    /// Number of separate intervals.
    pub fn count(&self) -> usize {
        self.v.len()
    }

    pub fn is_empty(&self) -> bool {
        self.v.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Interval> {
        self.v.iter()
    }

    pub fn intersection(&self, other: &IntervalSet) -> IntervalSet {
        let (mut i, mut j) = (0, 0);
        let mut out = Vec::new();
        while i < self.v.len() && j < other.v.len() {
            if let Some(x) = self.v[i].intersect(&other.v[j]) {
                out.push(x);
            }
            if self.v[i].end < other.v[j].end {
                i += 1;
            } else {
                j += 1;
            }
        }
        IntervalSet { v: out }
    }
}

impl<I: Into<Interval>> FromIterator<I> for IntervalSet {
    fn from_iter<T: IntoIterator<Item = I>>(iter: T) -> Self {
        let mut s = IntervalSet::new();
        for iv in iter {
            s.insert(iv);
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interval_basics() {
        let a = Interval::new(1, 5);
        assert_eq!(a.len(), 5);
        assert!(a.contains(5) && !a.contains(6));
        assert!(a.overlaps(&Interval::new(5, 9)));
        assert!(!a.overlaps(&Interval::new(6, 9)));
        assert!(a.touches(&Interval::new(6, 9)));
        assert_eq!(a.intersect(&Interval::new(4, 9)), Some(Interval::new(4, 5)));
        assert_eq!(a.intersect(&Interval::new(6, 9)), None);
    }

    #[test]
    fn subtract_cases() {
        let a = Interval::new(1, 10);
        assert_eq!(
            a.subtract(&Interval::new(4, 6)),
            vec![Interval::new(1, 3), Interval::new(7, 10)]
        );
        assert_eq!(a.subtract(&Interval::new(0, 3)), vec![Interval::new(4, 10)]);
        assert_eq!(a.subtract(&Interval::new(0, 20)), vec![]);
        assert_eq!(a.subtract(&Interval::new(11, 12)), vec![a]);
    }

    #[test]
    fn set_merges_and_removes() {
        let mut s = IntervalSet::new();
        s.insert(3..=5);
        s.insert(10..=14);
        s.insert(16..=20);
        s.insert(12..=18);
        assert_eq!(
            s.iter().copied().collect::<Vec<_>>(),
            vec![Interval::new(3, 5), Interval::new(10, 20)]
        );
        assert_eq!(s.total_len(), 3 + 11);
        s.insert(6..=9); // touches both sides
        assert_eq!(s.count(), 1);
        s.remove(8..=12);
        assert_eq!(s.count(), 2);
        assert!(s.contains(7) && !s.contains(8) && !s.contains(12) && s.contains(13));
    }

    #[test]
    fn set_intersection_and_collect() {
        let a: IntervalSet = [1..=5, 10..=15].into_iter().collect();
        let b: IntervalSet = [4..=11, 14..=20].into_iter().collect();
        let x = a.intersection(&b);
        assert_eq!(
            x.iter().copied().collect::<Vec<_>>(),
            vec![
                Interval::new(4, 5),
                Interval::new(10, 11),
                Interval::new(14, 15)
            ]
        );
    }
}
