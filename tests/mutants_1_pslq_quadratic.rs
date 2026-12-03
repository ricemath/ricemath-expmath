use ricemath_expmath::pslq::pslq;
use ricemath_expmath::{Float, lll_reduce};

#[test]
fn explore() {
    let ln = <f64 as Float>::ln;
    let sq = <f64 as Float>::sqrt;
    let sets: [(&str, Vec<f64>); 5] = [
        ("logs", vec![ln(2.0), ln(3.0), ln(6.0)]),
        ("logs4", vec![ln(2.0), ln(3.0), ln(5.0), ln(30.0)]),
        ("half", vec![1.0, 0.5]),
        ("irr", vec![1.0, sq(2.0), sq(3.0)]),
        ("quad", vec![1.0, sq(2.0), 3.0 + 2.0 * sq(2.0)]),
    ];
    for (name, x) in &sets {
        for mc in [1_i64, 2, 5, 100, 1_000_000] {
            let mut last = String::new();
            for mi in 0..60_u32 {
                let mut rel = vec![0_i64; x.len()];
                let r = pslq(x, mc, mi, &mut rel);
                let s = format!("{r:?} {rel:?}");
                if s != last {
                    println!("{name} mc={mc} mi={mi}: {s}");
                    last = s;
                }
            }
        }
    }
    let _ = lll_reduce;
}
