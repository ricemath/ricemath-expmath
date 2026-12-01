//! Proof that the replay helper rejects wrong results: a small relative error, a term off by
//! one, a value for an error row, and a wrong input name.

mod common;

use common::{Out, fl};
use ricemath_expmath::Error;
use ricemath_expmath::contfrac::{cf_terms, cf_value};

#[test]
fn a_relative_error_of_1e_12_fails() {
    let r = common::replay::<f64, _>("cf_value", |c| {
        let v: f64 = cf_value(&c.ints(0, c.len()))?;
        Ok(vec![fl(v * (1.0 + 1e-12))])
    });
    assert!(r.is_err_and(|e| e.contains("failed rows")));
}

#[test]
fn a_term_off_by_one_fails() {
    let r = common::replay::<f64, _>("cf_terms", |c| {
        let mut t = vec![0_i64; c.size(1)];
        let (n, done) = cf_terms(c.arg::<f64>(0), &mut t)?;
        let mut v = vec![Out::from(n), Out::from(done)];
        v.extend(t.iter().take(n).map(|&a| Out::from(a + i64::from(a > 100))));
        Ok(v)
    });
    assert!(r.is_err_and(|e| e.contains("integer row")));
}

#[test]
fn a_float_for_an_integer_row_fails() {
    let r = common::replay::<f32, _>("cf_terms", |c| {
        let mut t = vec![0_i64; c.size(1)];
        let (n, _) = cf_terms(c.arg::<f32>(0), &mut t)?;
        Ok(vec![fl(f32::from(u16::try_from(n).unwrap_or(0))); n + 2])
    });
    assert!(r.is_err_and(|e| e.contains("integer row")));
}

#[test]
fn a_value_for_an_error_row_fails() {
    let r = common::replay::<f64, _>("cf_value", |c| {
        Ok(vec![
            fl(cf_value::<f64>(&c.ints(0, c.len())).unwrap_or(1.0)),
        ])
    });
    assert!(r.is_err_and(|e| e.contains("expected")));
}

#[test]
fn a_wrong_input_name_fails() {
    let r = common::replay::<f32, _>("cf_terms", |c| {
        let mut t = vec![0_i64; c.size(1)];
        cf_terms(c.arg::<f32>(0), &mut t).map_err(|_| Error::InvalidInput {
            name: "y",
            reason: "test",
        })?;
        Ok(t.iter().map(|&a| Out::from(a)).collect())
    });
    assert!(r.is_err_and(|e| e.contains("InvalidInput")));
}
