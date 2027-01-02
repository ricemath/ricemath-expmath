//! Identify rows: `find_poly` and `identify_linear` in both precisions, computed by the Rust
//! library. Row: `Identify`, name, `x` (a float as its bits in hexadecimal, 16 digits for `f64`,
//! 8 for `f32`), `basis` (a list joined with `,`, empty for `find_poly`), `max_coeff`, `max_iter`
//! and the length of `coeffs` (decimal), then the result `COEFFS` (joined with `,`) or an error
//! as `InvalidInput:NAME:REASON` or `NoValue:REASON`. The inputs are in this source only.
use ricemath_expmath::{Error, find_poly, identify_linear};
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

/// One polynomial case: `x`, `max_coeff`, `max_iter` and the length of `coeffs`.
type Poly = (f64, i64, u32, usize);
/// One linear case: `x`, `basis`, `max_coeff`, `max_iter` and the length of `coeffs`.
type Linear = (f64, Vec<f64>, i64, u32, usize);

fn poly_cases() -> Vec<Poly> {
    let phi = f64::midpoint(1.0, 5.0_f64.sqrt());
    vec![
        // Found (the example of the documentation, golden ratio, cube root, a rational).
        (core::f64::consts::SQRT_2, 100, 1000, 3),
        (phi, 100, 1000, 3),
        (2.0_f64.cbrt(), 100, 1000, 4),
        (0.5, 100, 1000, 2),
        (-1.5, 100, 1000, 2),
        (3.0_f64.sqrt() + 2.0_f64.sqrt(), 1000, 1000, 5),
        // Zero and no relation.
        (0.0, 100, 1000, 3),
        (core::f64::consts::PI, 10, 1000, 3),
        (core::f64::consts::SQRT_2, 100, 0, 3),
        (core::f64::consts::SQRT_2, 1, 1000, 3),
        // Errors, in the order of the checks.
        (f64::NAN, 0, 10, 1),
        (f64::INFINITY, 100, 10, 3),
        (1.0, 100, 10, 1),
        (1.0, 100, 10, 9),
        (1.0, 0, 10, 3),
        (1.0, -5, 10, 3),
        (1.0e200, 100, 10, 3),
    ]
}

fn linear_cases() -> Vec<Linear> {
    let pi = core::f64::consts::PI;
    let e = core::f64::consts::E;
    vec![
        // Found.
        (0.5 + 2.0 * pi, vec![1.0, pi], 100, 1000, 3),
        (3.0, vec![1.5], 100, 1000, 2),
        (pi + e, vec![pi, e], 100, 1000, 3),
        (2.0_f64.ln() * 3.0, vec![2.0_f64.ln()], 100, 1000, 2),
        (-pi / 2.0, vec![pi], 100, 1000, 2),
        // A relation without x, no relation, zero.
        (0.0, vec![1.0, 2.0], 100, 1000, 3),
        (pi, vec![e, 1.0], 5, 1000, 3),
        (pi, vec![1.0], 100, 0, 2),
        // Errors, in the order of the checks.
        (f64::NAN, vec![1.0], 0, 10, 2),
        (1.0, vec![], 0, 10, 1),
        (1.0, vec![1.0; 8], 0, 10, 9),
        (1.0, vec![f64::INFINITY], 0, 10, 2),
        (1.0, vec![1.0, f64::NAN], 0, 10, 3),
        (1.0, vec![1.0], 0, 10, 3),
        (1.0, vec![1.0], 0, 10, 2),
        (1.0, vec![1.0], -1, 10, 2),
    ]
}

macro_rules! precision {
    ($emit:ident, $t:ty, $suffix:expr, $hex:expr, $conv:expr) => {
        mod $emit {
            use super::*;
            pub(super) fn emit(out: &mut impl Write) -> io::Result<()> {
                let hex = $hex;
                let conv: fn(f64) -> $t = $conv;
                for (x64, max_coeff, max_iter, n) in poly_cases() {
                    let x: $t = conv(x64);
                    let mut coeffs = vec![0_i64; n];
                    let result = match find_poly::<$t>(x, max_coeff, max_iter, &mut coeffs) {
                        Ok(()) => ints(&coeffs),
                        Err(e) => error_text(e),
                    };
                    writeln!(
                        out,
                        "Identify\tfind_poly{}\t{}\t\t{max_coeff}\t{max_iter}\t{n}\t{result}",
                        $suffix,
                        hex(x)
                    )?;
                }
                for (x64, basis64, max_coeff, max_iter, n) in linear_cases() {
                    let x: $t = conv(x64);
                    let basis: Vec<$t> = basis64.iter().map(|&v| conv(v)).collect();
                    let mut coeffs = vec![0_i64; n];
                    let result = match identify_linear::<$t>(x, &basis, max_coeff, max_iter, &mut coeffs) {
                        Ok(()) => ints(&coeffs),
                        Err(e) => error_text(e),
                    };
                    let list = basis.iter().map(|&v| hex(v)).collect::<Vec<_>>().join(",");
                    writeln!(
                        out,
                        "Identify\tidentify_linear{}\t{}\t{list}\t{max_coeff}\t{max_iter}\t{n}\t{result}",
                        $suffix,
                        hex(x)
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
