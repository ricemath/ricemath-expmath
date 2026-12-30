//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.
//!
// not here: error_kind: a function of the C header only, it has no Rust call
// not here: error_kind_name: a function of the C header only, it has no Rust call
// not here: version: a function of the C header only, it has no Rust call
// not here: force_scalar_kernel: a switch of the SIMD kernel, it has no number to test
// not here: batch_kernel: it takes no argument and gives a text

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_expmath::lll::{
    hermite_normal_form, integer_kernel, smith_normal_form, solve_integer,
};
use ricemath_expmath::pade::{series_exp, series_log, series_reciprocal};
use ricemath_expmath::quadratic::{
    pell_general, pell_general_next, pell_negative, pell_nth, quadratic_cf,
};
use ricemath_expmath::rational::{farey_neighbors, simplest_between};
use ricemath_expmath::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// A float as `f32`: through its text, so that NaN and infinity stay.
fn single(x: f64) -> f32 {
    x.to_string().parse().unwrap_or(f32::NAN)
}

/// A float as a whole number: NaN and a negative number give 0, a large number gives 4e9.
fn count(x: f64) -> u32 {
    format!("{:.0}", x.clamp(0.0, 4.0e9)).parse().unwrap_or(0)
}

/// A float as a whole number of `i64`, through its text.
fn whole(x: f64) -> i64 {
    format!("{:.0}", x.clamp(-9.0e18, 9.0e18))
        .parse()
        .unwrap_or(0)
}

/// A whole number as a float, for the message of a failure only.
fn real(n: i64) -> f64 {
    n.to_string().parse().unwrap_or(f64::NAN)
}

/// A whole number as `u32`: an entry that does not fit gives `u32::MAX`.
fn small(n: i64) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    if std::env::var_os("TRACE").is_some() {
        eprintln!("{name}{a:?}");
    }
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

/// The same, for a function with whole numbers: 0, -1 and the smallest and largest value.
fn ints<R: Debug, E: Debug>(name: &str, good: [i64; 3], call: impl Fn([i64; 3]) -> Result<R, E>) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    let special = [
        0,
        -1,
        1,
        i64::MIN,
        i64::MAX,
        i64::from(i32::MIN),
        i64::from(i32::MAX),
    ];
    for i in 0..3 {
        for x in special {
            for y in special {
                let mut a = good;
                a[i] = x;
                a[(i + 1) % 3] = y;
                let shown = a.map(real);
                run(name, &shown, || call(a));
            }
        }
    }
}

#[test]
fn constants_and_fractions() {
    sweeps! {
        // name(argument = good value, ...) => call;
        cf_terms(x = 0.7, y = 1.0) => {
            let mut out = [0_i64; 8];
            cf_terms(x * y, &mut out).map(|r| (r, out))
        };
        cf_terms_f32(x = 0.7, y = 1.0) => {
            let mut out = [0_i64; 8];
            cf_terms(single(x * y), &mut out).map(|r| (r, out))
        };
        best_rational(x = 0.3187, m = 1000.0) => best_rational(x, count(m));
        best_rational_f32(x = 0.3187, m = 1000.0) => best_rational(single(x), count(m));
        rational_within(x = 0.3187, t = 1.0e-3) => rational_within(x, t);
        rational_within_f32(x = 0.3187, t = 1.0e-3) => rational_within(single(x), single(t));
    }
    ints("convergents", [3, 7, 15], |t| {
        let (mut p, mut q) = ([0_i64; 3], [0_i64; 3]);
        convergents(&t, &mut p, &mut q).map(|()| (p, q))
    });
    ints("cf_value", [3, 7, 15], |t| cf_value::<f64>(&t));
    ints("farey_neighbors", [2, 5, 10], |[p, q, n]| {
        farey_neighbors(p, small(q), small(n))
    });
    ints("simplest_between", [3, 10, 3], |[p, q, r]| {
        simplest_between(p, small(q), r, 3)
    });
    for c in Constant::ALL {
        assert!(!constant::<f64>(c).is_nan() && !constant::<f32>(c).is_nan());
        let (hi, lo) = constant_dd(c);
        assert!(!hi.is_nan() && !lo.is_nan());
    }
}

#[test]
fn series_and_pade() {
    sweeps! {
        pade_eval(a = 1.0, b = 0.5, c = 1.0, d = -0.5, x = 0.7) => pade_eval(&[a, b], &[c, d], x);
        pade_eval_f32(a = 1.0, b = 0.5, c = 1.0, d = -0.5, x = 0.7) => {
            pade_eval(&[single(a), single(b)], &[single(c), single(d)], single(x))
        };
        pade(a = 1.0, b = 1.0, c = 0.5) => {
            let (mut n, mut d, mut w) = ([0.0; 2], [0.0; 2], [0.0; 4]);
            pade(&[a, b, c], &mut n, &mut d, &mut w).map(|()| (n, d))
        };
        pade_f32(a = 1.0, b = 1.0, c = 0.5) => {
            let (mut n, mut d, mut w) = ([0.0_f32; 2], [0.0_f32; 2], [0.0_f32; 4]);
            pade(&[single(a), single(b), single(c)], &mut n, &mut d, &mut w).map(|()| (n, d))
        };
        series_reciprocal(a = 1.3, b = -0.7, c = 0.2) => {
            let mut o = [0.0; 3];
            series_reciprocal(&[a, b, c], &mut o).map(|()| o)
        };
        series_exp(a = 0.0, b = 0.6, c = -0.3) => {
            let mut o = [0.0; 3];
            series_exp(&[a, b, c], &mut o).map(|()| o)
        };
        series_log(a = 1.0, b = 0.4, c = -0.15) => {
            let mut o = [0.0; 3];
            series_log(&[a, b, c], &mut o).map(|()| o)
        };
        series_exp_f32(a = 0.0, b = 0.6, c = -0.3) => {
            let mut o = [0.0_f32; 3];
            series_exp(&[single(a), single(b), single(c)], &mut o).map(|()| o)
        };
        series_log_f32(a = 1.0, b = 0.4, c = -0.15) => {
            let mut o = [0.0_f32; 3];
            series_log(&[single(a), single(b), single(c)], &mut o).map(|()| o)
        };
        series_reciprocal_f32(a = 1.3, b = -0.7, c = 0.2) => {
            let mut o = [0.0_f32; 3];
            series_reciprocal(&[single(a), single(b), single(c)], &mut o).map(|()| o)
        };
        pade_eval_batch(a = 1.0, b = 0.5, x = 0.7) => {
            let mut out = [Ok(0.0); 2];
            pade_eval_batch(&[1.0, a], &[1.0, b], &[x, x], &mut out).map_err(|_| ()).and_then(|()| out.iter().copied().collect::<Result<Vec<f64>, _>>().map_err(|_| ()))
        };
        series_reciprocal_batch(a = 1.3, b = -0.7, c = 0.2) => {
            let (mut o1, mut o2) = ([0.0; 3], [0.0; 3]);
            let mut results = [Ok(()); 2];
            series_reciprocal_batch(&[&[a, b, c], &[c, b, a]], &mut [&mut o1, &mut o2], &mut results)
                .map_err(|_| ())
                .and_then(|()| results.iter().copied().collect::<Result<Vec<()>, _>>().map_err(|_| ()))
                .map(|_| (o1, o2))
        };
    }
}

#[test]
fn relations() {
    sweeps! {
        find_poly(x = 2.449_489_742_783_178, m = 100.0) => {
            let mut c = [0_i64; 3];
            find_poly(x, whole(m), 200, &mut c).map(|()| c)
        };
        find_poly_f32(x = 2.449_489_7, m = 100.0) => {
            let mut c = [0_i64; 3];
            find_poly(single(x), whole(m), 200, &mut c).map(|()| c)
        };
        identify_linear(x = 4.5, a = 1.5, b = 0.25) => {
            let mut c = [0_i64; 3];
            identify_linear(x, &[a, b], 100, 200, &mut c).map(|()| c)
        };
        identify_linear_f32(x = 4.5, a = 1.5, b = 0.25) => {
            let mut c = [0_i64; 3];
            identify_linear(single(x), &[single(a), single(b)], 100, 200, &mut c).map(|()| c)
        };
        pslq(a = 1.0, b = 2.449_489_742_783_178, c = 7.898_979_485_566_356) => {
            let mut r = [0_i64; 3];
            pslq(&[a, b, c], 1000, 500, &mut r).map(|n| (n, r))
        };
        pslq_f32(a = 1.0, b = 2.449_489_7, c = 7.898_979) => {
            let mut r = [0_i64; 3];
            pslq(&[single(a), single(b), single(c)], 1000, 500, &mut r).map(|n| (n, r))
        };
    }
    ints("find_poly", [1, 100, 200], |[x, m, i]| {
        let mut c = [0_i64; 3];
        find_poly(2.449_489_742_783_178_f64 * real(x), m, small(i), &mut c).map(|()| c)
    });
    ints("pslq", [1000, 500, 1], |[m, i, _]| {
        let mut r = [0_i64; 3];
        pslq(
            &[1.0_f64, 2.449_489_742_783_178, 7.898_979_485_566_356],
            m,
            small(i),
            &mut r,
        )
        .map(|n| (n, r))
    });
    ints("identify_linear", [1, 100, 200], |[_, m, i]| {
        let mut c = [0_i64; 3];
        identify_linear(4.5_f64, &[1.5, 0.25], m, small(i), &mut c).map(|()| c)
    });
}

#[test]
fn integers() {
    ints("lll_reduce", [4, 7, 1], |[a, b, c]| {
        let mut m = [a, b, c, 9, 10, 1, 0, 0, 1];
        lll_reduce(&mut m, 3).map(|n| (n, m))
    });
    ints("hermite_normal_form", [4, 7, 2], |[a, b, c]| {
        let mut m = [a, b, c, 9, 3, 5];
        hermite_normal_form(&mut m, 3).map(|n| (n, m))
    });
    ints("smith_normal_form", [4, 7, 2], |[a, b, c]| {
        let (mut m, mut d) = ([a, b, c, 9, 3, 5], [0_i64; 2]);
        smith_normal_form(&mut m, 3, &mut d).map(|n| (n, m, d))
    });
    ints("integer_kernel", [2, 4, 6], |[a, b, c]| {
        let mut k = [0_i64; 9];
        integer_kernel(&[a, b, c, 1, 3, 5], 3, &mut k).map(|n| (n, k))
    });
    ints("solve_integer", [2, 1, 7], |[a, b, c]| {
        let mut x = [0_i64; 2];
        solve_integer(&[a, b, 1, 3], 2, &[c, 11], &mut x).map(|()| x)
    });
    ints("quadratic_cf", [3, 4, 17], |[p, q, d]| {
        let mut t = [0_i64; 12];
        quadratic_cf(p, q, d.unsigned_abs(), &mut t).map(|n| (n, t))
    });
    ints("pell_general", [61, 3, 4], |[n, c, k]| {
        let mut o = vec![(0_u64, 0_u64); usize::try_from(k.clamp(0, 6)).unwrap_or(0)];
        pell_general(n.unsigned_abs() % (1 << 20), c, &mut o).map(|n| (n, o))
    });
    // The period of the square root of a large `n` has a length near `sqrt(n)`: a call with a huge `n` runs for
    // minutes, so `n` stays small here.
    for n in [0_u64, 1, 2, 4, 61, 109, 1_000_003, 1 << 20] {
        pell_family(n);
    }
}

/// The functions of the Pell equation for one `n`.
fn pell_family(n: u64) {
    let shown = [real(i64::try_from(n).unwrap_or(0))];
    run("pell", &shown, || pell(n));
    run("pell_negative", &shown, || pell_negative(n));
    for k in [0_u32, 1, 2, u32::MAX] {
        run("pell_nth", &shown, || pell_nth(n, k));
    }
    for (x, y) in [(0, 0), (1, 0), (u64::MAX, u64::MAX), (3, 2), (u64::MAX, 1)] {
        run("pell_general_next", &shown, || pell_general_next(n, x, y));
    }
    let mut t = [0_u64; 8];
    run("sqrt_cf", &shown, || {
        let r = sqrt_cf(n, &mut t);
        Ok::<_, ()>((r, t))
    });
}

#[test]
fn empty_lists_and_wrong_lengths_are_errors_not_panics() {
    let mut empty_i = [0_i64; 0];
    let mut empty_f = [0.0_f64; 0];
    assert!(cf_terms(0.5_f64, &mut empty_i).is_err());
    assert!(convergents(&[], &mut empty_i, &mut [0_i64; 0]).is_err());
    assert!(convergents(&[1, 2], &mut [0; 1], &mut [0; 2]).is_err());
    assert!(cf_value::<f64>(&[]).is_err());
    assert!(pade_eval::<f64>(&[], &[], 0.5).is_err());
    assert!(pade::<f64>(&[], &mut [], &mut [], &mut []).is_err());
    assert!(series_reciprocal::<f64>(&[], &mut empty_f).is_err());
    assert!(series_exp::<f64>(&[], &mut empty_f).is_err());
    assert!(series_log::<f64>(&[], &mut empty_f).is_err());
    assert!(series_reciprocal::<f64>(&[1.0, 2.0], &mut [0.0; 40]).is_err());
}

#[test]
fn empty_lists_for_relations_are_errors() {
    let mut empty_i = [0_i64; 0];
    assert!(find_poly(1.5_f64, 10, 10, &mut empty_i).is_err());
    assert!(find_poly(1.5_f64, 10, 10, &mut [0_i64; 9]).is_err());
    assert!(identify_linear(1.5_f64, &[], 10, 10, &mut empty_i).is_err());
    assert!(identify_linear(1.5_f64, &[1.0], 10, 10, &mut [0_i64; 1]).is_err());
    assert!(pslq::<f64>(&[], 10, 10, &mut empty_i).is_err());
    assert!(pslq(&[1.0_f64; 9], 10, 10, &mut [0_i64; 9]).is_err());
    assert!(pslq(&[1.0_f64, 2.0], 10, 10, &mut empty_i).is_err());
}

#[test]
fn empty_lists_for_integer_functions_are_errors() {
    let mut empty_i = [0_i64; 0];
    assert!(lll_reduce(&mut empty_i, 0).is_err());
    assert!(lll_reduce(&mut [1, 2, 3], 2).is_err());
    assert!(hermite_normal_form(&mut empty_i, 0).is_err());
    assert!(hermite_normal_form(&mut [1, 2, 3], 2).is_err());
    assert!(smith_normal_form(&mut [1, 2, 3, 4], 2, &mut empty_i).is_err());
    assert!(integer_kernel(&[1, 2, 3, 4], 2, &mut empty_i).is_err());
    assert!(solve_integer(&[1, 2, 3, 4], 2, &[1], &mut [0_i64; 2]).is_err());
    assert!(solve_integer(&[1, 2, 3, 4], 2, &[1, 2], &mut empty_i).is_err());
    assert!(pell_general(61, 3, &mut []).is_ok()); // an empty buffer only counts
    let mut out = [Ok(0.0_f64); 1];
    assert!(pade_eval_batch(&[1.0], &[1.0], &[0.5, 0.6], &mut out).is_err());
    assert!(series_reciprocal_batch::<f64>(&[&[1.0]], &mut [], &mut []).is_err());
}
