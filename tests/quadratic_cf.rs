//! Exact reference replay and independent properties for quadratic irrational extensions.
use ricemath_expmath::quadratic::{pell, pell_negative, pell_nth, quadratic_cf, sqrt_cf};

#[test]
fn square_root_expansions_match() {
    for n in 2_u64..=300 {
        if n.isqrt().pow(2) == n {
            continue;
        }
        let mut old = [0; 300];
        let mut new = [0; 301];
        let (root, period) = sqrt_cf(n, &mut old);
        assert_eq!(quadratic_cf(0, 1, n, &mut new), Ok((1, period)));
        assert_eq!(new.first().copied(), i64::try_from(root).ok());
        assert!(new.iter().skip(1).take(period).zip(old.iter()).all(|(&a, &b)| u64::try_from(a) == Ok(b)));
        assert_eq!(quadratic_cf(0, 1, n, &mut []), Ok((1, period)));
    }
}

#[test]
fn pell_properties() {
    for n in 2_u64..=300 {
        if n.isqrt().pow(2) == n {
            continue;
        }
        assert_eq!(pell_nth(n, 1), pell(n));
        if let Ok((x, y)) = pell_negative(n) {
            let (x, y) = (u128::from(x), u128::from(y));
            assert_eq!(x * x + 1, u128::from(n) * y * y);
            match (u64::try_from(x*x + u128::from(n)*y*y), u64::try_from(2*x*y)) {
                (Ok(px), Ok(py)) => assert_eq!(pell(n), Ok((px, py))),
                _ => assert!(matches!(pell(n), Err(ricemath_expmath::Error::NoValue { .. }))),
            }
        }
    }
}
