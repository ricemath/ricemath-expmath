//! Writes the validation report (JSON) of the 15 public functions to the path in argument 1.
//!
//! Each function is replayed over its fixture rows in `f64` and `f32` with the closures of
//! `tests/<module>.rs`. One line for each function and type: the modules in the order of
//! `src/lib.rs`, the functions in the order of their module, `f64` before `f32`. `worst` is
//! the largest float-row error in units of `eps * scale`. A failed row stops the example and
//! writes no report.

#[path = "../tests/common/mod.rs"]
mod common;

use common::{Case, Out, fl};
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
    Ok(format!(
        "{{\"name\": \"{name}\", \"type\": \"{kind}\", \"rows\": {}, \"error_rows\": {}, \
         \"x_rows\": {}, \"worst\": {:.3e}}}",
        r.rows, r.error_rows, r.x_rows, r.worst
    ))
}

/// The lines of all functions in the type `T`, in the order of the report.
fn lines<T: Float>() -> Result<Vec<String>, String> {
    Ok(vec![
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
    ])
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
