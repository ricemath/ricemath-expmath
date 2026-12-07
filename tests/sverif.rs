//! Independent fresh-point replay and release contract witnesses.
mod common;
use common::Out;
use ricemath_expmath::{
    Error, Float, best_rational, cf_terms, cf_value, convergents, find_poly, identify_linear,
    lll_reduce, pade, pade_eval, pell, pslq, rational_within, sqrt_cf,
};
use ricemath_expmath::{lll as l, pade as p, quadratic as q, rational as r};
macro_rules! dispatch {
    ($name:expr; $($($key:literal)|+ => $body:expr,)* _ => $fallback:expr,) => {
        match $name { $($($key)|+ => $body,)* _ => $fallback }
    };
}
fn evaluate<T: Float>(name: &str, raw: &str) -> Result<Vec<Out>, Error> {
    let a: Vec<&str> = raw.split(',').collect();
    let i = |n: usize| a[n].parse::<i64>().unwrap();
    let u = |n: usize| a[n].parse::<u64>().unwrap();
    let s = |n: usize| a[n].parse::<usize>().unwrap();
    let f = |n: usize| T::from_f64(a[n].parse().unwrap());
    let ints = |start: usize| {
        a[start..]
            .iter()
            .map(|v| v.parse().unwrap())
            .collect::<Vec<i64>>()
    };
    Ok(dispatch!(name;
        "cf_terms" => { let mut t = vec![0; s(1)]; let (n, b) = cf_terms(f(0), &mut t)?; [ vec![Out::from(n), Out::from(b)], t[..n].iter().map(|&v| Out::from(v)).collect(), ] .concat() },
        "convergents" => { let t = ints(0); let (mut p, mut q) = (vec![0; t.len()], vec![0; t.len()]); convergents(&t, &mut p, &mut q)?; p.into_iter().chain(q).map(Out::from).collect() },
        "cf_value" => vec![common::fl(cf_value::<T>(&ints(0))?)],
        "best_rational" | "rational_within" => { let (x, y) = if name == "best_rational" { best_rational(f(0), u32::try_from(u(1)).unwrap())? } else { rational_within(f(0), f(1))? }; vec![Out::from(x), Out::from(y)] },
        "farey_neighbors" => { let ((x, y), (z, w)) = r::farey_neighbors( i(0), u32::try_from(u(1)).unwrap(), u32::try_from(u(2)).unwrap(), )?; vec![Out::from(x), Out::from(y), Out::from(z), Out::from(w)] },
        "simplest_between" => { let (x, y) = r::simplest_between( i(0), u32::try_from(u(1)).unwrap(), i(2), u32::try_from(u(3)).unwrap(), )?; vec![Out::from(x), Out::from(y)] },
        _ => return evaluate_quadratic::<T>(name, raw),
    ))
}
fn evaluate_quadratic<T: Float>(name: &str, raw: &str) -> Result<Vec<Out>, Error> {
    let a: Vec<&str> = raw.split(',').collect();
    let i = |n: usize| a[n].parse::<i64>().unwrap();
    let u = |n: usize| a[n].parse::<u64>().unwrap();
    let s = |n: usize| a[n].parse::<usize>().unwrap();
    let pair = |(x, y): (u64, u64)| vec![Out::from(x), Out::from(y)];
    Ok(dispatch!(name;
        "sqrt_cf" => { let mut t = vec![0; s(1)]; let (a, n) = sqrt_cf(u(0), &mut t); [ vec![Out::from(a), Out::from(n)], t[..n.min(t.len())].iter().map(|&v| Out::from(v)).collect(), ] .concat() },
        "pell" => pair(pell(u(0))?),
        "pell_negative" => pair(q::pell_negative(u(0))?),
        "pell_nth" => pair(q::pell_nth(u(0), u32::try_from(u(1)).unwrap())?),
        "pell_general_next" => pair(q::pell_general_next(u(0), u(1), u(2))?),
        "quadratic_cf" => { let mut t = vec![0; s(3)]; let (a, b) = q::quadratic_cf(i(0), i(1), u(2), &mut t)?; [ vec![Out::from(a), Out::from(b)], t[..(a + b).min(t.len())] .iter() .map(|&v| Out::from(v)) .collect(), ] .concat() },
        "pell_general" => { let mut t = vec![(0, 0); s(2)]; let n = q::pell_general(u(0), i(1), &mut t)?; [ vec![Out::from(n)], t[..n.min(t.len())].iter().flat_map(|&v| pair(v)).collect(), ] .concat() },
        _ => return evaluate_more::<T>(name, raw),
    ))
}
fn evaluate_more<T: Float>(name: &str, raw: &str) -> Result<Vec<Out>, Error> {
    let a: Vec<&str> = raw.split(',').collect();
    let s = |n: usize| a[n].parse::<usize>().unwrap();
    let f = |n: usize| T::from_f64(a[n].parse().unwrap());
    let ints = |start: usize| {
        a[start..]
            .iter()
            .map(|v| v.parse().unwrap())
            .collect::<Vec<i64>>()
    };
    let floats = |start: usize| (start..a.len()).map(f).collect::<Vec<_>>();
    Ok(dispatch!(name;
        "pade" => { let (mut n, mut d, mut w) = (vec![T::ZERO; s(0)], vec![T::ZERO; s(1)], vec![T::ZERO; 64]); pade(&floats(2), &mut n, &mut d, &mut w)?; n.into_iter().chain(d).map(common::fl).collect() },
        "pade_eval" => vec![common::fl(pade_eval(&[f(0), f(1)], &[f(2), f(3)], f(4))?)],
        "series_exp" | "series_log" | "series_reciprocal" => { let mut out = vec![T::ZERO; a.len()]; let f = floats(0); match name { "series_exp" => p::series_exp(&f, &mut out)?, "series_log" => p::series_log(&f, &mut out)?, _ => p::series_reciprocal(&f, &mut out)?, } out.into_iter().map(common::fl).collect() },
        "pslq" | "find_poly" | "identify_linear" => { let mut rel = vec![0; 2]; match name { "pslq" => { pslq(&floats(0), 1000, 1000, &mut rel)?; } "find_poly" => { find_poly(f(0), 1000, 1000, &mut rel)?; } _ => { identify_linear(f(0), &[f(1)], 1000, 1000, &mut rel)?; } } rel.into_iter().map(Out::from).collect() },
        "lll_reduce" => { let mut b = ints(1); let n = lll_reduce(&mut b, s(0))?; [vec![Out::from(n)], b.into_iter().map(Out::from).collect()].concat() },
        "hermite_normal_form" | "smith_normal_form" => { let mut b = ints(1); let mut d = vec![0; 2]; let n = if name == "hermite_normal_form" { l::hermite_normal_form(&mut b, s(0))? } else { l::smith_normal_form(&mut b, s(0), &mut d)? }; [ vec![Out::from(n)], if name == "hermite_normal_form" { b } else { d } .into_iter() .map(Out::from) .collect(), ] .concat() },
        "integer_kernel" => { let b = ints(1); let mut k = vec![0; s(0) * s(0) + 2]; let n = l::integer_kernel(&b, s(0), &mut k)?; [vec![Out::from(n)], k.into_iter().map(Out::from).collect()].concat() },
        "solve_integer" => { let b = ints(1); let mut x = vec![0; s(0) + 2]; l::solve_integer(&b[..4], s(0), &b[4..], &mut x)?; x.into_iter().map(Out::from).collect() },
        _ => panic!("unknown function {name}"),
    ))
}
fn fresh<T: Float>() {
    common::replay::<T, _>("cf_value", |c| {
        Ok(vec![common::fl(cf_value::<T>(&c.ints(0, c.len()))?)])
    })
    .unwrap();
    let precision = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    let mut count = 0;
    for row in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .filter(|r| !r.starts_with('#'))
    {
        let fields: Vec<_> = row.split('\t').collect();
        let [ty, name, a, b, c, d, e, f, g, expected, scale, k, x] = fields.as_slice() else {
            panic!("bad row")
        };
        let raw = [a, b, c, d, e, f, g]
            .into_iter()
            .filter(|v| **v != "-")
            .copied()
            .collect::<Vec<_>>()
            .join(",");
        let args = raw.as_str();
        if *ty != precision {
            continue;
        }
        let got = evaluate::<T>(name, args).unwrap();
        let want: Vec<_> = expected.split(',').collect();
        assert_eq!(got.len(), want.len(), "{name} {args}");
        if *x != "-" {
            assert_eq!(x.split(',').count(), got.len(), "X width: {name} {args}");
        }
        let scale: f64 = scale.parse().unwrap();
        let bound = k.parse::<f64>().unwrap() * T::EPSILON.to_f64() * scale;
        for (j, (g, w)) in got.iter().zip(want).enumerate() {
            match g {
                Out::I(v) => {
                    assert_eq!(*v, w.parse::<i128>().unwrap(), "{name} {args} [{j}]");
                    if *x != "-" {
                        let x = x.split(',').nth(j).unwrap().parse::<i128>().unwrap();
                        assert_eq!(*v, x, "route S: {name} {args} [{j}]");
                    }
                }
                Out::F(v) => {
                    let o = w.parse::<f64>().unwrap();
                    if scale.to_bits() == 0 {
                        assert_eq!(v.to_bits(), o.to_bits(), "{name} {args}");
                    } else {
                        assert!(
                            (v - o).abs() <= bound,
                            "{name} {args} [{j}]: {v} oracle {o} bound {bound}"
                        );
                    }
                    if *x != "-" {
                        let x = x.split(',').nth(j).unwrap().parse::<f64>().unwrap();
                        assert!(
                            (x - o).abs() <= bound,
                            "O/X disagreement: {name} {args} [{j}]"
                        );
                        assert!(
                            (v - x).abs() <= bound,
                            "X: {name} {args} [{j}]: {v} reference {x} bound {bound}"
                        );
                    }
                }
            }
        }
        count += 1;
    }
    assert!(count >= 60, "fresh input coverage");
}
#[test]
fn fresh_f64() {
    fresh::<f64>();
}
#[test]
fn fresh_f32() {
    fresh::<f32>();
}
#[test]
fn signed_zero_cf_contract() {
    let mut t = [0; 4];
    let (n, done) = cf_terms(-0.0_f64, &mut t).unwrap();
    assert!(done);
    assert_eq!(
        cf_value::<f64>(&t[..n]).unwrap().to_bits(),
        0.0_f64.to_bits()
    );
}
#[test]
fn dyadic_round_trips() {
    for n in -2000_i64..=2000 {
        let x = n.to_string().parse::<f64>().unwrap() / 1024.0;
        let mut terms = [0; 64];
        let (count, done) = cf_terms(x, &mut terms).unwrap();
        assert!(done);
        assert_eq!(
            cf_value::<f64>(&terms[..count]).unwrap().to_bits(),
            x.to_bits(),
            "numerator {n}"
        );
    }
}

use ricemath_expmath::constants::{Constant, constant, constant_dd};
fn constants<T: Float>() -> usize {
    let r = common::replay::<T, _>("constant", |c| {
        Ok(vec![common::fl(constant::<T>(Constant::ALL[c.size(0)]))])
    });
    let report = r.unwrap();
    assert_eq!(report.x_rows, 0);
    report.rows
}
#[test]
fn all_functions_have_independent_routes() {
    use std::collections::BTreeSet;
    let expected: BTreeSet<_> = concat!(
        "cf_terms convergents cf_value best_rational rational_within farey_neighbors ",
        "simplest_between sqrt_cf pell pell_negative pell_nth pell_general ",
        "pell_general_next quadratic_cf pade pade_eval series_reciprocal series_exp ",
        "series_log pslq find_poly identify_linear lll_reduce hermite_normal_form ",
        "smith_normal_form integer_kernel solve_integer "
    )
    .trim_end()
    .split(' ')
    .collect();
    for precision in ["f64", "f32"] {
        let rows: Vec<_> = include_str!("sverif/generated/fresh_points.tsv")
            .lines()
            .filter(|r| r.starts_with(precision))
            .map(|r| r.split('\t').collect::<Vec<_>>())
            .collect();
        let actual: BTreeSet<_> = rows.iter().map(|f| f[1]).collect();
        assert_eq!(actual, expected, "{precision}: fresh O coverage");
        for name in &expected {
            assert!(
                rows.iter().filter(|f| f[1] == *name).count() >= 3,
                "{precision}: {name} needs the full fresh input family"
            );
        }
        let x: BTreeSet<_> = rows.iter().filter(|f| f[12] != "-").map(|f| f[1]).collect();
        assert_eq!(
            x,
            [
                "cf_value",
                "pade",
                "pade_eval",
                "pslq",
                "find_poly",
                "identify_linear"
            ]
            .into_iter()
            .collect()
        );
        println!(
            "{precision}: fresh X unavailable for {:?}; P is separate",
            expected.difference(&x).copied().collect::<Vec<_>>()
        );
    }
    println!(
        "constant and constant_dd: X unavailable; LLL package route unavailable \
         (no fplll/fpylll); C extension routes: capi/tests/replay.rs."
    );
    assert_eq!((constants::<f64>(), constants::<f32>()), (12, 12));
    let dd = common::replay::<f64, _>("constant_dd", |c| {
        let (hi, lo) = constant_dd(Constant::ALL[c.size(0)]);
        assert!(lo.abs() <= hi.abs() * f64::EPSILON / 2.0);
        Ok(vec![Out::F(hi), Out::F(lo)])
    })
    .unwrap();
    assert_eq!(dd.rows, 24);
    assert_eq!(expected.len() + 2, 29);
}
fn no_value<V: core::fmt::Debug>(r: &Result<V, Error>) {
    assert!(matches!(r, Err(Error::NoValue { .. })), "{r:?}");
}
fn bad_in<V: core::fmt::Debug>(r: &Result<V, Error>, n: &str) {
    assert!(
        matches!(r, Err(Error::InvalidInput { name, .. }) if *name == n),
        "{r:?}"
    );
}
fn range_ends<T: Float>() {
    let eps = 1.0 - T::EPSILON.to_f64();
    let (cf_low, cf_high) = (2.0_f64.powi(-62), 2.0_f64.powi(62));
    let (rat_low, rat_high) = (2.0_f64.powi(-30), 2.0_f64.powi(30));
    for sign in [-1.0, 1.0] {
        let s = |x: f64| T::from_f64(sign * x);
        let one = if sign < 0.0 { -1 } else { 1 };
        let mut terms = [0; 64];
        for x in [cf_low / 2.0, cf_low * eps, cf_high] {
            no_value(&cf_terms(s(x), &mut terms));
        }
        // Powers of two have a one- or two-term exact expansion at the lower endpoint.
        let (count, complete) = cf_terms(s(cf_low), &mut terms).unwrap();
        assert!(complete);
        let (mut p, mut q) = ([0; 64], [0; 64]);
        convergents(&terms[..count], &mut p[..count], &mut q[..count]).unwrap();
        assert_eq!((p[count - 1], q[count - 1]), (one, 1_i64 << 62));
        for x in [rat_low / 2.0, rat_low * eps, rat_high] {
            no_value(&best_rational(s(x), 32));
            no_value(&rational_within(s(x), T::from_f64(rat_low)));
        }
        assert_eq!(best_rational(s(rat_low), 1 << 30).unwrap(), (one, 1 << 30));
        let upper = T::from_f64(rat_high).to_f64();
        assert!(best_rational(s(upper * eps), 32).is_ok());
        assert!(cf_terms(s(cf_high * eps), &mut terms).is_ok());
    }
    invalid_float_inputs::<T>();
}
fn invalid_float_inputs<T: Float>() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        bad_in(&cf_terms(T::from_f64(bad), &mut [0; 4]), "x");
        bad_in(&best_rational(T::from_f64(bad), 1), "x");
        bad_in(&rational_within(T::from_f64(bad), T::ONE), "x");
    }
    for zero in [0.0, -0.0] {
        assert_eq!(best_rational(T::from_f64(zero), 1).unwrap(), (0, 1));
        assert_eq!(rational_within(T::from_f64(zero), T::ONE).unwrap(), (0, 1));
    }
    for den in [0, (1 << 31) + 1, u32::MAX] {
        bad_in(&best_rational(T::ONE, den), "max_den");
    }
}
#[test]
fn range_end_matrix_both_precisions() {
    range_ends::<f64>();
    range_ends::<f32>();
}
/// Oracle rows `(index into Constant::ALL, component, value)` of one fixture file.
fn constant_rows<'a>(text: &'a str, function: &str) -> Vec<(usize, usize, &'a str)> {
    text.lines()
        .map(|r| r.split('\t').collect::<Vec<_>>())
        .filter(|f| f.first() == Some(&function))
        .map(|f| (f[2].parse().unwrap(), f[3].parse().unwrap(), f[5]))
        .collect()
}
#[test]
fn constants_hi_lo_agree_with_60_digit_reference() {
    // The fixture rows are mpmath at 60 digits rounded to f64 (hi, lo) and to f32 (route O).
    let dd = constant_rows(include_str!("fixtures/cases.tsv"), "constant_dd");
    let single = constant_rows(include_str!("fixtures/cases_f32.tsv"), "constant");
    let double = constant_rows(include_str!("fixtures/cases.tsv"), "constant");
    assert_eq!((dd.len(), single.len(), double.len()), (24, 12, 12));
    for (n, c) in Constant::ALL.into_iter().enumerate() {
        let find = |rows: &[(usize, usize, &str)], k: usize| {
            rows.iter()
                .find(|r| r.0 == n && r.1 == k)
                .unwrap_or_else(|| panic!("{c:?}: no reference component {k}"))
                .2
                .parse::<f64>()
                .unwrap()
        };
        let (ref_hi, ref_lo) = (find(&dd, 0), find(&dd, 1));
        let (hi, lo) = constant_dd(c);
        assert_eq!(hi.to_bits(), ref_hi.to_bits(), "{c:?} hi");
        assert_eq!(lo.to_bits(), ref_lo.to_bits(), "{c:?} lo");
        // Stated bound: hi + lo is a normalised pair, |lo| <= ulp(hi) / 2.
        assert!(
            lo.abs() <= hi.abs() * f64::EPSILON / 2.0,
            "{c:?} pair not normalised"
        );
        assert_eq!(
            constant::<f64>(c).to_bits(),
            find(&double, 0).to_bits(),
            "{c:?} f64"
        );
        assert_eq!(constant::<f64>(c).to_bits(), hi.to_bits(), "{c:?} f64 = hi");
        let s = constant::<f32>(c);
        assert_eq!(
            s.to_bits(),
            (single
                .iter()
                .find(|r| r.0 == n)
                .unwrap()
                .2
                .parse::<f32>()
                .unwrap())
            .to_bits(),
            "{c:?} f32"
        );
        // Stated bound: f32 is the correctly rounded reference, |s - (hi + lo)| <= ulp_f32 / 2.
        let err = (f64::from(s) - hi) - lo;
        assert!(
            err.abs() <= hi.abs() * f64::from(f32::EPSILON) / 2.0,
            "{c:?} f32 error {err:e}"
        );
    }
}
/// Route S: column X of the relation rows is `mpmath.pslq` at 60 digits (`tools/sverif/fresh_points.py`).
fn relations_match_mpmath_pslq<T: Float>(precision: &str) -> usize {
    let mut n = 0;
    for f in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .map(|r| r.split('\t').collect::<Vec<_>>())
        .filter(|f| f[0] == precision && ["find_poly", "identify_linear"].contains(&f[1]))
    {
        let want: Vec<i64> = f[12].split(',').map(|v| v.parse().unwrap()).collect();
        let x = T::from_f64(f[2].parse().unwrap());
        let mut rel = vec![0; 2];
        if f[1] == "find_poly" {
            find_poly(x, 1000, 1000, &mut rel).unwrap();
        } else {
            let b = T::from_f64(f[3].parse().unwrap());
            identify_linear(x, &[b], 1000, 1000, &mut rel).unwrap();
        }
        assert_eq!(
            rel, want,
            "{precision} {} {}: crate vs mpmath.pslq",
            f[1], f[2]
        );
        n += 1;
    }
    n
}
#[test]
fn find_poly_identify_linear_agree_with_mpmath_pslq() {
    assert_eq!(relations_match_mpmath_pslq::<f64>("f64"), 6);
    assert_eq!(relations_match_mpmath_pslq::<f32>("f32"), 6);
}
/// D3.6 and D3.15: rational parameter bounds and `pade_eval` poles, both precisions.
fn parameter_bounds_and_poles<T: Float>() {
    let (low, high) = (2.0_f64.powi(-30), 2.0_f64.powi(30));
    let (down, up) = (1.0 - T::EPSILON.to_f64(), 1.0 + T::EPSILON.to_f64());
    let x = T::from_f64(1.5);
    // max_den 1 and 2^31 are the inclusive ends of 1..=2^31.
    assert_eq!(best_rational(x, 1).unwrap().1, 1);
    assert!(best_rational(x, 1 << 31).is_ok());
    // tol 2^-30 and 2^30 are inclusive; the adjacent outside values are rejected.
    for tol in [low, high] {
        assert!(rational_within(x, T::from_f64(tol)).is_ok());
    }
    for tol in [low * down, high * up, f64::NAN, f64::INFINITY] {
        bad_in(&rational_within(x, T::from_f64(tol)), "tol");
    }
    // Den 1 - x (either coefficient order) vanishes exactly at x = 1.
    let (num, den) = ([T::ONE], [T::ONE, T::from_f64(-1.0)]);
    no_value(&pade_eval(&num, &den, T::ONE));
    // Adjacent point 1 - ulp/2: 1 - x is exact, so |1 / (1 - x)| is 1 / gap.
    let below = T::from_f64(1.0 - T::EPSILON.to_f64() / 2.0);
    let gap = 1.0 - below.to_f64();
    let value = pade_eval(&num, &den, below).unwrap().to_f64().abs();
    let bound = 4.0 * T::EPSILON.to_f64() / gap;
    assert!((value - 1.0 / gap).abs() <= bound, "{value}");
    // A pole-free evaluation that overflows is NoValue.
    let big = T::from_f64(if T::EPSILON.to_f64() < 1e-10 {
        f64::MAX
    } else {
        3.0e38
    });
    no_value(&pade_eval(&[big], &den, T::from_f64(0.5)));
}
#[test]
fn parameter_bounds_and_poles_both_precisions() {
    parameter_bounds_and_poles::<f64>();
    parameter_bounds_and_poles::<f32>();
}
#[test]
fn fresh_points_record_the_pinned_oracle() {
    let header = include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .next()
        .unwrap();
    assert!(header.starts_with("# generator: tools/sverif/fresh_points.py "));
    for pin in ["mpmath 1.4.1", "numpy 2.5.5", "scipy 1.18.1"] {
        assert!(
            header.contains(pin),
            "fresh_points.tsv header lacks {pin}: {header}"
        );
    }
}
/// D3.1 and D3.2 (F2): the documented outcome of one float input position.
#[derive(Clone, Copy, Debug)]
enum Want {
    /// `InvalidInput` with this argument name.
    Invalid(&'static str),
    /// `NoValue`.
    NoValue,
    /// `Ok` with finite outputs only.
    Finite,
    /// `Ok` with finite outputs only, or `NoValue`.
    FiniteOrNoValue,
}
/// The special values: zero of both signs, a negative finite value, `NaN`, both infinities,
/// the smallest subnormal and the largest finite value.
fn specials<T: Float>() -> [(&'static str, T); 8] {
    let minus_one = T::ZERO - T::ONE;
    let inf = T::MAX * T::TWO;
    let tiny = T::MIN_POSITIVE * T::EPSILON;
    assert!(tiny > T::ZERO && tiny * T::HALF == T::ZERO, "subnormal");
    assert!(!inf.is_finite() && !inf.is_nan(), "infinity");
    [
        ("+0", T::ZERO),
        ("-0", T::ZERO.copysign(minus_one)),
        ("-1.5", T::from_f64(-1.5)),
        ("NaN", T::NAN),
        ("+inf", inf),
        ("-inf", T::ZERO - inf),
        ("min_subnormal", tiny),
        ("MAX", T::MAX),
    ]
}
/// Runs `f`, fails with `ctx` on a panic, and checks the result against `want`.
fn run(ctx: &str, want: Want, f: impl FnOnce() -> Result<Vec<f64>, Error>) -> usize {
    let r = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f))
        .unwrap_or_else(|_| panic!("{ctx}: panicked"));
    let ok = match (&r, want) {
        (Err(Error::InvalidInput { name, .. }), Want::Invalid(n)) => *name == n,
        (Err(Error::NoValue { .. }), Want::NoValue | Want::FiniteOrNoValue) => true,
        (Ok(v), Want::Finite | Want::FiniteOrNoValue) => v.iter().all(|x| x.is_finite()),
        _ => false,
    };
    assert!(ok, "{ctx}: want {want:?}, got {r:?}");
    1
}
/// `FiniteOrNoValue` when `ok`, otherwise `InvalidInput` with the argument `name`.
fn some_or(ok: bool, name: &'static str) -> Want {
    if ok {
        Want::FiniteOrNoValue
    } else {
        Want::Invalid(name)
    }
}
fn to_f64s<T: Float>(v: &[T]) -> Vec<f64> {
    v.iter().map(|x| x.to_f64()).collect()
}
/// The scalar positions: `x` of `cf_terms`, `best_rational`, `rational_within`, `find_poly`
/// and `identify_linear`, `tol` of `rational_within` and `basis` of `identify_linear`.
fn scalar_positions<T: Float>(ctx: &str, v: T) -> usize {
    let fin = v.is_finite();
    // 0 and -1.5 are inside 2^-62 <= |x| < 2^62 and 2^-30 <= |x| < 2^30; the subnormal and
    // MAX are outside both ranges.
    let exact = v == T::ZERO || v == T::from_f64(-1.5);
    let range = match (fin, exact) {
        (false, _) => Want::Invalid("x"),
        (true, true) => Want::Finite,
        (true, false) => Want::NoValue,
    };
    let relation = some_or(fin, "x");
    let basis = some_or(fin, "basis");
    let ints = |_: &[i64]| Vec::new();
    let mut n = run(&format!("{ctx} cf_terms x"), range, || {
        cf_terms(v, &mut [0; 8]).map(|_| Vec::new())
    });
    n += run(&format!("{ctx} best_rational x"), range, || {
        best_rational(v, 1000).map(|_| Vec::new())
    });
    n += run(&format!("{ctx} rational_within x"), range, || {
        rational_within(v, T::from_f64(2.0_f64.powi(-20))).map(|_| Vec::new())
    });
    // Every special value is outside [2^-30, 2^30] or not finite.
    n += run(
        &format!("{ctx} rational_within tol"),
        Want::Invalid("tol"),
        || rational_within(T::from_f64(0.75), v).map(|_| Vec::new()),
    );
    let mut rel = [0_i64; 3];
    // find_poly documents InvalidInput "x" when a power of x overflows (MAX squared).
    let poly = some_or((v * v).is_finite(), "x");
    n += run(&format!("{ctx} find_poly x"), poly, || {
        find_poly(v, 1000, 1000, &mut rel).map(|()| ints(&rel))
    });
    n += run(&format!("{ctx} identify_linear x"), relation, || {
        identify_linear(v, &[T::ONE, T::PI], 1000, 1000, &mut rel).map(|()| ints(&rel))
    });
    for at in 0..2 {
        let mut b = [T::ONE, T::PI];
        b[at] = v;
        n += run(&format!("{ctx} identify_linear basis[{at}]"), basis, || {
            identify_linear(T::HALF, &b, 1000, 1000, &mut rel).map(|()| ints(&rel))
        });
    }
    n
}
/// The slice positions: `c` of `pade`, `num`, `den` and `x` of `pade_eval`, `x` of `pslq`.
fn slice_positions<T: Float>(ctx: &str, v: T) -> usize {
    let fin = v.is_finite();
    let some = |name| some_or(fin, name);
    let mut n = 0;
    for at in 0..3 {
        let mut c = [T::ONE, T::ONE, T::HALF];
        c[at] = v;
        n += run(&format!("{ctx} pade c[{at}]"), some("c"), || {
            let (mut num, mut den, mut work) = ([T::ZERO; 2], [T::ZERO; 2], [T::ZERO; 64]);
            pade(&c, &mut num, &mut den, &mut work).map(|()| to_f64s(&[num, den].concat()))
        });
        let mut x = [T::ONE, T::TWO, T::from_f64(3.0)];
        x[at] = v;
        n += run(&format!("{ctx} pslq x[{at}]"), some("x"), || {
            pslq(&x, 1000, 1000, &mut [0; 3]).map(|_| Vec::new())
        });
    }
    for at in 0..5 {
        let quarter = T::HALF * T::HALF;
        let mut a = [T::ONE, T::HALF, T::ONE, T::ZERO - T::HALF, quarter];
        a[at] = v;
        let name = ["num", "num", "den", "den", "x"][at];
        n += run(&format!("{ctx} pade_eval {name}[{at}]"), some(name), || {
            pade_eval(&a[0..2], &a[2..4], a[4]).map(|y| vec![y.to_f64()])
        });
    }
    n
}
/// The `f` positions of `series_exp`, `series_log` and `series_reciprocal`.
fn series_positions<T: Float>(ctx: &str, v: T) -> usize {
    let fin = v.is_finite();
    let mut n = 0;
    for at in 0..3 {
        let mut f = [T::ONE, T::HALF, T::HALF * T::HALF];
        f[at] = v;
        let mut out = [T::ZERO; 3];
        let base = some_or(fin, "f");
        // A zero constant (reciprocal) and a nonpositive constant (log) are InvalidInput "f".
        let recip = some_or(fin && !(at == 0 && v == T::ZERO), "f");
        let log = some_or(fin && !(at == 0 && v <= T::ZERO), "f");
        n += run(&format!("{ctx} series_exp f[{at}]"), base, || {
            p::series_exp(&f, &mut out).map(|()| to_f64s(&out))
        });
        n += run(&format!("{ctx} series_log f[{at}]"), log, || {
            p::series_log(&f, &mut out).map(|()| to_f64s(&out))
        });
        n += run(&format!("{ctx} series_reciprocal f[{at}]"), recip, || {
            p::series_reciprocal(&f, &mut out).map(|()| to_f64s(&out))
        });
    }
    n
}
fn float_position_matrix<T: Float>(prec: &str) -> usize {
    specials::<T>()
        .iter()
        .map(|&(label, v)| {
            let ctx = format!("{prec} {label}");
            scalar_positions(&ctx, v) + slice_positions(&ctx, v) + series_positions(&ctx, v)
        })
        .sum()
}
#[test]
fn float_position_matrix_both_precisions() {
    // 8 scalar + 11 slice + 9 series positions, 8 special values each.
    assert_eq!(float_position_matrix::<f64>("f64"), 28 * 8);
    assert_eq!(float_position_matrix::<f32>("f32"), 28 * 8);
}
/// D3.2: paired inputs where the f32 intermediate `x * x` overflows and f64 resolves.
#[test]
fn f32_overflow_pairs_resolve_in_f64() {
    let x = 1.0e20_f64;
    let xf = 1.0e20_f32;
    assert!(xf.is_finite() && (xf * xf).is_infinite());
    // pade_eval of x^2 / 1: Horner forms x * x.
    no_value(&pade_eval(&[0.0_f32, 0.0, 1.0], &[1.0], xf));
    let y = pade_eval(&[0.0, 0.0, 1.0], &[1.0], x).unwrap();
    assert!((y - x * x).abs() <= 4.0 * f64::EPSILON * x * x, "{y}");
    // series_reciprocal of 1 + x t: the coefficients are (-x)^k, so the t^2 term is x * x.
    no_value(&p::series_reciprocal(&[1.0_f32, xf, 0.0], &mut [0.0; 3]));
    let mut out = [0.0_f64; 3];
    p::series_reciprocal(&[1.0, x, 0.0], &mut out).unwrap();
    assert_eq!(out[0], 1.0);
    assert_eq!(out[1], -x);
    let tol = 4.0 * f64::EPSILON * x * x;
    assert!((out[2] - x * x).abs() <= tol, "{out:?}");
}
