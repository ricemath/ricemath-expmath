//! Rational rows: the public functions of `src/rational.rs` (`best_rational` and
//! `rational_within` in both precisions, `farey_neighbors`, `simplest_between`), computed by the
//! Rust library. Row: `Rational`, name, each input, result. A float is its bits in hexadecimal
//! (16 digits for `f64`, 8 for `f32`), an integer is decimal. A fraction result is `P:Q`; the
//! result of `farey_neighbors` is `P:Q,P:Q`; an error is `InvalidInput:NAME:REASON` or
//! `NoValue:REASON`. The inputs are in this source only.
use ricemath_expmath::Error;
use ricemath_expmath::rational::{
    best_rational, farey_neighbors, rational_within, simplest_between,
};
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

fn fraction(r: Result<(i64, u32), Error>) -> String {
    match r {
        Ok((p, q)) => format!("{p}:{q}"),
        Err(e) => error_text(e),
    }
}

/// Values of x: the fixture inputs, exact binary fractions and the range edges.
const XS: [f64; 19] = [
    core::f64::consts::PI,
    -core::f64::consts::PI,
    core::f64::consts::E,
    core::f64::consts::SQRT_2,
    2.75,
    -2.75,
    2.5,
    -2.5,
    1.5,
    0.375,
    0.1,
    0.3,
    1e-9,
    1e-10,
    1_000_000_000.5,
    1_073_741_824.0,
    0.0,
    f64::NAN,
    f64::INFINITY,
];

const DENS: [u32; 8] = [0, 1, 7, 100, 113, 1000, 2_147_483_648, 2_147_483_649];

const TOLS: [f64; 12] = [
    0.5,
    0.25,
    0.002,
    0.001,
    1e-6,
    1e-9,
    1_073_741_824.0,
    9.313_225_746_154_785e-10,
    1e-10,
    0.0,
    -0.1,
    f64::NAN,
];

macro_rules! precision {
    ($emit:ident, $t:ty, $suffix:expr, $hex:expr, $conv:expr) => {
        mod $emit {
            use super::*;
            pub(super) fn emit(out: &mut impl Write) -> io::Result<()> {
                let hex = $hex;
                let conv: fn(f64) -> $t = $conv;
                for x in XS {
                    let x = conv(x);
                    for den in DENS {
                        writeln!(
                            out,
                            "Rational\tbest_rational{}\t{}\t{den}\t{}",
                            $suffix,
                            hex(x),
                            fraction(best_rational(x, den))
                        )?;
                    }
                    for tol in TOLS {
                        let tol = conv(tol);
                        writeln!(
                            out,
                            "Rational\trational_within{}\t{}\t{}\t{}",
                            $suffix,
                            hex(x),
                            hex(tol),
                            fraction(rational_within(x, tol))
                        )?;
                    }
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

fn emit_farey(out: &mut impl Write) -> io::Result<()> {
    let cases: [(i64, u32, u32); 22] = [
        (2, 5, 10),
        (0, 1, 5),
        (1, 1, 1),
        (1, 2, 2),
        (-3, 7, 20),
        (-1, 2, 9),
        (5, 3, 100),
        (7, 12, 1000),
        (355, 113, 113),
        (2_147_483_648, 1, 2_147_483_648),
        (-2_147_483_648, 1, 5),
        (1, 2, 2_147_483_648),
        (1_000_003, 2_000_003, 2_147_483_648),
        (4, 6, 10),
        (0, 2, 10),
        (1, 0, 5),
        (2_147_483_649, 1, 5),
        (-2_147_483_649, 1, 5),
        (3, 5, 4),
        (1, 2, 2_147_483_649),
        (1, 1, 0),
        (3, 1, 100),
    ];
    for (p, q, n) in cases {
        let result = match farey_neighbors(p, q, n) {
            Ok(((lp, lq), (rp, rq))) => format!("{lp}:{lq},{rp}:{rq}"),
            Err(e) => error_text(e),
        };
        writeln!(out, "Rational\tfarey_neighbors\t{p}\t{q}\t{n}\t{result}")?;
    }
    Ok(())
}

fn emit_between(out: &mut impl Write) -> io::Result<()> {
    let fractions: [(i64, u32); 14] = [
        (-3, 2),
        (-1, 3),
        (0, 1),
        (1, 3),
        (1, 2),
        (2, 3),
        (1, 1),
        (3, 2),
        (22, 7),
        (355, 113),
        (7, 1),
        (1_000_000, 3),
        (-2_147_483_648, 1),
        (2_147_483_648, 1),
    ];
    for (p1, q1) in fractions {
        for (p2, q2) in fractions {
            writeln!(
                out,
                "Rational\tsimplest_between\t{p1}\t{q1}\t{p2}\t{q2}\t{}",
                fraction(simplest_between(p1, q1, p2, q2))
            )?;
        }
    }
    for (p1, q1, p2, q2) in [
        (1_i64, 0_u32, 1_i64, 2_u32),
        (1, 2, 1, 0),
        (2_147_483_649, 1, 5, 1),
        (-2_147_483_649, 1, 5, 1),
        (1, 3, 2_147_483_649, 1),
        (1, 3, -2_147_483_649, 1),
        (0, 1, 1, 1_000_000),
        (1, 1_000_000, 1, 999_999),
    ] {
        writeln!(
            out,
            "Rational\tsimplest_between\t{p1}\t{q1}\t{p2}\t{q2}\t{}",
            fraction(simplest_between(p1, q1, p2, q2))
        )?;
    }
    Ok(())
}

pub(crate) fn emit(out: &mut impl Write) -> io::Result<()> {
    emit_f64::emit(out)?;
    emit_f32::emit(out)?;
    emit_farey(out)?;
    emit_between(out)
}
