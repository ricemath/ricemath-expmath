//! Checks of the fixture files themselves: both files hold every function of the plan, each
//! value row has a bound, each error row has none, and the hard cases of `PLAN.md` have rows.

mod common;

use common::{Case, Out};
use ricemath_expmath::{Error, Float};

const PLAN: [&str; 15] = [
    "best_rational",
    "cf_terms",
    "cf_value",
    "constant",
    "constant_dd",
    "convergents",
    "find_poly",
    "identify_linear",
    "lll_reduce",
    "pade",
    "pade_eval",
    "pell",
    "pslq",
    "rational_within",
    "sqrt_cf",
];

/// The oracle values of the case of row `c` (and the stated error of an error row), as the
/// type `T` gives them.
fn oracle<T: Float>(all: &[Case], c: &Case) -> Result<Vec<Out>, Error> {
    if c.error != "-" {
        return Err(match c.error.strip_prefix("InvalidInput:") {
            Some(n) => Error::InvalidInput {
                name: Box::leak(n.to_string().into_boxed_str()),
                reason: "oracle",
            },
            None => Error::NoValue { reason: "oracle" },
        });
    }
    let rows: Vec<&Case> = all
        .iter()
        .filter(|r| r.function == c.function && r.label == c.label)
        .collect();
    let mut v = vec![Out::I(0); rows.iter().map(|r| r.index + 1).max().unwrap_or(0)];
    for r in rows {
        v[r.index] = match r.o.parse::<i128>() {
            Ok(i) => Out::I(i),
            // constant_dd is an f64 function: its rows are f64 values in both files.
            Err(_) if r.function == "constant_dd" => Out::F(r.o.parse().unwrap()),
            Err(_) => Out::F(T::from_f64(r.o.parse().unwrap()).to_f64()),
        };
    }
    Ok(v)
}

fn check<T: Float>() {
    let (name, cases) = common::cases::<T>().unwrap();
    let mut names: Vec<&str> = cases.iter().map(|c| c.function.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names, PLAN, "{name}");
    for c in &cases {
        if c.error == "-" {
            assert!(c.o != "-", "{name}: {c:?}");
        } else {
            assert_eq!(c.o, "-", "{name}: {c:?}");
            assert!(
                c.error == "NoValue" || c.error.starts_with("InvalidInput:"),
                "{name}: {c:?}"
            );
        }
    }
    // The hard cases: the ends of the exact ranges, an i64 overflow, ties, a singular Pade
    // system, PSLQ without a relation and with a zero entry, an LLL basis with 2^20 entries
    // and a dependent one, a relation that does not involve x.
    for (function, label) in [
        ("cf_terms", "tiny"),
        ("cf_terms", "lowest"),
        ("cf_terms", "below_range"),
        ("convergents", "fib_overflow"),
        ("best_rational", "tie_half"),
        ("rational_within", "tie_int"),
        ("sqrt_cf", "n18446744073709551615"),
        ("pell", "n4611686018427387905"),
        ("pell", "overflow991"),
        ("pade", "exp_6_6"),
        ("pade", "cos_1_1"),
        ("pslq", "none_pi_e"),
        ("pslq", "zero_entry"),
        ("lll_reduce", "random5_big"),
        ("lll_reduce", "dependent"),
        ("identify_linear", "not_in_x"),
    ] {
        assert!(
            cases
                .iter()
                .any(|c| c.function == function && c.label == label),
            "{name}: no rows of {function} {label}"
        );
    }
}

/// The oracle values themselves pass the replay of every function (rounded to the type for
/// the f32 file): the bounds hold the rounding of the result, and each label names one case.
#[test]
fn the_oracle_passes_every_row() {
    for function in PLAN {
        let (_, all) = common::cases::<f64>().unwrap();
        common::replay::<f64, _>(function, |c| oracle::<f64>(&all, c)).unwrap();
        let (_, all) = common::cases::<f32>().unwrap();
        common::replay::<f32, _>(function, |c| oracle::<f32>(&all, c)).unwrap();
    }
}

#[test]
fn both_files_hold_the_plan() {
    check::<f64>();
    check::<f32>();
}
