//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.
//!
//! not here: error_kind: a function of the C header only, it has no Rust call
//! not here: error_kind_name: a function of the C header only, it has no Rust call
//! not here: version: a function of the C header only, it has no Rust call
//! not here: force_scalar_kernel: a switch of the SIMD kernel, it has no number to test
//! not here: batch_kernel: it takes no argument and gives a text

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
                let shown = [a[0] as f64, a[1] as f64, a[2] as f64];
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
            cf_terms((x * y) as f32, &mut out).map(|r| (r, out))
        };
        best_rational(x = 0.318, m = 1000.0) => best_rational(x, m as u32);
        best_rational_f32(x = 0.318, m = 1000.0) => best_rational(x as f32, m as u32);
        rational_within(x = 0.318, t = 1.0e-3) => rational_within(x, t);
        rational_within_f32(x = 0.318, t = 1.0e-3) => rational_within(x as f32, t as f32);
    }
    ints("convergents", [3, 7, 15], |t| {
        let (mut p, mut q) = ([0_i64; 3], [0_i64; 3]);
        convergents(&t, &mut p, &mut q).map(|()| (p, q))
    });
    ints("cf_value", [3, 7, 15], |t| cf_value::<f64>(&t));
    ints("farey_neighbors", [2, 5, 10], |[p, q, n]| {
        farey_neighbors(p, q as u32, n as u32)
    });
    ints("simplest_between", [3, 10, 3], |[p, q, r]| {
        simplest_between(p, q as u32, r, 3)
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
            pade_eval(&[a as f32, b as f32], &[c as f32, d as f32], x as f32)
        };
        pade(a = 1.0, b = 1.0, c = 0.5) => {
            let (mut n, mut d, mut w) = ([0.0; 2], [0.0; 2], [0.0; 4]);
            pade(&[a, b, c], &mut n, &mut d, &mut w).map(|()| (n, d))
        };
        pade_f32(a = 1.0, b = 1.0, c = 0.5) => {
            let (mut n, mut d, mut w) = ([0.0_f32; 2], [0.0_f32; 2], [0.0_f32; 4]);
            pade(&[a as f32, b as f32, c as f32], &mut n, &mut d, &mut w).map(|()| (n, d))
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
            series_exp(&[a as f32, b as f32, c as f32], &mut o).map(|()| o)
        };
        series_log_f32(a = 1.0, b = 0.4, c = -0.15) => {
            let mut o = [0.0_f32; 3];
            series_log(&[a as f32, b as f32, c as f32], &mut o).map(|()| o)
        };
        series_reciprocal_f32(a = 1.3, b = -0.7, c = 0.2) => {
            let mut o = [0.0_f32; 3];
            series_reciprocal(&[a as f32, b as f32, c as f32], &mut o).map(|()| o)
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
        find_poly(x = 1.414_213_562_373_095_1, m = 100.0) => {
            let mut c = [0_i64; 3];
            find_poly(x, m as i64, 200, &mut c).map(|()| c)
        };
        find_poly_f32(x = 1.414_213_5, m = 100.0) => {
            let mut c = [0_i64; 3];
            find_poly(x as f32, m as i64, 200, &mut c).map(|()| c)
        };
        identify_linear(x = 4.5, a = 1.5, b = 0.25) => {
            let mut c = [0_i64; 3];
            identify_linear(x, &[a, b], 100, 200, &mut c).map(|()| c)
        };
        identify_linear_f32(x = 4.5, a = 1.5, b = 0.25) => {
            let mut c = [0_i64; 3];
            identify_linear(x as f32, &[a as f32, b as f32], 100, 200, &mut c).map(|()| c)
        };
        pslq(a = 1.0, b = 1.414_213_562_373_095_1, c = 5.828_427_124_746_19) => {
            let mut r = [0_i64; 3];
            pslq(&[a, b, c], 1000, 500, &mut r).map(|n| (n, r))
        };
        pslq_f32(a = 1.0, b = 1.414_213_5, c = 5.828_427) => {
            let mut r = [0_i64; 3];
            pslq(&[a as f32, b as f32, c as f32], 1000, 500, &mut r).map(|n| (n, r))
        };
    }
    ints("find_poly", [1, 100, 200], |[x, m, i]| {
        let mut c = [0_i64; 3];
        find_poly(1.414_213_562_373_095_1_f64 * x as f64, m, i as u32, &mut c).map(|()| c)
    });
    ints("pslq", [1000, 500, 1], |[m, i, _]| {
        let mut r = [0_i64; 3];
        pslq(
            &[1.0_f64, 1.414_213_562_373_095_1, 5.828_427_124_746_19],
            m,
            i as u32,
            &mut r,
        )
        .map(|n| (n, r))
    });
    ints("identify_linear", [1, 100, 200], |[_, m, i]| {
        let mut c = [0_i64; 3];
        identify_linear(4.5_f64, &[1.5, 0.25], m, i as u32, &mut c).map(|()| c)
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
        quadratic_cf(p, q, d as u64, &mut t).map(|n| (n, t))
    });
    ints("pell_general", [61, 3, 4], |[n, c, k]| {
        let mut o = vec![(0_u64, 0_u64); k.clamp(0, 6) as usize];
        pell_general(n.unsigned_abs() % (1 << 20), c, &mut o).map(|n| (n, o))
    });
    // The period of the square root of a large `n` has a length near `sqrt(n)`: a call with a huge `n` runs for
    // minutes, so `n` stays small here.
    for n in [0_u64, 1, 2, 4, 61, 109, 1_000_003, 1 << 20] {
        let name = "pell";
        run(name, &[n as f64], || pell(n));
        run("pell_negative", &[n as f64], || pell_negative(n));
        run("pell_nth", &[n as f64], || pell_nth(n, 3));
        for k in [0_u32, 1, 2, u32::MAX] {
            run("pell_nth", &[n as f64, f64::from(k)], || pell_nth(n, k));
        }
        for (x, y) in [(0, 0), (1, 0), (u64::MAX, u64::MAX), (3, 2), (u64::MAX, 1)] {
            run("pell_general_next", &[n as f64], || {
                pell_general_next(n, x, y)
            });
        }
        let mut t = [0_u64; 8];
        run("sqrt_cf", &[n as f64], || {
            let r = sqrt_cf(n, &mut t);
            Ok::<_, ()>((r, t))
        });
    }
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
    assert!(find_poly(1.5_f64, 10, 10, &mut empty_i).is_err());
    assert!(find_poly(1.5_f64, 10, 10, &mut [0_i64; 9]).is_err());
    assert!(identify_linear(1.5_f64, &[], 10, 10, &mut empty_i).is_err());
    assert!(identify_linear(1.5_f64, &[1.0], 10, 10, &mut [0_i64; 1]).is_err());
    assert!(pslq::<f64>(&[], 10, 10, &mut empty_i).is_err());
    assert!(pslq(&[1.0_f64; 9], 10, 10, &mut [0_i64; 9]).is_err());
    assert!(pslq(&[1.0_f64, 2.0], 10, 10, &mut empty_i).is_err());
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
