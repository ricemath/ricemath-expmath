//! Padé rows: the five public functions in both precisions, computed by the Rust library.
//! Row: `Pade`, name, each input, result. A float is its bits in hexadecimal (16 digits for
//! `f64`, 8 for `f32`), an integer is decimal, a list joins its items with `,`, and an error is
//! `InvalidInput:NAME:REASON` or `NoValue:REASON`. The inputs are in this source only.
use ricemath_expmath::pade::{series_exp, series_log, series_reciprocal};
use ricemath_expmath::{Error, pade, pade_eval};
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

macro_rules! precision {
    ($emit:ident, $t:ty, $suffix:expr, $hex:expr, $conv:expr, $big:expr, $tiny:expr) => {
        mod $emit {
            use super::*;
            pub(super) fn emit(out: &mut impl Write) -> io::Result<()> {
                rows_pade(out)?;
                rows_eval(out)?;
                rows_series(out)
            }
            fn rows_pade(out: &mut impl Write) -> io::Result<()> {
                let hex = $hex;
                let conv: fn(f64) -> $t = $conv;
                let list = |v: &[$t]| v.iter().map(|&x| hex(x)).collect::<Vec<_>>().join(",");
                let v = |xs: &[f64]| -> Vec<$t> { xs.iter().map(|&x| conv(x)).collect() };
                let (big, tiny): ($t, $t) = ($big, $tiny);
                let nan = <$t>::NAN;
                // pade: c, num length, den length, work length.
                let pade_cases: Vec<(Vec<$t>, usize, usize, usize)> = vec![
                    (v(&[1.0, 1.0, 0.5]), 2, 2, 2),
                    (v(&[1.0, 1.0, 0.5, 1.0 / 6.0, 1.0 / 24.0]), 3, 3, 6),
                    (v(&[1.0, 2.0, 3.0, 4.0]), 3, 1, 0),
                    (v(&[1.0, 2.0, 1.0, 3.0, 5.0, 9.0]), 2, 3, 7),
                    (v(&[0.0, 0.0, 0.0]), 2, 2, 2),
                    (vec![], 0, 0, 0),
                    (vec![1.0], 0, 2, 2),
                    (vec![1.0], 2, 0, 2),
                    (v(&[1.0]), 2, 2, 2),
                    (vec![1.0, nan, 1.0], 2, 2, 2),
                    (v(&[1.0, 1.0, 1.0]), 2, 2, 1),
                    (vec![tiny, big], 1, 2, 2),
                ];
                for (c, nl, dl, wl) in pade_cases {
                    let (mut num, mut den, mut work) = (
                        vec![<$t>::default(); nl],
                        vec![<$t>::default(); dl],
                        vec![<$t>::default(); wl],
                    );
                    let result = match pade(&c, &mut num, &mut den, &mut work) {
                        Ok(()) => format!("{},{}", list(&num), list(&den)),
                        Err(e) => error_text(e),
                    };
                    writeln!(
                        out,
                        "Pade\tpade{}\t{}\t{nl}\t{dl}\t{wl}\t{result}",
                        $suffix,
                        list(&c)
                    )?;
                }
                Ok(())
            }
            fn rows_eval(out: &mut impl Write) -> io::Result<()> {
                let hex = $hex;
                let conv: fn(f64) -> $t = $conv;
                let list = |v: &[$t]| v.iter().map(|&x| hex(x)).collect::<Vec<_>>().join(",");
                let v = |xs: &[f64]| -> Vec<$t> { xs.iter().map(|&x| conv(x)).collect() };
                let (big, tiny): ($t, $t) = ($big, $tiny);
                let nan = <$t>::NAN;
                // pade_eval: num, den, x.
                let eval_cases: Vec<(Vec<$t>, Vec<$t>, $t)> = vec![
                    (v(&[1.0, 0.5]), v(&[1.0, -0.5]), 0.5),
                    (v(&[1.0, 2.0, 3.0]), v(&[1.0, 0.25]), -2.0),
                    (v(&[0.0]), v(&[1.0]), 7.0),
                    (vec![], vec![], 1.0),
                    (vec![nan], vec![], 1.0),
                    (v(&[1.0]), vec![], 1.0),
                    (v(&[1.0]), vec![nan], 1.0),
                    (v(&[1.0]), v(&[1.0]), nan),
                    (v(&[1.0, 0.0]), v(&[1.0, -1.0]), 1.0),
                    (vec![big], vec![tiny], 1.0),
                ];
                for (num, den, x) in eval_cases {
                    let result = match pade_eval(&num, &den, x) {
                        Ok(y) => hex(y),
                        Err(e) => error_text(e),
                    };
                    writeln!(
                        out,
                        "Pade\tpade_eval{}\t{}\t{}\t{}\t{result}",
                        $suffix,
                        list(&num),
                        list(&den),
                        hex(x)
                    )?;
                }
                Ok(())
            }
            fn rows_series(out: &mut impl Write) -> io::Result<()> {
                let hex = $hex;
                let conv: fn(f64) -> $t = $conv;
                let list = |v: &[$t]| v.iter().map(|&x| hex(x)).collect::<Vec<_>>().join(",");
                let v = |xs: &[f64]| -> Vec<$t> { xs.iter().map(|&x| conv(x)).collect() };
                let (big, tiny): ($t, $t) = ($big, $tiny);
                let nan = <$t>::NAN;
                // series: f, output length; method 0 reciprocal, 1 exp, 2 log.
                let series_cases: Vec<(usize, Vec<$t>, usize)> = vec![
                    (0, v(&[1.0, -1.0, 0.0]), 3),
                    (0, v(&[2.0, 1.0, 0.5, 0.25]), 4),
                    (0, v(&[1.0]), 1),
                    (0, v(&[1.0]), 0),
                    (0, vec![1.0; 33], 33),
                    (0, v(&[1.0]), 2),
                    (0, vec![1.0, nan], 2),
                    (0, v(&[0.0, 1.0]), 2),
                    (0, vec![tiny, 1.0], 2),
                    (1, v(&[0.0, 1.0, 0.0]), 3),
                    (1, v(&[0.0, 1.0, 0.5, 0.25]), 4),
                    (1, v(&[1.0, 1.0, 0.0]), 3),
                    (1, vec![1.0, nan], 2),
                    (1, vec![big, 1.0], 2),
                    (2, v(&[1.0, 1.0, 0.0]), 3),
                    (2, v(&[1.0, 0.5, 0.25, 0.125]), 4),
                    (2, v(&[2.0, 1.0, 0.0]), 3),
                    (2, v(&[0.0, 1.0]), 2),
                    (2, v(&[-1.0, 1.0]), 2),
                    (2, vec![], 1),
                ];
                for (method, f, n) in series_cases {
                    let mut o = vec![<$t>::default(); n];
                    let (name, r) = match method {
                        0 => ("series_reciprocal", series_reciprocal(&f, &mut o)),
                        1 => ("series_exp", series_exp(&f, &mut o)),
                        _ => ("series_log", series_log(&f, &mut o)),
                    };
                    let result = match r {
                        Ok(()) => list(&o),
                        Err(e) => error_text(e),
                    };
                    writeln!(out, "Pade\t{name}{}\t{}\t{n}\t{result}", $suffix, list(&f))?;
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
    |x| x,
    1.0e300,
    1.0e-300
);
precision!(
    emit_f32,
    f32,
    "_f32",
    |x: f32| format!("{:08x}", x.to_bits()),
    narrow,
    1.0e30,
    1.0e-30
);

pub(crate) fn emit(out: &mut impl Write) -> io::Result<()> {
    emit_f64::emit(out)?;
    emit_f32::emit(out)
}
