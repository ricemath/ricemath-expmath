//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.
//!
//! not here: error_kind: a function of the C header only, it has no Rust call
//! not here: error_kind_name: a function of the C header only, it has no Rust call
//! not here: version: a function of the C header only, it has no Rust call
//! not here: batch_kernel: it takes no argument and gives the name of the kernel, a text that depends on the build
//! not here: force_scalar_kernel: a switch of the SIMD kernel, it has no number to pin

use core::fmt::Debug;
use ricemath_expmath::lll::{
    hermite_normal_form, integer_kernel, smith_normal_form, solve_integer,
};
use ricemath_expmath::pade::{series_exp, series_log, series_reciprocal};
use ricemath_expmath::quadratic::{
    pell_general, pell_general_next, pell_negative, pell_nth, quadratic_cf,
};
use ricemath_expmath::rational::{farey_neighbors, simplest_between};
use ricemath_expmath::*;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

fn float_calls() -> Vec<(&'static str, String)> {
    pins! {
        constant::<f64>(Constant::Pi);
        constant::<f32>(Constant::EulerGamma);
        constant_dd(Constant::Zeta3);
        constant_dd(Constant::Glaisher);
        with(&[0_i64; 12], |t| cf_terms(0.718_281_828_459_045_2_f64, t));
        with(&[0_i64; 8], |t| cf_terms(-2.718_281_8_f32, t));
        with(&[0_i64; 12], |t| cf_terms(1.234_567_891_011_f64, t));
        with(&[0_i64; 5], |p| convergents(&[3, 7, 15, 1, 292], p, &mut [0_i64; 5]));
        cf_value::<f64>(&[3, 7, 15, 1, 292]);
        cf_value::<f32>(&[0, 1, 5, 2, 8]);
        best_rational(0.318_309_886_183_790_7_f64, 1000);
        best_rational(2.236_068_f32, 500);
        rational_within(1.414_213_562_373_095_1_f64, 1.0e-6);
        rational_within(0.577_215_66_f32, 1.0e-4);
        pade_eval::<f64>(&[1.0, 0.5, 0.083_333_333_333_333_33], &[1.0, -0.5, 0.083_333_333_333_333_33], 0.731_4);
        pade_eval::<f32>(&[1.0, 0.5], &[1.0, -0.25], 0.37);
        with(&[0.0; 3], |o| series_reciprocal::<f64>(&[1.3, -0.7, 0.2], o));
        with(&[0.0; 4], |o| series_exp::<f64>(&[0.0, 0.6, -0.3, 0.1], o));
        with(&[0.0; 4], |o| series_log::<f64>(&[1.0, 0.4, -0.15, 0.07], o));
        with(&[0.0; 3], |o| series_reciprocal::<f32>(&[1.3, -0.7, 0.2], o));
        with(&[0.0; 3], |o| series_exp::<f32>(&[0.0, 0.6, -0.3], o));
        with(&[0.0; 3], |o| series_log::<f32>(&[1.0, 0.4, -0.15], o));
        with(&[0_i64; 4], |c| find_poly(1.414_213_562_373_095_1_f64, 100, 200, c));
        with(&[0_i64; 3], |c| find_poly(1.618_033_988_749_895_f64, 100, 200, c));
        with(&[0_i64; 3], |c| find_poly(2.236_068_f32, 100, 200, c));
        with(&[0_i64; 3], |c| identify_linear(5.859_874_482_048_838_f64, &[core::f64::consts::PI, core::f64::consts::E], 100, 200, c));
        with(&[0_i64; 3], |c| identify_linear(4.5_f32, &[1.5, 0.25], 100, 200, c));
        with(&[0_i64; 3], |c| pslq(&[1.0_f64, core::f64::consts::SQRT_2, 5.828_427_124_746_19], 1000, 500, c));
        with(&[0_i64; 3], |c| pslq(&[1.0_f32, 1.618_034, 2.618_034], 1000, 500, c));
    }
    .to_vec()
}

fn pade_calls() -> Vec<(&'static str, String)> {
    let c64 = [
        1.0,
        1.0,
        0.5,
        0.166_666_666_666_666_66,
        0.041_666_666_666_666_664,
    ];
    let c32 = [1.0_f32, 1.0, 0.5, 0.166_666_67, 0.041_666_668];
    let pade64 = |c: &[f64]| {
        let (mut num, mut den, mut work) = ([0.0; 3], [0.0; 3], [0.0; 9]);
        let r = pade(c, &mut num, &mut den, &mut work);
        (r, num, den)
    };
    let pade32 = |c: &[f32]| {
        let (mut num, mut den, mut work) = ([0.0; 3], [0.0; 3], [0.0; 9]);
        let r = pade(c, &mut num, &mut den, &mut work);
        (r, num, den)
    };
    pins! {
        pade64(&c64);
        pade32(&c32);
        pade64(&c64[..3]);
    }
    .to_vec()
}

fn integer_calls() -> Vec<(&'static str, String)> {
    let m = [4_i64, 7, 2, 9, 3, 5];
    pins! {
        with(&[4_i64, 7, 1, 9, 10, 1], |b| lll_reduce(b, 3));
        with(&[1_i64, 0, 0, 0, 1, 0, 0, 0, 1], |b| lll_reduce(b, 3));
        with(&m, |a| hermite_normal_form(a, 3));
        with(&[2_i64, 4, 4, -6, 6, 12, 10, -4, 16], |a| hermite_normal_form(a, 3));
        with(&[0_i64; 2], |d| smith_normal_form(&mut m.clone(), 3, d));
        with(&[0_i64; 3], |d| smith_normal_form(&mut [2, 4, 4, -6, 6, 12, 10, -4, 16], 3, d));
        with(&[0_i64; 9], |k| integer_kernel(&[2, 4, 6, 1, 3, 5], 3, k));
        with(&[0_i64; 3], |x| solve_integer(&[2, 1, 1, 3], 2, &[7, 11], x));
        with(&[0_u64; 8], |t| sqrt_cf(61, t));
        with(&[0_u64; 8], |t| sqrt_cf(1_000_003, t));
        pell(61);
        pell(109);
        pell(1_000_003);
        pell_negative(13);
        pell_negative(61);
        pell_nth(7, 3);
        pell_nth(61, 2);
        with(&[(0_u64, 0_u64); 4], |o| pell_general(61, 3, o));
        pell_general_next(61, 1_766_319_049, 226_153_980);
        with(&[0_i64; 12], |t| quadratic_cf(3, 4, 17, t));
        with(&[0_i64; 12], |t| quadratic_cf(-7, 3, 94, t));
        farey_neighbors(2, 5, 10);
        farey_neighbors(355, 113, 1000);
        simplest_between(3, 10, 1, 3);
        simplest_between(314, 100, 3_142, 1_000);
    }
    .to_vec()
}

fn batch_calls() -> Vec<(&'static str, String)> {
    let num = [1.0_f64, 0.5, 0.083_333_333_333_333_33];
    let den = [1.0_f64, -0.5, 0.083_333_333_333_333_33];
    let xs = [0.731_4, -1.27, 3.9, 0.013];
    let f1 = [1.3_f64, -0.7, 0.2];
    let f2 = [0.9_f64, 0.31, -0.11];
    let evaluate = || {
        let mut out = [Ok(0.0); 4];
        let r = pade_eval_batch(&num, &den, &xs, &mut out);
        (r, out)
    };
    let reciprocal = || {
        let (mut o1, mut o2) = ([0.0; 3], [0.0; 3]);
        let mut results = [Ok(()); 2];
        let r = series_reciprocal_batch(&[&f1, &f2], &mut [&mut o1, &mut o2], &mut results);
        (r, o1, o2, results)
    };
    pins! {
        evaluate();
        reciprocal();
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [float_calls(), pade_calls(), integer_calls(), batch_calls()].concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}
