//! Exact generalized Pell replay and independent equation properties.
use ricemath_expmath::Error;
use ricemath_expmath::quadratic::{pell, pell_general, pell_general_next, pell_negative};

#[test]
fn primitive_solutions_and_class_successors() {
    for n in 2_u64..=80 {
        if n.isqrt().pow(2) == n {
            continue;
        }
        let fundamental = pell(n).unwrap();
        for c in -8_i64..=8 {
            if c == 0 || c.unsigned_abs().pow(2) >= n {
                continue;
            }
            let mut pairs = [(0, 0); 32];
            let count = pell_general(n, c, &mut pairs).unwrap();
            let pairs = &pairs[..count];
            assert!(pairs.windows(2).all(|w| w[0].1 < w[1].1));
            for &(x, y) in pairs {
                assert!(x > 0 && y > 0 && y <= fundamental.1);
                assert_eq!(gcd(x, y), 1);
                residual(n, x, y, c);
                if let Ok((nx, ny)) = pell_general_next(n, x, y) {
                    assert!(ny > y);
                    residual(n, nx, ny, c);
                }
            }
            if c == 1 {
                assert_eq!(pairs.last(), Some(&fundamental));
            } else if c == -1 {
                assert_eq!(pairs.first().copied(), pell_negative(n).ok());
            }
            for size in 0..=count + 1 {
                let mut short = vec![(u64::MAX, u64::MAX); size];
                assert_eq!(pell_general(n, c, &mut short), Ok(count));
                assert!(short.iter().take(count).eq(pairs.iter().take(size)));
                assert!(short.iter().skip(count).all(|&p| p == (u64::MAX, u64::MAX)));
            }
        }
    }
}

fn gcd(mut x: u64, mut y: u64) -> u64 {
    while y != 0 {
        (x, y) = (y, x % y);
    }
    x
}

fn residual(n: u64, x: u64, y: u64, c: i64) {
    let xx = u128::from(x).pow(2);
    let nyy = u128::from(n) * u128::from(y).pow(2);
    assert_eq!(xx.abs_diff(nyy), u128::from(c.unsigned_abs()));
    assert_eq!(xx > nyy, c > 0);
}

#[test]
fn validation_order_and_overflow() {
    for n in [0, 1, 4, u64::MAX - 8_589_934_590] {
        if n.isqrt().pow(2) != n && n >= 2 {
            continue;
        }
        assert!(matches!(pell_general(n, 0, &mut []), Err(Error::InvalidInput { name: "n", .. })));
        assert!(matches!(pell_general_next(n, 0, 0), Err(Error::InvalidInput { name: "n", .. })));
    }
    for c in [0, 2, -2, i64::MIN, i64::MAX] {
        assert!(matches!(pell_general(2, c, &mut []), Err(Error::InvalidInput { name: "c", .. })));
    }
    assert!(matches!(pell_general_next(661, 1, 0), Err(Error::InvalidInput { name: "y", .. })));
    assert!(matches!(pell_general(661, 1, &mut []), Err(Error::NoValue { .. })));
    assert!(matches!(pell_general_next(661, 1, 1), Err(Error::NoValue { .. })));
    assert!(matches!(pell_general_next(u64::MAX, u64::MAX, u64::MAX), Err(Error::NoValue { .. })));
}
