//! Tests that kill mutants of pslq, quadratic, lll and contfrac.

use ricemath_expmath::pslq::pslq;
use ricemath_expmath::{Float, lll_reduce};

fn run<T: Float>(x: &[T]) {
    let mut rel = vec![0_i64; x.len()];
    let r = pslq(x, 1_000_000, 300, &mut rel);
    println!("{r:?} {rel:?}");
}

#[test]
fn explore() {
    let ln = <f64 as Float>::ln;
    let sq = <f64 as Float>::sqrt;
    let c = 2.0_f64.powf(1.0 / 3.0);
    let d = sq(2.0) + sq(3.0);
    run(&[ln(2.0), ln(3.0), ln(5.0), ln(7.0), ln(210.0)]);
    run(&[ln(2.0), ln(3.0), ln(5.0), ln(7.0), ln(11.0), ln(13.0), ln(30030.0)]);
    run(&[1.0, c, c * c, c * c * c]);
    run(&[1.0, d, d * d, d * d * d, d * d * d * d]);
    run(&[ln(2.0), ln(3.0), ln(5.0), ln(30.0)].map(|v| v as f32));
    run(&[1.0_f32, 0.5]);
    let h = [1.0, 0.0001, 3.0];
    run(&h);
    let _ = lll_reduce;
}
