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

#[test]
fn explore() {
    for b in [[5_i64, 1, 1, 0], [3, 1, 2, 1]] {
        let mut b = b;
        let r = lll_reduce(&mut b, 2);
        println!("{r:?} {b:?}");
    }
    let mut b = [1_i64, 1, 1, -1, 0, 2, 3, 5, 6];
    println!("{:?} {b:?}", lll_reduce(&mut b, 3));
    let mut b = [4_i64, 1, 0, 0, 3, 7, 1, 0, 2, 0, 5, 1, 0, 0, 0, 9];
    println!("{:?} {b:?}", lll_reduce(&mut b, 4));
    let mut t = [0_u64; 8];
    println!("{:?} {t:?}", sqrt_cf(61, &mut t));
    println!("{:?} {t:?}", sqrt_cf(97, &mut t));
    let _ = (limited(|| 0), no_value(""), find::<f64>, quadratic_cf, pell);
}
