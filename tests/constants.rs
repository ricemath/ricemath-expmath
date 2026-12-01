//! Replay and property tests for the mathematical constants (routes O, X and P).

mod common;

use common::Out;
use ricemath_expmath::constants::{Constant, constant, constant_dd};

/// Every fixture row of `constant` and `constant_dd`, in `f64` and in `f32`.
#[test]
fn replay_f64_and_f32() {
    let r = common::replay::<f64, _>("constant", |c| {
        Ok(vec![common::fl(constant::<f64>(Constant::ALL[c.size(0)]))])
    })
    .unwrap();
    assert_eq!((r.rows, r.error_rows), (12, 0));
    let r = common::replay::<f32, _>("constant", |c| {
        Ok(vec![common::fl(constant::<f32>(Constant::ALL[c.size(0)]))])
    })
    .unwrap();
    assert_eq!((r.rows, r.error_rows), (12, 0));
    let r = common::replay::<f64, _>("constant_dd", |c| {
        let (hi, lo) = constant_dd(Constant::ALL[c.size(0)]);
        Ok(vec![Out::F(hi), Out::F(lo)])
    })
    .unwrap();
    assert_eq!((r.rows, r.error_rows), (24, 0));
    let r = common::replay::<f32, _>("constant_dd", |c| {
        let (hi, lo) = constant_dd(Constant::ALL[c.size(0)]);
        Ok(vec![Out::F(hi), Out::F(lo)])
    })
    .unwrap();
    assert_eq!((r.rows, r.error_rows), (24, 0));
}

/// `constant::<f64>` of `Pi`, `E`, `Ln2`, `Ln10` and `Sqrt2` has the bits of `core`.
#[test]
fn route_p_core_bits() {
    let pairs = [
        (Constant::Pi, core::f64::consts::PI),
        (Constant::E, core::f64::consts::E),
        (Constant::Ln2, core::f64::consts::LN_2),
        (Constant::Ln10, core::f64::consts::LN_10),
        (Constant::Sqrt2, core::f64::consts::SQRT_2),
    ];
    for (c, known) in pairs {
        let v: f64 = constant(c);
        assert_eq!(v.to_bits(), known.to_bits(), "{c:?}");
    }
}

/// `|lo| <= |hi| * eps / 2`, the `f32` value is nearest, and `constant::<f64>` is `hi`.
#[test]
fn route_p_double_double_and_f32() {
    for c in Constant::ALL {
        let (hi, lo) = constant_dd(c);
        assert!(
            lo.abs() <= hi.abs() * f64::EPSILON / 2.0,
            "{c:?} hi {hi} lo {lo}"
        );
        let v: f32 = constant(c);
        let err = (f64::from(v) - hi) - lo;
        let bound = f64::from(f32::EPSILON) * hi.abs() / 2.0;
        assert!(err.abs() <= bound, "{c:?} err {err:e} bound {bound:e}");
        assert_eq!(constant::<f64>(c).to_bits(), hi.to_bits(), "{c:?}");
    }
}

/// `Constant::ALL` is the 12 constants of the module doc, in that order, all different.
#[test]
fn route_p_all_order() {
    let order = [
        Constant::Pi,
        Constant::E,
        Constant::Ln2,
        Constant::Ln10,
        Constant::Sqrt2,
        Constant::Sqrt3,
        Constant::GoldenRatio,
        Constant::EulerGamma,
        Constant::Catalan,
        Constant::Zeta3,
        Constant::Khinchin,
        Constant::Glaisher,
    ];
    assert_eq!(Constant::ALL, order);
    for (i, a) in order.iter().enumerate() {
        for b in order.iter().skip(i + 1) {
            assert_ne!(a, b);
        }
    }
}
