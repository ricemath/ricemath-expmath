//! Tests that kill mutants of pslq, quadratic, lll and contfrac.
//!
//! A mutant that turns a loop into an endless loop is caught by a run on a helper thread with
//! a time limit: the test fails when the result does not arrive in time.

use core::time::Duration;
use ricemath_expmath::pslq::pslq;
use ricemath_expmath::quadratic::quadratic_cf;
use ricemath_expmath::{Error, Float, lll_reduce, pell, sqrt_cf};
use std::sync::mpsc;
use std::thread;

/// Runs `f` on a thread and returns its value; panics when it takes more than 3 seconds.
fn limited<R: Send + 'static>(f: impl FnOnce() -> R + Send + 'static) -> R {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx.recv_timeout(Duration::from_secs(3))
        .expect("the call did not finish in time")
}

fn no_value(reason: &'static str) -> Error {
    Error::NoValue { reason }
}

fn find<T: Float>(x: &[T], max_coeff: i64, max_iter: u32) -> Result<(u32, Vec<i64>), Error> {
    let mut rel = vec![0_i64; x.len()];
    pslq(x, max_coeff, max_iter, &mut rel).map(|it| (it, rel))
}

/// Relations of exact mathematics; the iteration count is the number of PSLQ steps.
/// A wrong sign or operator in the step, the reduction or the pivot choice changes it.
#[test]
fn pslq_relations_and_step_counts() {
    let ln = <f64 as Float>::ln;
    let sq = <f64 as Float>::sqrt;
    let c = 2.0_f64.powf(1.0 / 3.0);
    let d = sq(2.0) + sq(3.0);
    let cases: [(Vec<f64>, u32, Vec<i64>); 7] = [
        (vec![ln(2.0), ln(3.0), ln(6.0)], 1, vec![1, 1, -1]),
        (
            vec![ln(2.0), ln(3.0), ln(5.0), ln(30.0)],
            4,
            vec![1, 1, 1, -1],
        ),
        (
            vec![ln(2.0), ln(3.0), ln(5.0), ln(7.0), ln(210.0)],
            7,
            vec![1, 1, 1, 1, -1],
        ),
        (
            vec![
                ln(2.0),
                ln(3.0),
                ln(5.0),
                ln(7.0),
                ln(11.0),
                ln(13.0),
                ln(30030.0),
            ],
            14,
            vec![1, 1, 1, 1, 1, 1, -1],
        ),
        (vec![1.0, c, c * c, c * c * c], 5, vec![2, 0, 0, -1]),
        (
            vec![1.0, d, d * d, d * d * d, d * d * d * d],
            21,
            vec![1, 0, -10, 0, 1],
        ),
        (vec![1.0, 0.5], 0, vec![1, -2]),
    ];
    for (x, iters, rel) in cases {
        // max_coeff 1_000_000 first, then the exact iteration limit and one below it.
        assert_eq!(find(&x, 1_000_000, 300), Ok((iters, rel.clone())));
        assert_eq!(find(&x, 1_000_000, iters.max(1)), Ok((iters, rel)));
        if iters > 1 {
            assert_eq!(
                find(&x, 1_000_000, iters - 1),
                Err(no_value("iteration limit reached"))
            );
        }
    }
    // max_iter 0 does not look at the relation (only a zero input is answered).
    assert_eq!(
        find(&[1.0_f64, 0.5], 100, 0),
        Err(no_value("iteration limit reached"))
    );
    assert_eq!(find(&[ln(2.0), 0.0], 100, 0), Ok((0, vec![0, 1])));
    // f32 uses the wider tolerance and finds the same relation.
    let y = [2.0_f32.ln(), 3.0_f32.ln(), 5.0_f32.ln(), 30.0_f32.ln()];
    assert_eq!(find(&y, 100, 300), Ok((4, vec![1, 1, 1, -1])));
}

/// A coefficient exactly at `max_coeff` is accepted; one above it is refused; `max_coeff` 1
/// is the smallest valid value and 0 is refused.
#[test]
fn pslq_coefficient_limit_boundaries() {
    let x = [1.0_f64, 0.5];
    assert_eq!(find(&x, 2, 1), Ok((0, vec![1, -2])));
    assert_eq!(find(&x, 1, 1), Err(no_value("relation exceeds max_coeff")));
    let ln = <f64 as Float>::ln;
    assert_eq!(
        find(&[ln(2.0), ln(3.0), ln(6.0)], 1, 1),
        Ok((1, vec![1, 1, -1]))
    );
    assert!(matches!(
        find(&x, 0, 1),
        Err(Error::InvalidInput {
            name: "max_coeff",
            ..
        })
    ));
    // The relation of (sqrt2 + 3 + 2 sqrt2 ...) has coefficient 3: limits 2 and 3.
    let r = <f64 as Float>::sqrt(2.0);
    let q = [1.0, r, 3.0 + 2.0 * r];
    assert_eq!(find(&q, 3, 3), Ok((3, vec![3, 2, -1])));
    assert_eq!(find(&q, 2, 3), Err(no_value("relation exceeds max_coeff")));
    assert_eq!(find(&q, 1, 3), Err(no_value("relation exceeds max_coeff")));
}

/// Inputs with no relation stop by the norm bound `max_coeff * sqrt(n)`; the step at which
/// the bound is crossed depends on the bound, so each value pins its operator.
#[test]
fn pslq_norm_bound_stop_steps() {
    let x = [
        1.0_f64,
        <f64 as Float>::sqrt(2.0),
        <f64 as Float>::sqrt(3.0),
    ];
    let bound = no_value("no relation within the norm bound");
    let limit = no_value("iteration limit reached");
    for (max_coeff, stop) in [(1_i64, 4_u32), (2, 6), (5, 9), (100, 14), (1_000_000, 38)] {
        assert_eq!(find(&x, max_coeff, stop), Err(bound));
        assert_eq!(find(&x, max_coeff, stop - 1), Err(limit));
        assert_eq!(find(&x, max_coeff, 1000), Err(bound));
    }
}

/// Exactly 2^20 in magnitude is accepted, one more is refused (either sign).
#[test]
fn lll_entry_limit_boundary() {
    let big = 1_i64 << 20;
    let mut b = [1, 0, 0, big];
    assert_eq!(lll_reduce(&mut b, 2), Ok(0));
    let mut b = [1, 0, 0, -big];
    assert_eq!(lll_reduce(&mut b, 2), Ok(0));
    for bad in [big + 1, -big - 1] {
        let mut b = [1, 0, 0, bad];
        assert!(matches!(
            lll_reduce(&mut b, 2),
            Err(Error::InvalidInput { name: "basis", .. })
        ));
    }
}

/// Dependent vectors are refused; a pair whose independent part is just under `2^-40` of its
/// size is refused too (the test is relative to the squared length of the input row).
#[test]
fn lll_dependence_threshold() {
    let dep = no_value("dependent vectors");
    let mut b = [1_i64, 2, 2, 4];
    assert_eq!(lll_reduce(&mut b, 2), Err(dep));
    let big = 1_i64 << 20;
    let mut b = [big, 1, big, 2];
    assert_eq!(lll_reduce(&mut b, 2), Err(dep));
    // The same shape with a clear gap is accepted.
    let mut b = [big, 1, 1, big];
    assert!(lll_reduce(&mut b, 2).is_ok());
}

/// The swap condition is strict: `B_k = (3/4 - mu^2) B_(k-1)` does not swap.
/// With `b1 = (2,2,0)` and `b2 = (1,-1,2)`: mu = 0, `B_1 = 8`, `B_2 = 6 = 3/4 * 8`.
#[test]
fn lll_lovasz_equality_does_not_swap() {
    let mut b = [2_i64, 2, 0, 1, -1, 2];
    assert_eq!(
        limited(move || (lll_reduce(&mut b, 3), b)),
        (Ok(0), [2, 2, 0, 1, -1, 2])
    );
}

/// Swaps happen and the basis is the reduced one. A no-op swap or a changed loop index
/// makes these calls fail or never end.
#[test]
fn lll_reductions_with_swaps() {
    let run = |mut b: Vec<i64>, dim: usize| limited(move || (lll_reduce(&mut b, dim), b));
    assert_eq!(run(vec![5, 1, 1, 0], 2), (Ok(1), vec![1, 0, 0, 1]));
    assert_eq!(run(vec![3, 1, 2, 1], 2), (Ok(1), vec![-1, 0, 0, 1]));
    assert_eq!(
        run(vec![1, 1, 1, -1, 0, 2, 3, 5, 6], 3),
        (Ok(2), vec![0, 1, 0, 1, 0, 1, -2, 0, 1])
    );
    assert_eq!(
        run(vec![4, 1, 0, 0, 3, 7, 1, 0, 2, 0, 5, 1, 0, 0, 0, 9], 4),
        (Ok(1), vec![4, 1, 0, 0, 2, 0, 5, 1, -1, 6, 1, 0, 0, 0, 0, 9])
    );
}

#[test]
fn sqrt_cf_terms_and_period() {
    let (a0, p) = limited(|| {
        let mut t = [0_u64; 8];
        let r = sqrt_cf(61, &mut t);
        assert_eq!(t, [1, 4, 3, 1, 2, 2, 1, 3]);
        r
    });
    assert_eq!((a0, p), (7, 11));
    let r = limited(|| {
        let mut t = [0_u64; 8];
        let r = sqrt_cf(97, &mut t);
        assert_eq!(t, [1, 5, 1, 1, 1, 1, 1, 1]);
        r
    });
    assert_eq!(r, (9, 11));
    assert_eq!(limited(|| sqrt_cf(2, &mut [])), (1, 1));
    assert_eq!(limited(|| sqrt_cf(49, &mut [])), (7, 0));
}

#[test]
fn pell_values_and_input_limits() {
    assert_eq!(limited(|| pell(2)), Ok((3, 2)));
    assert_eq!(limited(|| pell(3)), Ok((2, 1)));
    assert_eq!(limited(|| pell(7)), Ok((8, 3)));
    assert_eq!(limited(|| pell(61)), Ok((1_766_319_049, 226_153_980)));
    assert!(matches!(
        pell(4),
        Err(Error::InvalidInput { name: "n", .. })
    ));
}

#[test]
fn quadratic_cf_input_boundaries() {
    let lim = 1_i64 << 20;
    let d_max = (1_u64 << 40) + 1; // just above the limit: refused
    assert!(matches!(
        quadratic_cf(0, 1, d_max, &mut []),
        Err(Error::InvalidInput { name: "d", .. })
    ));
    // A square d is refused, a nonsquare d just below 2^40 is accepted.
    assert!(matches!(
        quadratic_cf(0, 1, 4, &mut []),
        Err(Error::InvalidInput { name: "d", .. })
    ));
    assert!(matches!(
        quadratic_cf(0, 1, 1 << 40, &mut []),
        Err(Error::InvalidInput { name: "d", .. })
    ));
    assert!(quadratic_cf(0, 1, (1 << 40) - 1, &mut []).is_ok());
}

#[test]
fn quadratic_cf_q_boundaries() {
    let lim = 1_i64 << 20;
    // q: zero and above 2^20 refused; exactly +-2^20 accepted (d = 2^21 is divisible by 2^20).
    assert!(matches!(
        quadratic_cf(0, 0, 2, &mut []),
        Err(Error::InvalidInput { name: "q", .. })
    ));
    assert!(matches!(
        quadratic_cf(0, lim + 1, 2, &mut []),
        Err(Error::InvalidInput { name: "q", .. })
    ));
    assert!(matches!(
        quadratic_cf(0, -lim - 1, 2, &mut []),
        Err(Error::InvalidInput { name: "q", .. })
    ));
    assert!(quadratic_cf(0, lim, 1 << 21, &mut []).is_ok());
    assert!(quadratic_cf(0, -lim, 1 << 21, &mut []).is_ok());
}

#[test]
fn quadratic_cf_p_boundaries() {
    let lim = 1_i64 << 20;
    // p: exactly +-2^20 accepted (q = 1), one more refused.
    assert!(quadratic_cf(lim, 1, 2, &mut []).is_ok());
    assert!(quadratic_cf(-lim, 1, 2, &mut []).is_ok());
    assert!(matches!(
        quadratic_cf(lim + 1, 1, 2, &mut []),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        quadratic_cf(-lim - 1, 1, 2, &mut []),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    // q must divide d - p*p.
    assert!(quadratic_cf(1, 2, 3, &mut []).is_ok());
    assert!(matches!(
        quadratic_cf(0, 5, 3, &mut []),
        Err(Error::InvalidInput { name: "q", .. })
    ));
}
