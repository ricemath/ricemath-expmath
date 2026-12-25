//! Writes the validation report (JSON) of the functions that have reference rows to the path in
//! argument 1.
//!
//! The first 15 functions replay `tests/fixtures/`. The functions after `rational_within` replay
//! the files of `tests/data/` with the reading rules of their test files (`tests/normal_forms.rs`,
//! `tests/kernel.rs`, `tests/series.rs`, `tests/quadratic_cf.rs`, `tests/pell_general.rs`,
//! `tests/farey.rs`). Their rows are exact integers, so `worst` is 0, except the series, which
//! use the float bound of the row. A function without a type argument gives the same line for
//! `f64` and `f32`.
//!
//! Each function is replayed over its fixture rows in `f64` and `f32` with the closures of
//! `tests/<module>.rs`. One line for each function and type: the modules in the order of
//! `src/lib.rs`, the functions in the order of their module, `f64` before `f32`. `worst` is
//! the largest float-row error in units of `eps * scale`. A failed row stops the example and
//! writes no report.

#[path = "../tests/common/mod.rs"]
mod common;

use common::{Case, Out, fl};
use ricemath_expmath::lll::{
    hermite_normal_form, integer_kernel, smith_normal_form, solve_integer,
};
use ricemath_expmath::pade::{series_exp, series_log, series_reciprocal};
use ricemath_expmath::quadratic::{
    pell_general, pell_general_next, pell_negative, pell_nth, quadratic_cf,
};
use ricemath_expmath::rational::{farey_neighbors, simplest_between};
use ricemath_expmath::{
    Constant, Error, Float, best_rational, cf_terms, cf_value, constant, constant_dd, convergents,
    find_poly, identify_linear, lll_reduce, pade, pade_eval, pell, pslq, rational_within, sqrt_cf,
};

/// The constant that argument 0 of the case selects.
fn which(c: &Case) -> Result<Constant, Error> {
    Constant::ALL.get(c.size(0)).copied().ok_or(Error::NoValue {
        reason: "the case names no constant",
    })
}

fn constant_case<T: Float>(c: &Case) -> Result<Vec<Out>, Error> {
    Ok(vec![fl(constant::<T>(which(c)?))])
}

fn constant_dd_case(c: &Case) -> Result<Vec<Out>, Error> {
    let (hi, lo) = constant_dd(which(c)?);
    Ok(vec![Out::F(hi), Out::F(lo)])
}

fn terms_case<T: Float>(c: &Case) -> Result<Vec<Out>, Error> {
    let mut t = vec![0_i64; c.size(1)];
    let (n, done) = cf_terms(c.arg::<T>(0), &mut t)?;
    let mut v = vec![Out::from(n), Out::from(done)];
    v.extend(t.iter().take(n).map(|&a| Out::from(a)));
    Ok(v)
}

fn convergents_case(c: &Case) -> Result<Vec<Out>, Error> {
    let terms = c.ints(2, c.len());
    let (mut p, mut q) = (vec![0_i64; c.size(0)], vec![0_i64; c.size(1)]);
    convergents(&terms, &mut p, &mut q)?;
    Ok(p.iter().chain(&q).map(|&v| Out::from(v)).collect())
}

fn value_case<T: Float>(c: &Case) -> Result<Vec<Out>, Error> {
    Ok(vec![fl(cf_value::<T>(&c.ints(0, c.len()))?)])
}

fn find_poly_case<T: Float>(c: &Case) -> Result<Vec<Out>, Error> {
    let mut co = vec![0_i64; c.size(2) + 1];
    find_poly(
        c.arg::<T>(3),
        c.int(0),
        u32::try_from(c.uint(1)).unwrap_or(0),
        &mut co,
    )?;
    Ok(co.iter().map(|&v| Out::from(v)).collect())
}

fn identify_linear_case<T: Float>(c: &Case) -> Result<Vec<Out>, Error> {
    let basis = c.floats::<T>(4, c.len());
    let mut co = vec![0_i64; c.size(2)];
    identify_linear(
        c.arg::<T>(3),
        &basis,
        c.int(0),
        u32::try_from(c.uint(1)).unwrap_or(0),
        &mut co,
    )?;
    Ok(co.iter().map(|&v| Out::from(v)).collect())
}

fn lll_case(c: &Case) -> Result<Vec<Out>, Error> {
    let mut b = c.ints(1, c.len());
    let swaps = lll_reduce(&mut b, c.size(0))?;
    let mut v = vec![Out::from(swaps)];
    v.extend(b.iter().map(|&e| Out::from(e)));
    Ok(v)
}

fn pade_case<T: Float>(c: &Case) -> Result<Vec<Out>, Error> {
    let (l, m) = (c.size(0), c.size(1));
    let s = c.floats::<T>(3, c.len());
    let (mut num, mut den, mut work) = (
        vec![T::ZERO; l + 1],
        vec![T::ZERO; m + 1],
        vec![T::ZERO; c.size(2)],
    );
    pade(&s, &mut num, &mut den, &mut work)?;
    Ok(num.iter().chain(&den).map(|&v| fl(v)).collect())
}

fn eval_case<T: Float>(c: &Case) -> Result<Vec<Out>, Error> {
    let (l, m) = (c.size(0), c.size(1));
    let num = c.floats::<T>(2, 3 + l);
    let den = c.floats::<T>(3 + l, 4 + l + m);
    Ok(vec![fl(pade_eval(&num, &den, c.arg::<T>(4 + l + m))?)])
}

fn pslq_case<T: Float>(c: &Case) -> Result<Vec<Out>, Error> {
    let x = c.floats::<T>(2, c.len());
    let width = if c.label == "short_rel" {
        x.len().saturating_sub(1)
    } else {
        x.len()
    };
    let mut rel = vec![0_i64; width];
    pslq(
        &x,
        c.int(0),
        u32::try_from(c.uint(1)).unwrap_or(0),
        &mut rel,
    )?;
    Ok(rel.iter().map(|&v| Out::from(v)).collect())
}

fn sqrt_cf_values(c: &Case) -> Vec<Out> {
    let mut terms = vec![0_u64; c.size(1)];
    let (a0, period) = sqrt_cf(c.uint(0), &mut terms);
    let mut values = vec![Out::from(a0), Out::from(period)];
    values.extend(terms.iter().take(period).map(|&a| Out::from(a)));
    values
}

fn pell_case(c: &Case) -> Result<Vec<Out>, Error> {
    let (x, y) = pell(c.uint(0))?;
    Ok(vec![Out::from(x), Out::from(y)])
}

fn best_case<T: Float>(c: &Case) -> Result<Vec<Out>, Error> {
    let (p, q) = best_rational(c.arg::<T>(0), u32::try_from(c.uint(1)).unwrap_or(0))?;
    Ok(vec![Out::from(p), Out::from(q)])
}

fn within_case<T: Float>(c: &Case) -> Result<Vec<Out>, Error> {
    let (p, q) = rational_within(c.arg::<T>(0), c.arg::<T>(1))?;
    Ok(vec![Out::from(p), Out::from(q)])
}

/// The counts of one function over its rows.
#[derive(Default)]
struct Tally {
    rows: usize,
    error_rows: usize,
    x_rows: usize,
    worst: f64,
}

/// A comma list of integers; `-` or nothing is an empty list.
fn ints<I: core::str::FromStr>(s: &str) -> Result<Vec<I>, String> {
    if s == "-" || s.is_empty() {
        return Ok(Vec::new());
    }
    s.split(',')
        .map(|v| v.parse().map_err(|_| format!("bad integer {v:?}")))
        .collect()
}

/// The text of an error as the data files write it.
fn err_text(e: &Error) -> String {
    match e {
        Error::InvalidInput { name, .. } => format!("invalid:{name}"),
        Error::NoValue { .. } => "no_value".to_string(),
        other => format!("{other:?}"),
    }
}

/// The data rows of a file of `tests/data/` for one function, split in columns.
fn data_rows<'a>(text: &'a str, name: &'a str) -> impl Iterator<Item = Vec<&'a str>> {
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(move |f| f.first() == Some(&name))
}

fn nonempty(name: &str, t: Tally) -> Result<Tally, String> {
    if t.rows == 0 {
        Err(format!("no rows of {name}"))
    } else {
        Ok(t)
    }
}

/// Rows `function, case, args, error, result`: the whole result vector is compared.
fn five_col(
    text: &str,
    name: &str,
    run: impl Fn(&str, &[i64]) -> Result<Vec<i64>, Error>,
) -> Result<Tally, String> {
    let mut t = Tally::default();
    for f in data_rows(text, name) {
        let [_, case, args, error, result] = f.as_slice() else {
            return Err(format!("bad row {f:?}"));
        };
        t.rows += 1;
        match (*error, run(case, &ints(args)?)) {
            ("-", Ok(v)) if v == ints::<i64>(result)? => {}
            (e, Err(g)) if e == err_text(&g) => t.error_rows += 1,
            (e, g) => return Err(format!("{name} {case}: expected {e} {result}, got {g:?}")),
        }
    }
    nonempty(name, t)
}

/// A result of a row run, or a text error for an argument that does not convert.
type Run = Result<Result<Vec<i128>, Error>, String>;

fn to_u64(v: i128) -> Result<u64, String> {
    u64::try_from(v).map_err(|_| format!("{v} is not a u64"))
}

fn to_i64(v: i128) -> Result<i64, String> {
    i64::try_from(v).map_err(|_| format!("{v} is not an i64"))
}

fn to_idx(v: i128) -> Result<usize, String> {
    usize::try_from(v).map_err(|_| format!("{v} is not a usize"))
}

/// Rows `function, case, args, index, error, expected, 0, 0, -`: one component is compared.
fn nine_col(text: &str, name: &str, run: impl Fn(&[i128]) -> Run) -> Result<Tally, String> {
    let mut t = Tally::default();
    for f in data_rows(text, name) {
        let [_, case, args, index, error, expected, _, _, _] = f.as_slice() else {
            return Err(format!("bad row {f:?}"));
        };
        let index: usize = index.parse().map_err(|_| format!("bad index {index:?}"))?;
        t.rows += 1;
        match (*error, run(&ints(args)?)?) {
            ("-", Ok(v)) if v.get(index).map(i128::to_string).as_deref() == Some(*expected) => {}
            (e, Err(g)) if e == err_text(&g) => t.error_rows += 1,
            (e, g) => return Err(format!("{name} {case}: expected {e} {expected}, got {g:?}")),
        }
    }
    nonempty(name, t)
}

fn hermite_run(_: &str, v: &[i64]) -> Result<Vec<i64>, Error> {
    let cols = usize::try_from(*v.first().unwrap_or(&0)).unwrap_or(0);
    let mut a = v.get(1..).unwrap_or(&[]).to_vec();
    let rank = hermite_normal_form(&mut a, cols)?;
    let mut out = vec![i64::try_from(rank).unwrap_or(-1)];
    out.extend(a);
    Ok(out)
}

fn smith_run(case: &str, v: &[i64]) -> Result<Vec<i64>, Error> {
    let cols = usize::try_from(*v.first().unwrap_or(&0)).unwrap_or(0);
    let mut a = v.get(1..).unwrap_or(&[]).to_vec();
    let rows = a.len().checked_div(cols).unwrap_or(0);
    let n = rows
        .min(cols)
        .saturating_sub(usize::from(case == "diag_short"));
    let mut d = vec![-1; n];
    let rank = smith_normal_form(&mut a, cols, &mut d)?;
    let mut out = vec![i64::try_from(rank).unwrap_or(-1)];
    out.extend(d);
    Ok(out)
}

/// The kernel rows: args are `cols, rows, output length, A, b`.
fn kernel_run(kernel: bool, v: &[i64]) -> Result<Vec<i64>, Error> {
    let size = |i: usize| usize::try_from(*v.get(i).unwrap_or(&0)).unwrap_or(0);
    let (cols, count, len) = (size(0), size(1), size(2));
    let end = (3 + count.saturating_mul(cols)).min(v.len());
    let a = v.get(3..end).unwrap_or(&[]);
    let mut k = vec![99; len];
    if kernel {
        let d = integer_kernel(a, cols, &mut k)?;
        let mut out = vec![i64::try_from(d).unwrap_or(-1)];
        out.extend(k);
        Ok(out)
    } else {
        solve_integer(a, cols, v.get(end..).unwrap_or(&[]), &mut k)?;
        Ok(k)
    }
}

fn pell_pair(r: Result<(u64, u64), Error>) -> Result<Vec<i128>, Error> {
    r.map(|(x, y)| vec![i128::from(x), i128::from(y)])
}

fn quadratic_run(v: &[i128]) -> Run {
    let [p, q, d, slots] = v else {
        return Err("quadratic_cf needs four arguments".to_string());
    };
    let mut terms = vec![i64::MIN; to_idx(*slots)?];
    Ok(
        quadratic_cf(to_i64(*p)?, to_i64(*q)?, to_u64(*d)?, &mut terms).map(|(pre, period)| {
            let mut out = vec![
                i128::try_from(pre).unwrap_or(-1),
                i128::try_from(period).unwrap_or(-1),
            ];
            out.extend(terms.into_iter().take(pre + period).map(i128::from));
            out
        }),
    )
}

fn general_run(v: &[i128]) -> Run {
    let [n, c, slots] = v else {
        return Err("pell_general needs three arguments".to_string());
    };
    let mut out = vec![(u64::MAX, u64::MAX); to_idx(*slots)?];
    Ok(
        pell_general(to_u64(*n)?, to_i64(*c)?, &mut out).map(|count| {
            let mut values = vec![i128::try_from(count).unwrap_or(-1)];
            values.extend(
                out.into_iter()
                    .take(count)
                    .flat_map(|(x, y)| [i128::from(x), i128::from(y)]),
            );
            values
        }),
    )
}

/// Rows `function, case, args, result` of `tests/data/farey.tsv`; an error row has `error:name`.
fn farey_rows(name: &str) -> Result<Tally, String> {
    let mut t = Tally::default();
    for f in data_rows(include_str!("../tests/data/farey.tsv"), name) {
        let [_, case, args, result] = f.as_slice() else {
            return Err(format!("bad row {f:?}"));
        };
        let v = ints::<i64>(args)?;
        let u = |i: usize| -> Result<u32, String> {
            u32::try_from(*v.get(i).unwrap_or(&-1)).map_err(|_| "bad argument".to_string())
        };
        let at = |i: usize| *v.get(i).unwrap_or(&0);
        t.rows += 1;
        let got: Result<String, Error> = if name == "farey_neighbors" {
            farey_neighbors(at(0), u(1)?, u(2)?).map(|((a, b), (c, d))| format!("{a}/{b} {c}/{d}"))
        } else {
            simplest_between(at(0), u(1)?, at(2), u(3)?).map(|(a, b)| format!("{a}/{b}"))
        };
        match (result.strip_prefix("error:"), got) {
            (None, Ok(text)) if text == *result => {}
            (Some(n), Err(Error::InvalidInput { name: g, .. })) if n == g => t.error_rows += 1,
            (_, g) => return Err(format!("{name} {case}: expected {result}, got {g:?}")),
        }
    }
    nonempty(name, t)
}

/// Rows of `tests/data/series.tsv` (f64) or `series_f32.tsv` (f32): the float bound of the row.
fn series_rows<T: Float>(name: &str) -> Result<Tally, String> {
    let text = if T::MANTISSA_DIGITS == 53 {
        include_str!("../tests/data/series.tsv")
    } else {
        include_str!("../tests/data/series_f32.tsv")
    };
    let num = |s: &str| s.parse::<f64>().map_err(|_| format!("bad number {s:?}"));
    let mut t = Tally::default();
    for f in data_rows(text, name) {
        let [_, case, args, index, error, o, scale, k, x] = f.as_slice() else {
            return Err(format!("bad row {f:?}"));
        };
        let mut parts = args.split(',');
        let n: usize = parts
            .next()
            .and_then(|v| v.parse().ok())
            .ok_or("bad length")?;
        let input: Vec<T> = parts
            .map(|s| num(s).map(T::from_f64))
            .collect::<Result<_, _>>()?;
        let mut out = vec![T::from_f64(7.0); n];
        let got = match name {
            "series_reciprocal" => series_reciprocal(&input, &mut out),
            "series_exp" => series_exp(&input, &mut out),
            _ => series_log(&input, &mut out),
        };
        t.rows += 1;
        match (*error, got) {
            ("-", Ok(())) => {
                let index: usize = index.parse().map_err(|_| "bad index")?;
                let y = out.get(index).ok_or("no value")?.to_f64();
                let (o, scale, k, x) = (num(o)?, num(scale)?, num(k)?, num(x)?);
                let unit = T::EPSILON.to_f64() * scale;
                let bound = k * unit;
                if (y - o).abs() > bound || (y - x).abs() > bound + (x - o).abs() {
                    return Err(format!("{name} {case}[{index}]: {y:e} vs {o:e}"));
                }
                t.x_rows += 1;
                if unit > 0.0 {
                    t.worst = t.worst.max((y - o).abs() / unit);
                }
            }
            (e, Err(g)) if e == err_text(&g) => t.error_rows += 1,
            (e, g) => return Err(format!("{name} {case}: expected {e}, got {g:?}")),
        }
    }
    nonempty(name, t)
}

fn format_line(name: &str, kind: &str, r: &Tally) -> String {
    format!(
        "{{\"name\": \"{name}\", \"type\": \"{kind}\", \"rows\": {}, \"error_rows\": {}, \
         \"x_rows\": {}, \"worst\": {:.3e}}}",
        r.rows, r.error_rows, r.x_rows, r.worst
    )
}

fn kind_of<T: Float>() -> &'static str {
    if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    }
}

fn tally_line<T: Float>(name: &str, t: Result<Tally, String>) -> Result<String, String> {
    Ok(format_line(name, kind_of::<T>(), &t?))
}

/// The lines of the functions that read `tests/data/`, in the order of `docs/pages/functions.md`.
fn data_lines<T: Float>() -> Result<Vec<String>, String> {
    let nf = include_str!("../tests/data/normal_forms.tsv");
    let ke = include_str!("../tests/data/kernel.tsv");
    let qc = include_str!("../tests/data/quadratic_cf.tsv");
    let pg = include_str!("../tests/data/pell_general.tsv");
    let l = tally_line::<T>;
    Ok(vec![
        l(
            "hermite_normal_form",
            five_col(nf, "hermite_normal_form", hermite_run),
        )?,
        l(
            "smith_normal_form",
            five_col(nf, "smith_normal_form", smith_run),
        )?,
        l(
            "integer_kernel",
            five_col(ke, "integer_kernel", |_, v| kernel_run(true, v)),
        )?,
        l(
            "solve_integer",
            five_col(ke, "solve_integer", |_, v| kernel_run(false, v)),
        )?,
        l("series_reciprocal", series_rows::<T>("series_reciprocal"))?,
        l("series_exp", series_rows::<T>("series_exp"))?,
        l("series_log", series_rows::<T>("series_log"))?,
        l("quadratic_cf", nine_col(qc, "quadratic_cf", quadratic_run))?,
        l(
            "pell_negative",
            nine_col(qc, "pell_negative", |v| match v {
                [n] => Ok(pell_pair(pell_negative(to_u64(*n)?))),
                _ => Err("pell_negative needs one argument".to_string()),
            }),
        )?,
        l(
            "pell_nth",
            nine_col(qc, "pell_nth", |v| match v {
                [n, k] => Ok(pell_pair(pell_nth(
                    to_u64(*n)?,
                    u32::try_from(*k).map_err(|_| "bad k".to_string())?,
                ))),
                _ => Err("pell_nth needs two arguments".to_string()),
            }),
        )?,
        l("pell_general", nine_col(pg, "pell_general", general_run))?,
        l(
            "pell_general_next",
            nine_col(pg, "pell_general_next", |v| match v {
                [n, x, y] => Ok(pell_pair(pell_general_next(
                    to_u64(*n)?,
                    to_u64(*x)?,
                    to_u64(*y)?,
                ))),
                _ => Err("pell_general_next needs three arguments".to_string()),
            }),
        )?,
        l("farey_neighbors", farey_rows("farey_neighbors"))?,
        l("simplest_between", farey_rows("simplest_between"))?,
    ])
}

/// The report line of one function in the type `T`.
fn line<T: Float>(
    name: &str,
    f: impl Fn(&Case) -> Result<Vec<Out>, Error>,
) -> Result<String, String> {
    let r = common::replay::<T, _>(name, f)?;
    let kind = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    Ok(format_line(
        name,
        kind,
        &Tally {
            rows: r.rows,
            error_rows: r.error_rows,
            x_rows: r.x_rows,
            worst: r.worst,
        },
    ))
}

/// The lines of all functions in the type `T`, in the order of the report.
fn lines<T: Float>() -> Result<Vec<String>, String> {
    let mut all = vec![
        line::<T>("constant", constant_case::<T>)?,
        line::<T>("constant_dd", constant_dd_case)?,
        line::<T>("cf_terms", terms_case::<T>)?,
        line::<T>("convergents", convergents_case)?,
        line::<T>("cf_value", value_case::<T>)?,
        line::<T>("find_poly", find_poly_case::<T>)?,
        line::<T>("identify_linear", identify_linear_case::<T>)?,
        line::<T>("lll_reduce", lll_case)?,
        line::<T>("pade", pade_case::<T>)?,
        line::<T>("pade_eval", eval_case::<T>)?,
        line::<T>("pslq", pslq_case::<T>)?,
        line::<T>("sqrt_cf", |c| Ok(sqrt_cf_values(c)))?,
        line::<T>("pell", pell_case)?,
        line::<T>("best_rational", best_case::<T>)?,
        line::<T>("rational_within", within_case::<T>)?,
    ];
    all.extend(data_lines::<T>()?);
    Ok(all)
}

fn main() -> Result<(), String> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: validation_report <output.json>")?;
    let all: Vec<String> = lines::<f64>()?
        .into_iter()
        .zip(lines::<f32>()?)
        .flat_map(|(a, b)| [a, b])
        .collect();
    let text = format!("[\n{}\n]\n", all.join(",\n"));
    let path = std::path::Path::new(&path);
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}
