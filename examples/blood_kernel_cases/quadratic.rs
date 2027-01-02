//! Quadratic rows: the seven public functions of `src/quadratic.rs`, computed by the Rust library.
//! Row: `Quadratic`, name, each input, result. Integers are decimal; a list joins its items with
//! `,` and a pair is `X:Y`. `sqrt_cf` and `quadratic_cf` rows give the number of term slots and
//! print the whole slice after the call, so unused slots show as `0`. The result of `sqrt_cf` is
//! `A0;PERIOD;TERMS`, of `quadratic_cf` `PRE;PERIOD;TERMS`, of `pell_general` `COUNT;PAIRS`, and an
//! error is `InvalidInput:NAME:REASON` or `NoValue:REASON`. The inputs are in this source only.
use ricemath_expmath::Error;
use ricemath_expmath::quadratic::{
    pell, pell_general, pell_general_next, pell_negative, pell_nth, quadratic_cf, sqrt_cf,
};
use std::io::{self, Write};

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

fn uints(v: &[u64]) -> String {
    v.iter().map(u64::to_string).collect::<Vec<_>>().join(",")
}

fn pair_text(r: Result<(u64, u64), Error>) -> String {
    match r {
        Ok((x, y)) => format!("{x}:{y}"),
        Err(e) => error_text(e),
    }
}

/// Inputs shared by `sqrt_cf` and the Pell functions; includes the n of the fixture rows.
const NS: [u64; 22] = [
    0,
    1,
    2,
    3,
    4,
    5,
    7,
    13,
    19,
    23,
    29,
    61,
    94,
    109,
    151,
    661,
    991,
    1000,
    1_000_000_002_000_000_000,
    4_611_686_018_427_387_904,
    4_611_686_018_427_387_905,
    u64::MAX,
];

pub(crate) fn emit(out: &mut impl Write) -> io::Result<()> {
    for n in NS {
        for slots in [0_usize, 3, 12] {
            let mut t = vec![0_u64; slots];
            let (a0, period) = sqrt_cf(n, &mut t);
            writeln!(
                out,
                "Quadratic\tsqrt_cf\t{n}\t{slots}\t{a0};{period};{}",
                uints(&t)
            )?;
        }
    }
    for n in NS {
        writeln!(out, "Quadratic\tpell\t{n}\t{}", pair_text(pell(n)))?;
        writeln!(
            out,
            "Quadratic\tpell_negative\t{n}\t{}",
            pair_text(pell_negative(n))
        )?;
    }
    for (n, k) in [
        (2_u64, 1_u32),
        (2, 2),
        (2, 5),
        (2, 0),
        (3, 3),
        (13, 2),
        (61, 1),
        (61, 2),
        (4, 1),
        (0, 1),
        (1000, 2),
        (661, 1),
        (7, 40),
        (2, 64),
        (u64::MAX, 1),
    ] {
        writeln!(
            out,
            "Quadratic\tpell_nth\t{n}\t{k}\t{}",
            pair_text(pell_nth(n, k))
        )?;
    }
    emit_cf(out)?;
    emit_pell_general(out)?;
    Ok(())
}

fn emit_cf(out: &mut impl Write) -> io::Result<()> {
    for (p, q, d, slots) in [
        (0_i64, 1_i64, 2_u64, 2_usize),
        (0, 1, 2, 0),
        (0, 1, 2, 1),
        (1, 2, 5, 8),
        (0, 1, 7, 8),
        (3, -5, 13, 10),
        (-7, 3, 10, 12),
        (0, -1, 3, 6),
        (1, 1, 4, 3),
        (0, 1, 0, 3),
        (0, 1, (1_u64 << 40) + 1, 4),
        (0, 1, 1_u64 << 40, 4),
        (0, 0, 2, 3),
        (0, 1 << 20, 2, 3),
        (0, 1 << 21, 2, 3),
        (1 << 20, 1, 2, 3),
        ((1 << 20) + 1, 1, 2, 3),
        (1, 2, 2, 3),
        (i64::MIN + 1, 1, 2, 3),
        (0, i64::MIN + 1, 2, 3),
        (1, -(1 << 20), 1_099_511_627_773, 8),
    ] {
        let mut t = vec![0_i64; slots];
        let result = match quadratic_cf(p, q, d, &mut t) {
            Ok((pre, per)) => format!("{pre};{per};{}", ints(&t)),
            Err(e) => error_text(e),
        };
        writeln!(
            out,
            "Quadratic\tquadratic_cf\t{p}\t{q}\t{d}\t{slots}\t{result}"
        )?;
    }
    Ok(())
}

fn emit_pell_general(out: &mut impl Write) -> io::Result<()> {
    for (n, c, slots) in [
        (13_u64, -3_i64, 2_usize),
        (13, -3, 1),
        (13, -3, 0),
        (13, 1, 2),
        (13, 1, 5),
        (13, -1, 5),
        (13, 3, 5),
        (61, -4, 6),
        (61, 5, 6),
        (7, 2, 4),
        (109, 7, 4),
        (5, 0, 2),
        (5, 3, 2),
        (5, 2, 2),
        (4, 1, 2),
        (1, 1, 2),
        (0, 1, 2),
        (661, 1, 3),
        (1000, 10, 3),
        (18_446_744_073_709_551_615, 1, 1),
        (10, i64::MIN + 1, 2),
        (10, i64::MAX, 2),
    ] {
        let mut t = vec![(0_u64, 0_u64); slots];
        let result = match pell_general(n, c, &mut t) {
            Ok(count) => {
                let pairs: Vec<String> = t.iter().map(|(x, y)| format!("{x}:{y}")).collect();
                format!("{count};{}", pairs.join(","))
            }
            Err(e) => error_text(e),
        };
        writeln!(out, "Quadratic\tpell_general\t{n}\t{c}\t{slots}\t{result}")?;
    }
    for (n, x, y) in [
        (2_u64, 1_u64, 1_u64),
        (2, 7, 5),
        (2, 0, 1),
        (13, 7, 2),
        (13, 137, 38),
        (61, 1, 1),
        (3, 1, 0),
        (4, 1, 1),
        (1, 1, 1),
        (0, 1, 1),
        (661, 1, 1),
        (2, u64::MAX, 1),
        (2, 1, u64::MAX),
        (2, 3_000_000_000, 3_000_000_000),
        (1000, 1 << 40, 1 << 41),
    ] {
        writeln!(
            out,
            "Quadratic\tpell_general_next\t{n}\t{x}\t{y}\t{}",
            pair_text(pell_general_next(n, x, y))
        )?;
    }
    Ok(())
}
