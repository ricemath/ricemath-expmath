//! Continued-fraction rows: `cf_terms` and `cf_value` in both precisions, and `convergents`, computed
//! by the Rust library. Row: `Contfrac`, name, each input, result. A float is its bits in
//! hexadecimal (16 digits for `f64`, 8 for `f32`), an integer is decimal, a list joins its items
//! with `,`. The result of `cf_terms` is `N;COMPLETE;TERMS`, the result of `convergents` is
//! `P;Q` (two lists), and an error is `InvalidInput:NAME:REASON` or `NoValue:REASON`.
//! The inputs are in this source only.
use ricemath_expmath::{Error, cf_terms, cf_value, convergents};
use std::io::{self, Write};

fn narrow(x: f64) -> f32 {
    x.to_string().parse().unwrap_or(f32::NAN)
}

fn error_text(error: Error) -> String {
    match error {
        Error::InvalidInput { name, reason } => format!("InvalidInput:{name}:{reason}"),
        Error::NoValue { reason } => format!("NoValue:{reason}"),
        _ => String::from("other"),
    }
}

fn ints(v: &[i64]) -> String {
    v.iter().map(i64::to_string).collect::<Vec<_>>().join(",")
}

/// Term lists of `cf_value` and `convergents`, shared by both precisions.
fn term_lists() -> Vec<Vec<i64>> {
    vec![
        vec![3, 7, 16],
        vec![3, 7, 15, 1],
        vec![0, 2],
        vec![3, 4],
        vec![0],
        vec![-3, 2],
        vec![5],
        vec![9_007_199_254_740_993],
        vec![16_777_217],
        vec![1; 10],
        [vec![1], vec![2; 71]].concat(),
        vec![i64::MAX; 4],
        vec![],
        vec![1, 0],
        vec![1, -4],
    ]
}

macro_rules! precision {
    ($emit:ident, $t:ty, $suffix:expr, $hex:expr, $conv:expr) => {
        mod $emit {
            use super::*;
            pub(super) fn emit(out: &mut impl Write) -> io::Result<()> {
                let hex = $hex;
                let conv: fn(f64) -> $t = $conv;
                // cf_terms: x, number of term slots.
                let cases: Vec<(f64, usize)> = vec![
                    (core::f64::consts::PI, 4),
                    (core::f64::consts::PI, 30),
                    (2.75, 6),
                    (-2.75, 6),
                    (0.0, 2),
                    (-0.0, 1),
                    (0.1, 40),
                    (-4.0, 1),
                    (1.0 / 4.611_686_018_427_388e18, 3),
                    (4.611_686_018_427_388e18, 3),
                    (-4.611_686_018_427_388e18, 3),
                    (1.0e-30, 3),
                    (1.0e300, 3),
                    (f64::NAN, 3),
                    (f64::INFINITY, 3),
                    (1.0, 0),
                    (f64::NAN, 0),
                ];
                for (x, n) in cases {
                    let x = conv(x);
                    let mut t = vec![0_i64; n];
                    let result = match cf_terms(x, &mut t) {
                        Ok((used, complete)) => {
                            format!("{used};{complete};{}", ints(t.get(..used).unwrap_or(&[])))
                        }
                        Err(e) => error_text(e),
                    };
                    writeln!(
                        out,
                        "Contfrac\tcf_terms{}\t{}\t{n}\t{result}",
                        $suffix,
                        hex(x)
                    )?;
                }
                for terms in term_lists() {
                    let result = match cf_value::<$t>(&terms) {
                        Ok(v) => hex(v),
                        Err(e) => error_text(e),
                    };
                    writeln!(
                        out,
                        "Contfrac\tcf_value{}\t{}\t{result}",
                        $suffix,
                        ints(&terms)
                    )?;
                }
                Ok(())
            }
        }
    };
}

precision!(
    emit_f64,
    f64,
    "",
    |x: f64| format!("{:016x}", x.to_bits()),
    |x| x
);
precision!(
    emit_f32,
    f32,
    "_f32",
    |x: f32| format!("{:08x}", x.to_bits()),
    narrow
);

fn emit_convergents(out: &mut impl Write) -> io::Result<()> {
    // convergents: terms, length of p, length of q.
    let mut cases: Vec<(Vec<i64>, usize, usize)> = Vec::new();
    for terms in term_lists() {
        let n = terms.len();
        cases.push((terms, n, n));
    }
    cases.push((vec![1, 2, 3], 2, 3));
    cases.push((vec![1, 2, 3], 3, 2));
    cases.push((vec![1, 2, 3], 4, 3));
    cases.push((vec![i64::MAX, 2, 1], 3, 3));
    cases.push((vec![1, i64::MAX - 1], 2, 2));
    for (terms, pl, ql) in cases {
        let (mut p, mut q) = (vec![0_i64; pl], vec![0_i64; ql]);
        let result = match convergents(&terms, &mut p, &mut q) {
            Ok(()) => format!("{};{}", ints(&p), ints(&q)),
            Err(e) => error_text(e),
        };
        writeln!(
            out,
            "Contfrac\tconvergents\t{}\t{pl}\t{ql}\t{result}",
            ints(&terms)
        )?;
    }
    Ok(())
}

pub(crate) fn emit(out: &mut impl Write) -> io::Result<()> {
    emit_f64::emit(out)?;
    emit_f32::emit(out)?;
    emit_convergents(out)
}
