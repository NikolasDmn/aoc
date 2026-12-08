use std::str::FromStr;

/// Every integer in `s`, in order. A `-` right before a number makes it
/// negative, unless that `-` directly follows another digit (so `"7-8"` is
/// `[7, 8]`, but `"x=-3"` is `[-3]`). Numbers that don't fit `T` (for example
/// a negative into an unsigned type) are skipped.
pub fn ints<T: FromStr>(s: &str) -> Vec<T> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() {
            let neg = i > 0 && b[i - 1] == b'-' && !(i > 1 && b[i - 2].is_ascii_digit());
            let start = if neg { i - 1 } else { i };
            let mut j = i;
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            if let Ok(v) = s[start..j].parse() {
                out.push(v);
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

/// Blocks separated by one or more blank lines.
pub fn paragraphs(input: &str) -> Vec<&str> {
    let normalized_sep = |c: &str| c.trim().is_empty();
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    let mut end = 0;
    let mut pos = 0;
    for line in input.split_inclusive('\n') {
        let line_end = pos + line.len();
        if normalized_sep(line) {
            if let Some(s) = start.take() {
                out.push(input[s..end].trim_end());
            }
        } else {
            if start.is_none() {
                start = Some(pos);
            }
            end = line_end;
        }
        pos = line_end;
    }
    if let Some(s) = start {
        out.push(input[s..end].trim_end());
    }
    out
}

// ---------------------------------------------------------------------------
// scan: tiny pattern-based parsing, no regex needed
// ---------------------------------------------------------------------------

/// Tuples of `FromStr` values that [`scan`] can produce (1 to 6 elements).
pub trait FromScan: Sized {
    fn from_scan(parts: &[&str]) -> Option<Self>;
}

macro_rules! impl_from_scan {
    ($($T:ident $i:tt),+) => {
        impl<$($T: FromStr),+> FromScan for ($($T,)+) {
            fn from_scan(p: &[&str]) -> Option<Self> {
                Some(($(p.get($i)?.parse::<$T>().ok()?,)+))
            }
        }
    };
}
impl_from_scan!(A 0);
impl_from_scan!(A 0, B 1);
impl_from_scan!(A 0, B 1, C 2);
impl_from_scan!(A 0, B 1, C 2, D 3);
impl_from_scan!(A 0, B 1, C 2, D 3, E 4);
impl_from_scan!(A 0, B 1, C 2, D 3, E 4, F 5);

/// Cut `input` along `pattern`, where each `{}` matches anything (up to the
/// next literal text). Returns the matched pieces, trimmed, or `None` if the
/// literal parts don't line up. Adjacent `{}{}` is ambiguous and panics.
pub fn scan_parts<'a>(input: &'a str, pattern: &str) -> Option<Vec<&'a str>> {
    let lits: Vec<&str> = pattern.split("{}").collect();
    let mut rest = input.strip_prefix(lits[0])?;
    let mut out = Vec::new();
    for (i, lit) in lits.iter().enumerate().skip(1) {
        let last = i == lits.len() - 1;
        if last && lit.is_empty() {
            out.push(rest.trim());
            rest = "";
        } else if last {
            out.push(rest.strip_suffix(lit)?.trim());
            rest = "";
        } else {
            assert!(!lit.is_empty(), "adjacent {{}} placeholders are ambiguous");
            let idx = rest.find(lit)?;
            out.push(rest[..idx].trim());
            rest = &rest[idx + lit.len()..];
        }
    }
    rest.is_empty().then_some(out)
}

/// Parse `input` against `pattern` into a tuple. The tuple type decides how
/// each `{}` is parsed:
///
/// ```
/// let (n, from, to): (usize, u8, u8) = aoc::scan!("move 3 from 1 to 2", "move {} from {} to {}").unwrap();
/// assert_eq!((n, from, to), (3, 1, 2));
/// ```
pub fn scan<T: FromScan>(input: &str, pattern: &str) -> Option<T> {
    T::from_scan(&scan_parts(input, pattern)?)
}

/// `scan!(input, "pattern {} with {} holes")` -> `Option<(A, B, ...)>`.
#[macro_export]
macro_rules! scan {
    ($input:expr, $pattern:literal) => {
        $crate::parse::scan($input, $pattern)
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ints_basic() {
        assert_eq!(ints::<i64>("a=1, b=-22 c 333"), vec![1, -22, 333]);
    }

    #[test]
    fn ints_dash_between_numbers_is_separator() {
        assert_eq!(ints::<i64>("7-8"), vec![7, 8]);
        assert_eq!(ints::<usize>("5-7,6,2"), vec![5, 7, 6, 2]);
    }

    #[test]
    fn ints_unsigned_skips_negative() {
        assert_eq!(ints::<u32>("x=-3 y=4"), vec![4]);
    }

    #[test]
    fn paragraphs_split() {
        let p = paragraphs("a\nb\n\nc\n\n\nd\ne\n");
        assert_eq!(p, vec!["a\nb", "c", "d\ne"]);
    }

    #[test]
    fn scan_basic() {
        let (n, a, b): (usize, usize, usize) =
            scan("move 3 from 1 to 2", "move {} from {} to {}").unwrap();
        assert_eq!((n, a, b), (3, 1, 2));
    }

    #[test]
    fn scan_strings_and_trailing_text() {
        let (name, v): (String, i32) = scan("Sue: -4", "{}: {}").unwrap();
        assert_eq!((name.as_str(), v), ("Sue", -4));
        let (x,): (u32,) = scan("a=5;", "a={};").unwrap();
        assert_eq!(x, 5);
        let (rest,): (String,) = scan("key: some value", "key: {}").unwrap();
        assert_eq!(rest, "some value");
    }

    #[test]
    fn scan_mismatch_is_none() {
        assert_eq!(scan::<(u32,)>("hello", "bye {}"), None);
        assert_eq!(scan::<(u32,)>("x=abc", "x={}"), None);
        assert_eq!(scan::<(u32, u32)>("1 2", "{} {} extra"), None);
    }

    #[test]
    fn scan_macro() {
        let r: Option<(u8, u8)> = crate::scan!("3-9", "{}-{}");
        assert_eq!(r, Some((3, 9)));
    }
}
