//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_expmath::lll::solve_integer;
use ricemath_expmath::pade::{series_exp, series_log, series_reciprocal};
use ricemath_expmath::rational::farey_neighbors;
use ricemath_expmath::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

/// A whole number from a float in `low..high` (the float is an integer value after `floor`).
#[expect(clippy::cast_possible_truncation, reason = "the test limits are small")]
fn whole(x: f64) -> i64 {
    x.floor() as i64
}

/// A whole number of small size as a float.
fn real(n: i64) -> f64 {
    f64::from(i32::try_from(n).unwrap())
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

#[test]
fn the_terms_of_a_continued_fraction_give_the_float_back() {
    law(1, [(0.01, 200.0)], |[x]| {
        let mut t = [0_i64; 40];
        let (n, _) = cf_terms(x, &mut t).unwrap();
        let back: f64 = cf_value(&t[..n]).unwrap();
        close("cf_value(cf_terms(x))", back, x, 1e-12);
        let negative = cf_terms(-x, &mut [0_i64; 40]).unwrap();
        assert_eq!(negative.0 > 0, n > 0);
    });
}

#[test]
fn the_best_rational_is_not_beaten_by_a_brute_force_search() {
    law(2, [(0.0, 10.0)], |[x]| {
        let (p, q) = best_rational(x, 40).unwrap();
        let ours = (x - real(p) / f64::from(q)).abs();
        for d in 1..=40_u32 {
            let c = (x * f64::from(d)).round();
            let other = (x - c / f64::from(d)).abs();
            assert!(ours <= other + 1e-15, "x = {x}: {p}/{q} loses to {c}/{d}");
        }
        let (a, b) = rational_within(x, 1e-3).unwrap();
        assert!((x - real(a) / f64::from(b)).abs() <= 1e-3, "x = {x}");
    });
}

#[test]
fn the_farey_neighbours_have_determinant_one() {
    law(3, [(1.0, 60.0), (1.0, 60.0), (61.0, 200.0)], |[a, b, n]| {
        let (p, q) = (whole(a), u32::try_from(whole(b)).unwrap());
        if p.unsigned_abs().min(u64::from(q)) == 0 || gcd(p, i64::from(q)) != 1 {
            return;
        }
        let ((l, lq), (r, rq)) = farey_neighbors(p, q, u32::try_from(whole(n)).unwrap()).unwrap();
        assert_eq!(p * i64::from(lq) - l * i64::from(q), 1, "{p}/{q}");
        assert_eq!(r * i64::from(q) - p * i64::from(rq), 1, "{p}/{q}");
    });
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

#[test]
fn the_pell_pair_solves_its_equation_and_the_period_ends_with_twice_the_root() {
    law(4, [(2.0, 400.0)], |[x]| {
        let n = u64::try_from(whole(x)).unwrap();
        if n.isqrt().pow(2) == n {
            return;
        }
        // A pair outside `u64` is a documented `NoValue`, not a failure of the law.
        let Ok((px, py)) = pell(n) else {
            assert!(matches!(pell(n), Err(Error::NoValue { .. })), "n = {n}");
            return;
        };
        let (px, py) = (i128::from(px), i128::from(py));
        assert_eq!(px * px - i128::from(n) * py * py, 1, "n = {n}");
        let mut terms = [0_u64; 200];
        let (a0, period) = sqrt_cf(n, &mut terms);
        assert_eq!(terms[period - 1], 2 * a0, "n = {n}");
    });
}

#[test]
fn the_exponential_and_the_logarithm_of_a_series_are_inverse_functions() {
    law(5, [(-1.0, 1.0), (-1.0, 1.0), (-1.0, 1.0)], |[a, b, c]| {
        let g = [0.0, a, b, c];
        let (mut e, mut back) = ([0.0; 6], [0.0; 6]);
        series_exp(&[g[0], g[1], g[2], g[3], 0.0, 0.0], &mut e).unwrap();
        series_log(&e, &mut back).unwrap();
        for (i, want) in [0.0, a, b, c, 0.0, 0.0].into_iter().enumerate() {
            assert!(
                (back[i] - want).abs() <= 1e-12,
                "term {i}: {} not {want}",
                back[i]
            );
        }
    });
}

#[test]
fn a_series_times_its_reciprocal_is_one() {
    law(
        6,
        [(0.5, 2.0), (-1.0, 1.0), (-1.0, 1.0), (-1.0, 1.0)],
        |[a, b, c, d]| {
            let f = [a, b, c, d];
            let mut r = [0.0; 4];
            series_reciprocal(&f, &mut r).unwrap();
            for k in 0..4 {
                let product: f64 = (0..=k).map(|i| f[i] * r[k - i]).sum();
                let want = if k == 0 { 1.0 } else { 0.0 };
                assert!(
                    (product - want).abs() <= 1e-12,
                    "coefficient {k}: {product}"
                );
            }
        },
    );
}

#[test]
fn the_pade_approximant_of_the_exponential_is_close_to_it_and_the_batch_lane_has_the_same_bits() {
    let c = [1.0, 1.0, 0.5, 1.0 / 6.0, 1.0 / 24.0];
    let (mut num, mut den, mut work) = ([0.0; 3], [0.0; 3], [0.0; 9]);
    pade(&c, &mut num, &mut den, &mut work).unwrap();
    law(7, [(-0.5, 0.5)], |[x]| {
        let y = pade_eval(&num, &den, x).unwrap();
        close("[2/2] of exp", y, libm::exp(x), 1e-4);
        let mut lane = [Ok(0.0)];
        pade_eval_batch(&num, &den, &[x], &mut lane).unwrap();
        assert_eq!(lane[0].unwrap().to_bits(), y.to_bits());
    });
}

#[test]
fn the_double_double_constant_has_the_float_as_its_high_part() {
    for c in Constant::ALL {
        let (hi, lo) = constant_dd(c);
        assert_eq!(hi.to_bits(), constant::<f64>(c).to_bits(), "{c:?}");
        assert!(lo.abs() <= hi.abs() * f64::EPSILON / 2.0, "{c:?}");
        close("f32 constant", f64::from(constant::<f32>(c)), hi, 1e-7);
    }
}

#[test]
fn a_reduced_basis_has_the_same_determinant() {
    law(
        8,
        [
            (-500.0, 500.0),
            (-500.0, 500.0),
            (-500.0, 500.0),
            (-500.0, 500.0),
        ],
        |v| {
            let mut b = v.map(whole);
            let det = b[0] * b[3] - b[1] * b[2];
            if det == 0 {
                return;
            }
            lll_reduce(&mut b, 2).unwrap();
            assert_eq!((b[0] * b[3] - b[1] * b[2]).abs(), det.abs(), "{v:?}");
        },
    );
}

#[test]
fn the_solution_of_an_integer_system_satisfies_it() {
    law(
        9,
        [
            (-9.0, 9.0),
            (-9.0, 9.0),
            (-9.0, 9.0),
            (-9.0, 9.0),
            (-9.0, 9.0),
            (-9.0, 9.0),
        ],
        |v| {
            let w = v.map(whole);
            let (a, x0) = ([w[0], w[1], w[2], w[3]], [w[4], w[5]]);
            let b = [a[0] * x0[0] + a[1] * x0[1], a[2] * x0[0] + a[3] * x0[1]];
            let mut x = [0_i64; 2];
            if solve_integer(&a, 2, &b, &mut x).is_ok() {
                assert_eq!(a[0] * x[0] + a[1] * x[1], b[0], "{a:?} {b:?}");
                assert_eq!(a[2] * x[0] + a[3] * x[1], b[1], "{a:?} {b:?}");
            }
        },
    );
}

#[test]
fn a_relation_found_by_pslq_and_find_poly_holds() {
    law(10, [(1.1, 3.0), (2.0, 6.0), (1.0, 5.0)], |[r, m, k]| {
        let (m, k) = (real(whole(m)), real(whole(k)));
        let x = [1.0, r, m + k * r];
        let mut rel = [0_i64; 3];
        if pslq(&x, 100, 2000, &mut rel).is_ok() {
            let sum: f64 = rel.iter().zip(x).map(|(&c, v)| real(c) * v).sum();
            assert!(sum.abs() <= 1e-9, "x = {x:?}, relation {rel:?}");
        }
        let root = libm::sqrt(m + 1.5);
        let mut c = [0_i64; 3];
        if find_poly(root, 1000, 2000, &mut c).is_ok() {
            let value = real(c[0]) + root * (real(c[1]) + root * real(c[2]));
            assert!(value.abs() <= 1e-8, "root {root}, polynomial {c:?}");
        }
    });
}
