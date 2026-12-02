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
    for n in [0, 1, 4, u64::from(u32::MAX).pow(2)] {
        if n.isqrt().pow(2) != n && n >= 2 {
            continue;
        }
        assert!(matches!(
            pell_general(n, 0, &mut []),
            Err(Error::InvalidInput { name: "n", .. })
        ));
        assert!(matches!(
            pell_general_next(n, 0, 0),
            Err(Error::InvalidInput { name: "n", .. })
        ));
    }
    for c in [0, 2, -2, i64::MIN, i64::MAX] {
        assert!(matches!(
            pell_general(2, c, &mut []),
            Err(Error::InvalidInput { name: "c", .. })
        ));
    }
    assert!(matches!(
        pell_general_next(661, 1, 0),
        Err(Error::InvalidInput { name: "y", .. })
    ));
    assert!(matches!(
        pell_general(661, 1, &mut []),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        pell_general_next(661, 1, 1),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        pell_general_next(u64::MAX, u64::MAX, u64::MAX),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn replay_exact_rows_and_errors() {
    let mut rows = 0;
    let mut errors = 0;
    for line in include_str!("data/pell_general.tsv").lines() {
        if line.starts_with('#') || line.starts_with("function\t") {
            continue;
        }
        let columns: Vec<_> = line.split('\t').collect();
        let [function, _, args, index, error, expected, "0", "0", "-"] = columns.as_slice() else {
            panic!("bad row: {line}");
        };
        let args: Vec<i128> = args.split(',').map(|v| v.parse().unwrap()).collect();
        let index: usize = index.parse().unwrap();
        let actual = match (*function, args.as_slice()) {
            ("pell_general", &[n, c, slots]) => {
                let mut out = vec![(u64::MAX, u64::MAX); usize::try_from(slots).unwrap()];
                pell_general(
                    u64::try_from(n).unwrap(),
                    i64::try_from(c).unwrap(),
                    &mut out,
                )
                .map(|count| {
                    assert!(out.iter().skip(count).all(|&p| p == (u64::MAX, u64::MAX)));
                    let mut values = vec![i128::try_from(count).unwrap()];
                    values.extend(
                        out.into_iter()
                            .take(count)
                            .flat_map(|(x, y)| [i128::from(x), i128::from(y)]),
                    );
                    values
                })
            }
            ("pell_general_next", &[n, x, y]) => pell_general_next(
                u64::try_from(n).unwrap(),
                u64::try_from(x).unwrap(),
                u64::try_from(y).unwrap(),
            )
            .map(|(x, y)| vec![i128::from(x), i128::from(y)]),
            _ => panic!("bad function or arguments: {line}"),
        };
        match (*error, actual) {
            ("-", Ok(values)) => assert_eq!(
                values.get(index),
                Some(&expected.parse::<i128>().unwrap()),
                "{line}"
            ),
            ("no_value", Err(Error::NoValue { .. })) => errors += 1,
            (wanted, Err(Error::InvalidInput { name, .. })) => {
                assert_eq!(wanted.strip_prefix("invalid:"), Some(name), "{line}");
                errors += 1;
            }
            (_, result) => panic!("unexpected result {result:?}: {line}"),
        }
        rows += 1;
    }
    assert!(rows > 100 && errors >= 20);
}

#[test]
fn complete_small_solution_sets() {
    for n in 2_u64..=30 {
        if n.isqrt().pow(2) == n {
            continue;
        }
        let bound = pell(n).unwrap().1;
        for c in -5_i64..=5 {
            if c == 0 || c.unsigned_abs().pow(2) >= n {
                continue;
            }
            let mut expected = Vec::new();
            for y in 1..=bound {
                let value = i128::from(n) * i128::from(y).pow(2) + i128::from(c);
                let value = u128::try_from(value).unwrap();
                let x = value.isqrt();
                if x * x == value && gcd(u64::try_from(x).unwrap(), y) == 1 {
                    expected.push((u64::try_from(x).unwrap(), y));
                }
            }
            let mut actual = [(0, 0); 16];
            let count = pell_general(n, c, &mut actual).unwrap();
            assert_eq!(&actual[..count], expected, "n={n}, c={c}");
        }
    }
}
