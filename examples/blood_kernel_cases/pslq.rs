//! PSLQ rows: `pslq` in both precisions, computed by the Rust library. Row: `Pslq`, name, the
//! inputs `x` (a float as its bits in hexadecimal, 16 digits for `f64`, 8 for `f32`; a list joins
//! its items with `,`), `max_coeff`, `max_iter` and the length of `rel` (decimal), then the result
//! `ITERATIONS;REL` or an error as `InvalidInput:NAME:REASON` or `NoValue:REASON`.
//! The inputs are in this source only.
use ricemath_expmath::{Error, pslq};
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

/// One case: the inputs, `max_coeff`, `max_iter` and the length of `rel` (`None`: as `x`).
type Case = (Vec<f64>, i64, u32, Option<usize>);

fn cases() -> Vec<Case> {
    let phi = f64::midpoint(1.0, 5.0_f64.sqrt());
    let (l2, l3, l5) = (2.0_f64.ln(), 3.0_f64.ln(), 5.0_f64.ln());
    vec![
        // Relations found (the example of the documentation, unit vectors, small lists).
        (vec![l2, l3, 6.0_f64.ln()], 100, 1000, None),
        (
            vec![l2, l3, l5, 6.0_f64.ln(), 10.0_f64.ln()],
            100,
            1000,
            None,
        ),
        (vec![l2, 4.0_f64.ln()], 100, 1000, None),
        (vec![1.0, 2.0], 10, 100, None),
        (vec![phi * phi, phi, 1.0], 100, 1000, None),
        (
            vec![1.0, 2.0_f64.sqrt(), 3.0_f64.sqrt(), 6.0_f64.sqrt()],
            100,
            1000,
            None,
        ),
        (
            vec![
                l2,
                l3,
                l5,
                6.0_f64.ln(),
                10.0_f64.ln(),
                15.0_f64.ln(),
                30.0_f64.ln(),
                12.0_f64.ln(),
            ],
            100,
            1000,
            None,
        ),
        (vec![-l2, l3, 6.0_f64.ln()], 100, 1000, None),
        // Zero entries: the unit vector of the first zero, also with max_iter 0.
        (vec![0.0, 1.0, 2.0], 100, 0, None),
        (vec![1.0, -0.0, 0.0], 100, 1000, None),
        (vec![core::f64::consts::PI, 0.0], 1, 0, None),
        // No relation: bounds, exhausted iterations, max_iter 0.
        (
            vec![core::f64::consts::PI, core::f64::consts::E, 1.0],
            5,
            1000,
            None,
        ),
        (
            vec![core::f64::consts::PI, core::f64::consts::E],
            100,
            1000,
            None,
        ),
        (vec![l2, l3, 6.0_f64.ln()], 100, 1, None),
        (vec![l2, l3, 6.0_f64.ln()], 100, 0, None),
        (vec![1.0, 2.0], 1, 100, None),
        (vec![1.0, 1.0e-300], i64::MAX, 100, None),
        (vec![1.0e300, 1.0e300], 100, 100, None),
        (vec![1.0e-200, 2.0e-200], 100, 100, None),
        // Errors, in the order of the checks.
        (vec![], 100, 100, Some(0)),
        (vec![1.0], 100, 100, None),
        (vec![1.0; 9], 100, 100, None),
        (vec![1.0, f64::NAN], 100, 100, None),
        (vec![1.0, f64::INFINITY], 100, 100, None),
        (vec![f64::NEG_INFINITY, 1.0], 100, 100, None),
        (vec![1.0, 2.0], 100, 100, Some(3)),
        (vec![1.0, 2.0], 100, 100, Some(1)),
        (vec![1.0, 2.0], 0, 100, None),
        (vec![1.0, 2.0], -5, 100, None),
        (vec![1.0], 0, 100, Some(5)),
        (vec![1.0, 2.0], 0, 100, Some(5)),
        (vec![1.0, f64::NAN], 0, 100, Some(5)),
    ]
}

macro_rules! precision {
    ($emit:ident, $t:ty, $suffix:expr, $hex:expr, $conv:expr) => {
        mod $emit {
            use super::*;
            pub(super) fn emit(out: &mut impl Write) -> io::Result<()> {
                let hex = $hex;
                let conv: fn(f64) -> $t = $conv;
                for (x64, max_coeff, max_iter, rel_len) in cases() {
                    let x: Vec<$t> = x64.iter().map(|&v| conv(v)).collect();
                    let n = rel_len.unwrap_or(x.len());
                    let mut rel = vec![0_i64; n];
                    let result = match pslq::<$t>(&x, max_coeff, max_iter, &mut rel) {
                        Ok(it) => format!("{it};{}", ints(&rel)),
                        Err(e) => error_text(e),
                    };
                    let list = x.iter().map(|&v| hex(v)).collect::<Vec<_>>().join(",");
                    writeln!(
                        out,
                        "Pslq\tpslq{}\t{list}\t{max_coeff}\t{max_iter}\t{n}\t{result}",
                        $suffix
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

pub(crate) fn emit(out: &mut impl Write) -> io::Result<()> {
    emit_f64::emit(out)?;
    emit_f32::emit(out)
}
