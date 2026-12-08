//! Number theory helpers, generic over the built-in integer types
//! (`i8..=i128`, `u8..=u128`, `isize`, `usize`).
//!
//! Built on `num-traits` / `num-integer`: `gcd`, `ext_gcd` and `isqrt` come
//! from there, the modular arithmetic (`mul_mod`, `mod_pow`, `mod_inv`,
//! `crt`) and `is_prime` / `factorize` are implemented here. Where a product
//! could overflow, modular multiplication falls back to double-and-add in the
//! same type instead of widening, so even `u128` works. Results that don't
//! fit panic with a message, they never wrap.
use num_integer::{Integer, Roots};
use num_traits::{NumCast, PrimInt, Signed};
use std::fmt::Debug;

/// Any built-in integer type. (A shorthand for the bounds below, implemented
/// automatically.)
pub trait Int: PrimInt + Integer + Roots + Debug {}
impl<T: PrimInt + Integer + Roots + Debug> Int for T {}

/// Small constant of type `T` (`v` must fit, so use values up to 127).
fn c<T: Int>(v: u8) -> T {
    <T as NumCast>::from(v).expect("constant fits the integer type")
}

fn abs<T: Int>(x: T) -> T {
    if x < T::zero() { T::zero() - x } else { x }
}

pub fn gcd<T: Int>(a: T, b: T) -> T {
    a.gcd(&b)
}

/// Least common multiple. Panics if it doesn't fit `T`.
pub fn lcm<T: Int>(a: T, b: T) -> T {
    if a == T::zero() || b == T::zero() {
        return T::zero();
    }
    abs(a / a.gcd(&b))
        .checked_mul(&abs(b))
        .expect("lcm overflows the integer type")
}

pub fn gcd_all<T: Int>(it: impl IntoIterator<Item = T>) -> T {
    it.into_iter().fold(T::zero(), gcd)
}

pub fn lcm_all<T: Int>(it: impl IntoIterator<Item = T>) -> T {
    it.into_iter().fold(T::one(), lcm)
}

/// `(g, x, y)` with `a*x + b*y == g == gcd(a, b)`. Signed types only,
/// because `x` and `y` can be negative.
pub fn ext_gcd<T: Int + Signed>(a: T, b: T) -> (T, T, T) {
    let e = a.extended_gcd(&b);
    (e.gcd, e.x, e.y)
}

// x + y mod m, for x, y in [0, m): never overflows.
fn add_mod<T: Int>(x: T, y: T, m: T) -> T {
    if x >= m - y { x - (m - y) } else { x + y }
}

// x - y mod m, for x, y in [0, m).
fn sub_mod<T: Int>(x: T, y: T, m: T) -> T {
    if x >= y { x - y } else { m - (y - x) }
}

/// `a * b mod m` (`m > 0`) without overflowing, even when `a * b` doesn't fit.
pub fn mul_mod<T: Int>(a: T, b: T, m: T) -> T {
    assert!(m > T::zero(), "modulus must be positive");
    let (mut a, mut b) = (a.mod_floor(&m), b.mod_floor(&m));
    if let Some(p) = a.checked_mul(&b) {
        return p % m;
    }
    let two = c::<T>(2);
    let mut acc = T::zero();
    while b != T::zero() {
        if b % two == T::one() {
            acc = add_mod(acc, a, m);
        }
        a = add_mod(a, a, m);
        b = b / two;
    }
    acc
}

/// `base^exp mod m` (`exp >= 0`, `m > 0`).
pub fn mod_pow<T: Int>(base: T, exp: T, m: T) -> T {
    assert!(m > T::zero(), "modulus must be positive");
    assert!(exp >= T::zero(), "negative exponent");
    if m == T::one() {
        return T::zero();
    }
    let two = c::<T>(2);
    let (mut b, mut e, mut acc) = (base.mod_floor(&m), exp, T::one());
    while e != T::zero() {
        if e % two == T::one() {
            acc = mul_mod(acc, b, m);
        }
        b = mul_mod(b, b, m);
        e = e / two;
    }
    acc
}

/// Inverse of `a` modulo `m` (`m > 0`), if it exists. Works for unsigned
/// types too: the coefficients are tracked modulo `m`, never negative.
pub fn mod_inv<T: Int>(a: T, m: T) -> Option<T> {
    assert!(m > T::zero(), "modulus must be positive");
    let (mut r0, mut r1) = (m, a.mod_floor(&m));
    let (mut t0, mut t1) = (T::zero(), T::one());
    while r1 != T::zero() {
        let q = r0 / r1;
        (r0, r1) = (r1, r0 - q * r1);
        (t0, t1) = (t1, sub_mod(t0, mul_mod(q, t1, m), m));
    }
    (r0 == T::one()).then_some(t0)
}

/// Chinese remainder theorem. Solves `x ≡ r_i (mod m_i)` for all pairs
/// `(r_i, m_i)`; moduli need not be coprime. Returns `(x, lcm)` with
/// `0 <= x < lcm`, or `None` if the system has no solution. Panics if the
/// lcm doesn't fit `T`.
pub fn crt<T: Int>(eqs: &[(T, T)]) -> Option<(T, T)> {
    let (mut r, mut m) = (T::zero(), T::one());
    for &(r2, m2) in eqs {
        assert!(m2 > T::zero(), "moduli must be positive");
        let r2 = r2.mod_floor(&m2);
        let g = m.gcd(&m2);
        let d = sub_mod(r2, r % m2, m2); // (r2 - r) mod m2
        if d % g != T::zero() {
            return None;
        }
        let m2g = m2 / g;
        let t = if m2g == T::one() {
            T::zero()
        } else {
            let inv = mod_inv((m / g) % m2g, m2g).expect("coprime by construction");
            mul_mod(d / g, inv, m2g)
        };
        let new_m = m
            .checked_mul(&m2g)
            .expect("crt: lcm overflows the integer type");
        r = r + m * t; // < new_m
        m = new_m;
    }
    Some((r, m))
}

/// Integer square root, rounded down. Panics for negative `n`.
pub fn isqrt<T: Int>(n: T) -> T {
    Roots::sqrt(&n)
}

/// Miller-Rabin with the first 12 primes as bases: exact for every `n` below
/// 3.3 * 10^24, which covers all of `u64` (for bigger `u128` values it is a
/// very strong probable-prime test).
pub fn is_prime<T: Int>(n: T) -> bool {
    const BASES: [u8; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
    if n < c::<T>(2) {
        return false;
    }
    for p in BASES {
        let p = c::<T>(p);
        if n % p == T::zero() {
            return n == p;
        }
    }
    let two = c::<T>(2);
    let n1 = n - T::one();
    let (mut d, mut s) = (n1, 0u32);
    while d % two == T::zero() {
        d = d / two;
        s += 1;
    }
    'witness: for a in BASES {
        let mut x = mod_pow(c::<T>(a), d, n);
        if x == T::one() || x == n1 {
            continue;
        }
        for _ in 1..s {
            x = mul_mod(x, x, n);
            if x == n1 {
                continue 'witness;
            }
        }
        return false;
    }
    true
}

/// All primes `<= limit`, as any integer type.
pub fn sieve<T: Int>(limit: T) -> Vec<T> {
    let lim: usize = match NumCast::from(limit) {
        Some(l) if l >= 2 => l,
        _ => return vec![],
    };
    let mut is = vec![true; lim + 1];
    is[0] = false;
    is[1] = false;
    let mut i = 2;
    while i * i <= lim {
        if is[i] {
            let mut j = i * i;
            while j <= lim {
                is[j] = false;
                j += i;
            }
        }
        i += 1;
    }
    is.iter()
        .enumerate()
        .filter(|&(_, &p)| p)
        .filter_map(|(i, _)| NumCast::from(i))
        .collect()
}

/// Prime factorization as `(prime, exponent)` pairs, smallest prime first.
/// `n >= 1`. Trial division, so it is slow for large semiprimes.
pub fn factorize<T: Int>(mut n: T) -> Vec<(T, u32)> {
    assert!(n >= T::one(), "factorize needs n >= 1");
    let two = c::<T>(2);
    let mut out = Vec::new();
    let mut p = two;
    while p <= n / p {
        if n % p == T::zero() {
            let mut e = 0;
            while n % p == T::zero() {
                n = n / p;
                e += 1;
            }
            out.push((p, e));
        }
        p = if p == two { p + T::one() } else { p + two };
    }
    if n > T::one() {
        out.push((n, 1));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gcd_lcm() {
        assert_eq!(gcd(12, 18), 6);
        assert_eq!(gcd(-12, 18), 6);
        assert_eq!(gcd(0, 5), 5);
        assert_eq!(lcm(4, 6), 12);
        assert_eq!(lcm(-4, 6), 12);
        assert_eq!(lcm_all([2, 3, 4, 5]), 60);
        assert_eq!(gcd_all([12, 18, 30]), 6);
    }

    #[test]
    fn works_for_many_types() {
        assert_eq!(gcd(12u8, 18u8), 6u8);
        assert_eq!(gcd(12usize, 18usize), 6usize);
        assert_eq!(gcd(12u128, 18u128), 6u128);
        assert_eq!(lcm(4u16, 6u16), 12u16);
        assert_eq!(lcm_all([3usize, 4, 5]), 60usize);
        assert_eq!(gcd_all(Vec::<u32>::new()), 0u32);
        assert_eq!(mod_inv(3usize, 11usize), Some(4usize));
        assert_eq!(mod_inv(3i8, 11i8), Some(4i8));
        assert_eq!(isqrt(99usize), 9usize);
        assert_eq!(isqrt(99i8), 9i8);
        assert_eq!(factorize(360usize), vec![(2usize, 3), (3, 2), (5, 1)]);
        assert_eq!(factorize(100u8), vec![(2u8, 2), (5, 2)]);
    }

    #[test]
    #[should_panic(expected = "overflows")]
    fn lcm_overflow_panics() {
        lcm(200u8, 199u8);
    }

    #[test]
    fn ext_gcd_signed() {
        for (a, b) in [
            (240i64, 46),
            (46, 240),
            (-240, 46),
            (240, -46),
            (0, 5),
            (5, 0),
            (17, 13),
        ] {
            let (g, x, y) = ext_gcd(a, b);
            assert!(g >= 0, "({a},{b}) gave g={g}");
            assert_eq!(g, gcd(a, b));
            assert_eq!(a * x + b * y, g, "({a},{b})");
        }
        assert_eq!(ext_gcd(240i32, 46).0, 2);
    }

    #[test]
    fn modular() {
        assert_eq!(mod_inv(3, 11), Some(4));
        assert_eq!(mod_inv(-3, 11), Some(7));
        assert_eq!(mod_inv(2, 4), None);
        assert_eq!(mod_inv(5, 1), Some(0));
        assert_eq!(mod_pow(2, 10, 1000), 24);
        assert_eq!(mod_pow(3, 200, 13), 9);
        assert_eq!(mod_pow(-2i64, 3, 7), 6); // -8 mod 7
        assert_eq!(mod_pow(u64::MAX - 1, 2, u64::MAX), 1);
        // product overflows u64, falls back to double-and-add
        assert_eq!(mul_mod(u64::MAX - 1, u64::MAX - 2, u64::MAX), 2);
        assert_eq!(
            mul_mod(10u128.pow(30), 10u128.pow(30) + 1, 1_000_000_007u128),
            (10u128.pow(30) % 1_000_000_007) * ((10u128.pow(30) + 1) % 1_000_000_007)
                % 1_000_000_007
        );
        for a in 1..97u64 {
            let inv = mod_inv(a, 97).unwrap();
            assert_eq!(a * inv % 97, 1);
        }
    }

    #[test]
    fn crt_coprime_and_not() {
        // x = 2 mod 3, 3 mod 5, 2 mod 7  ->  23 mod 105
        assert_eq!(crt(&[(2, 3), (3, 5), (2, 7)]), Some((23, 105)));
        // non-coprime but consistent
        assert_eq!(crt(&[(1, 4), (3, 6)]), Some((9, 12)));
        // inconsistent
        assert_eq!(crt(&[(1, 4), (2, 6)]), None);
        // negative remainder, unsigned and signed types
        assert_eq!(crt(&[(-1, 5), (2, 7)]), Some((9, 35)));
        assert_eq!(crt(&[(2u32, 3u32), (3, 5), (2, 7)]), Some((23, 105)));
        // big moduli
        let (x, m) = crt(&[(1u64, 1_000_000_007), (2, 998_244_353)]).unwrap();
        assert_eq!(m, 1_000_000_007u64 * 998_244_353);
        assert_eq!((x % 1_000_000_007, x % 998_244_353), (1, 2));
        // empty system
        assert_eq!(crt::<i32>(&[]), Some((0, 1)));
    }

    #[test]
    fn primes() {
        assert!(is_prime(2) && is_prime(97) && is_prime(1_000_000_007));
        assert!(!is_prime(1) && !is_prime(91) && !is_prime(-7) && !is_prime(0));
        assert!(!is_prime(1_000_000_007u64 * 3));
        assert!(is_prime(18_446_744_073_709_551_557u64)); // largest prime below 2^64
        assert!(is_prime(251u8) && !is_prime(255u8));
        assert!(is_prime(127i8));
        assert!(is_prime(
            170_141_183_460_469_231_731_687_303_715_884_105_727u128
        )); // 2^127 - 1
        assert_eq!(sieve(30usize), vec![2, 3, 5, 7, 11, 13, 17, 19, 23, 29]);
        assert_eq!(sieve(30u8), vec![2u8, 3, 5, 7, 11, 13, 17, 19, 23, 29]);
        assert_eq!(sieve(-5i32), Vec::<i32>::new());
        assert_eq!(factorize(360), vec![(2, 3), (3, 2), (5, 1)]);
        assert_eq!(factorize(97), vec![(97, 1)]);
        assert_eq!(factorize(1), vec![]);
    }

    #[test]
    fn sqrt() {
        assert_eq!(isqrt(0), 0);
        assert_eq!(isqrt(15), 3);
        assert_eq!(isqrt(16), 4);
        assert_eq!(isqrt(u32::MAX as u64 * u32::MAX as u64), u32::MAX as u64);
        assert_eq!(isqrt(u64::MAX), u32::MAX as u64);
        assert_eq!(isqrt(u128::MAX), u64::MAX as u128);
        assert_eq!(isqrt(255u8), 15u8);
    }
}
