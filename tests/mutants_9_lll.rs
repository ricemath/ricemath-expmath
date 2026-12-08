//! Boundary regressions for the sign fix of the Hermite normal form pivot.
//!
//! The one mutation not caught (`pv < 0` to `pv <= 0`) is equivalent; see
//! `docs/mutants/9-lll.md`. These tests pin the observable result on both sides of the
//! sign test: a negative pivot, a positive pivot and a zero column (no pivot at all).
use ricemath_expmath::lll::{hermite_normal_form, smith_normal_form};

#[test]
fn hnf_negative_pivot_becomes_positive() {
    // Exact mathematics: the rows (-2, 1), (0, 1) span the lattice with HNF rows (2, 0), (0, 1).
    let mut a = [-2_i64, 1, 0, 1];
    assert_eq!(hermite_normal_form(&mut a, 2), Ok(2));
    assert_eq!(a, [2, 0, 0, 1]);
}

#[test]
fn hnf_single_entry_sign_boundary() {
    for (x, want) in [(-1_i64, 1_i64), (1, 1), (-3, 3), (3, 3)] {
        let mut a = [x];
        assert_eq!(hermite_normal_form(&mut a, 1), Ok(1));
        assert_eq!(a, [want]);
    }
}

#[test]
fn hnf_zero_column_has_no_pivot() {
    // A zero column gives no pivot: the sign test is never reached for it.
    let mut a = [0_i64, -5, 0, 0];
    assert_eq!(hermite_normal_form(&mut a, 2), Ok(1));
    assert_eq!(a, [0, 5, 0, 0]);
    let mut z = [0_i64; 4];
    assert_eq!(hermite_normal_form(&mut z, 2), Ok(0));
    assert_eq!(z, [0; 4]);
}

#[test]
fn snf_negative_single_entry() {
    let mut a = [-3_i64];
    let mut d = [0_i64; 1];
    assert_eq!(smith_normal_form(&mut a, 1, &mut d), Ok(1));
    assert_eq!(d, [3]);
}
