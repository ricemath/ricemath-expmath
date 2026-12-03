//! Native bit reference for the numbered WebAssembly ABI, independent of test helpers.
use ricemath_expmath::{Error, Float};
use ricemath_expmath_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write};
use std::process::ExitCode;

fn emit(line: &str) -> Result<(), String> {
    writeln!(io::stdout().lock(), "{line}").map_err(|e| e.to_string())
}

const FILES: [(&str, &str); 9] = [
    ("cases.tsv", include_str!("../../tests/fixtures/cases.tsv")),
    (
        "cases_f32.tsv",
        include_str!("../../tests/fixtures/cases_f32.tsv"),
    ),
    ("farey.tsv", include_str!("../../tests/data/farey.tsv")),
    ("kernel.tsv", include_str!("../../tests/data/kernel.tsv")),
    (
        "normal_forms.tsv",
        include_str!("../../tests/data/normal_forms.tsv"),
    ),
    (
        "pell_general.tsv",
        include_str!("../../tests/data/pell_general.tsv"),
    ),
    (
        "quadratic_cf.tsv",
        include_str!("../../tests/data/quadratic_cf.tsv"),
    ),
    ("series.tsv", include_str!("../../tests/data/series.tsv")),
    (
        "series_f32.tsv",
        include_str!("../../tests/data/series_f32.tsv"),
    ),
];

fn number(s: &str) -> Result<f64, String> {
    s.parse().map_err(|_| format!("not a number: {s}"))
}
fn integer(s: &str) -> Result<f64, String> {
    let n: i128 = s.parse().map_err(|_| format!("not an integer: {s}"))?;
    let bits = if n < 0 {
        u64::from_ne_bytes(i64::try_from(n).map_err(|e| e.to_string())?.to_ne_bytes())
    } else {
        u64::try_from(n).map_err(|e| e.to_string())?
    };
    Ok(f64::from_bits(bits))
}
fn encode(parts: &[&str], kinds: &str) -> Result<Vec<f64>, String> {
    parts
        .iter()
        .zip(
            kinds
                .chars()
                .chain(core::iter::repeat(kinds.chars().last().unwrap_or('n'))),
        )
        .map(|(s, k)| if k == 'i' { integer(s) } else { number(s) })
        .collect()
}
fn size(n: usize) -> Result<f64, String> {
    u32::try_from(n).map(f64::from).map_err(|e| e.to_string())
}
fn tail<'a>(s: &'a [&str], n: usize) -> Result<&'a [&'a str], String> {
    s.get(n..).ok_or_else(|| "missing arguments".into())
}
fn arg<'a>(s: &'a [&str], n: usize) -> Result<&'a str, String> {
    s.get(n).copied().ok_or_else(|| "missing argument".into())
}
fn args(function: &str, case: &str, raw: &str) -> Result<Vec<f64>, String> {
    let p: Vec<_> = raw
        .split(',')
        .filter(|s| !s.is_empty() && *s != "-")
        .collect();
    let n = |j| number(arg(&p, j)?);
    let i = |j| integer(arg(&p, j)?);
    Ok(match function {
        "cf_terms" | "best_rational" | "rational_within" => encode(&p, "nn")?,
        "convergents" => encode(tail(&p, 2)?, "i")?,
        "cf_value" | "pell" | "pell_negative" | "pell_general_next" => encode(&p, "i")?,
        "lll_reduce" | "hermite_normal_form" => encode(&p, "ni")?,
        "smith_normal_form" => {
            let cols: usize = arg(&p, 0)?
                .parse()
                .map_err(|e: core::num::ParseIntError| e.to_string())?;
            let dl = (p.len() - 1)
                .checked_div(cols)
                .unwrap_or(0)
                .min(cols)
                .saturating_sub(usize::from(case == "diag_short"));
            let mut v = vec![n(0)?, size(dl)?];
            v.extend(encode(tail(&p, 1)?, "i")?);
            v
        }
        "integer_kernel" | "solve_integer" => {
            let cols: usize = arg(&p, 0)?
                .parse()
                .map_err(|e: core::num::ParseIntError| e.to_string())?;
            let rows: usize = arg(&p, 1)?
                .parse()
                .map_err(|e: core::num::ParseIntError| e.to_string())?;
            let end = (3 + cols.saturating_mul(rows)).min(p.len());
            let mut v = vec![n(0)?];
            if function == "solve_integer" {
                v.push(size(p.len() - end)?);
            }
            v.push(n(2)?);
            v.extend(encode(tail(&p, 3)?, "i")?);
            v
        }
        "pade" => {
            let mut v = vec![n(0)? + 1.0, n(1)? + 1.0, n(2)?];
            v.extend(encode(tail(&p, 3)?, "n")?);
            v
        }
        "pade_eval" => {
            let mut v = vec![number(p.last().copied().ok_or("missing x")?)?, n(0)? + 1.0];
            v.extend(encode(
                p.get(2..p.len() - 1).ok_or("missing polynomials")?,
                "n",
            )?);
            v
        }
        "series_reciprocal" | "series_exp" | "series_log" => encode(tail(&p, 1)?, "n")?,
        "pslq" | "farey_neighbors" => encode(&p, "inn")?,
        "find_poly" => vec![n(3)?, i(0)?, n(1)?, n(2)? + 1.0],
        "identify_linear" => {
            let mut v = vec![n(3)?, i(0)?, n(1)?];
            v.extend(encode(tail(&p, 4)?, "n")?);
            v
        }
        "sqrt_cf" | "pell_nth" => encode(&p, "in")?,
        "pell_general" => encode(&p, "iin")?,
        "quadratic_cf" => encode(&p, "iiin")?,
        "simplest_between" => encode(&p, "inin")?,
        _ => return Err(format!("unmapped function {function}")),
    })
}
fn hex(v: &[f64]) -> String {
    if v.is_empty() {
        return "-".into();
    }
    v.iter()
        .map(|x| format!("{:016x}", x.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}
fn run<T: Float>(f: u32, a: &[f64], expected: &str) -> Result<(Vec<f64>, i32, String), String> {
    let mut out = Vec::new();
    let (error, status, field) = match call::<T>(f, a, &mut out) {
        Ok(()) => ("-".into(), 0, "-".into()),
        Err(Fault::Core(e)) => {
            let (label, field) = match e {
                Error::InvalidInput { name, .. } => (format!("invalid:{name}"), name),
                Error::NoValue { .. } => ("no_value".into(), ""),
                _ => return Err(format!("unknown core error: {e}")),
            };
            let status = if field.is_empty() {
                2
            } else {
                let params = [
                    "x terms",
                    "terms p q",
                    "terms",
                    "basis dim",
                    "a cols",
                    "a cols diag",
                    "a cols kernel",
                    "a cols b x",
                    "c num den work",
                    "num den x",
                    "f out",
                    "f out",
                    "f out",
                    "x max_coeff max_iter rel",
                    "x max_coeff max_iter coeffs",
                    "x basis max_coeff max_iter coeffs",
                    "n terms",
                    "n",
                    "p q d terms",
                    "n",
                    "n k",
                    "n c out",
                    "n x y",
                    "p q n",
                    "p1 q1 p2 q2",
                    "x max_den",
                    "x tol",
                ];
                let names = params
                    .get(usize::try_from(f).map_err(|e| e.to_string())?)
                    .ok_or("unknown number")?;
                let pos = names
                    .split_whitespace()
                    .position(|n| n == field)
                    .ok_or("unknown field")?;
                1 + 256 * i32::try_from(pos + 1).map_err(|e| e.to_string())?
            };
            (
                label,
                status,
                if field.is_empty() {
                    "-".into()
                } else {
                    field.into()
                },
            )
        }
        Err(Fault::BadCall(e)) => return Err(format!("BadCall: {e}")),
    };
    let expected = expected
        .replace("InvalidInput:", "invalid:")
        .replace("NoValue", "no_value");
    if error != expected {
        return Err(format!("expected {expected}, got {error}"));
    }
    Ok((out, status, field))
}
fn replay() -> Result<(), String> {
    let mut count = 0;
    for (file, text) in FILES {
        let precision = if file.contains("f32") { "f32" } else { "f64" };
        for (row, line) in text.lines().enumerate() {
            if line.starts_with('#') || line.starts_with("function\t") || line.is_empty() {
                continue;
            }
            let fields: Vec<_> = line.split('\t').collect();
            let function = arg(&fields, 0)?;
            let case = arg(&fields, 1)?;
            let raw = arg(&fields, 2)?;
            let error = match fields.len() {
                9 => arg(&fields, 4)?.to_string(),
                5 => arg(&fields, 3)?.to_string(),
                4 => arg(&fields, 3)?
                    .strip_prefix("error:")
                    .map_or("-".into(), |s| format!("invalid:{s}")),
                _ => return Err("bad fixture columns".into()),
            };
            // The unchanged ABI has no constants and fixes these output buffer lengths.
            let skip = matches!(function, "constant" | "constant_dd")
                || case == "huge_cols"
                || (function == "convergents"
                    && matches!(error.as_str(), "InvalidInput:p" | "InvalidInput:q"))
                || (function == "pslq" && case == "short_rel")
                || (function == "identify_linear" && error == "InvalidInput:coeffs")
                || (function.starts_with("series_")
                    && (error == "invalid:out"
                        || raw.split(',').count() - 1
                            != raw
                                .split(',')
                                .next()
                                .ok_or("missing length")?
                                .parse::<usize>()
                                .map_err(|e| e.to_string())?));
            if skip {
                emit(&format!("S\t{file}:{}\t{function}\t{case}", row + 1))?;
                continue;
            }
            let f = u32::try_from(
                FUNCTION_NAMES
                    .iter()
                    .position(|n| n.to_bytes() == function.as_bytes())
                    .ok_or_else(|| format!("unknown function {function}"))?,
            )
            .map_err(|e| e.to_string())?;
            let a = args(function, case, raw)?;
            let (out, status, field) = if precision == "f32" {
                run::<f32>(f, &a, &error)
            } else {
                run::<f64>(f, &a, &error)
            }
            .map_err(|e| format!("{file}:{} {function} {case}: {e}", row + 1))?;
            emit(&format!(
                "R\t{precision}\t{f}\t{file}:{}:{case}\t{}\t{}\t{status}\t{field}",
                row + 1,
                hex(&a),
                hex(&out)
            ))?;
            count += 1;
        }
    }
    emit(&format!("END {count}"))
}
fn main() -> ExitCode {
    match replay() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            let _ = writeln!(io::stderr().lock(), "{e}");
            ExitCode::FAILURE
        }
    }
}
