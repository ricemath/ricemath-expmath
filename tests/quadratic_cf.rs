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
        assert!(
            new.iter()
                .skip(1)
                .take(period)
                .zip(old.iter())
                .all(|(&a, &b)| u64::try_from(a) == Ok(b))
        );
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
            match (
                u64::try_from(x * x + u128::from(n) * y * y),
                u64::try_from(2 * x * y),
            ) {
                (Ok(px), Ok(py)) => assert_eq!(pell(n), Ok((px, py))),
                _ => assert!(matches!(
                    pell(n),
                    Err(ricemath_expmath::Error::NoValue { .. })
                )),
            }
        }
    }
}

#[test]
fn replay_exact_rows_and_errors() {
    use ricemath_expmath::Error;
    let mut rows = 0;
    let mut errors = 0;
    for line in include_str!("data/quadratic_cf.tsv").lines() {
        if line.starts_with('#') || line.starts_with("function\t") {
            continue;
        }
        let cols: Vec<_> = line.split('\t').collect();
        let [function, _, args, index, error, expected, "0", "0", "-"] = cols.as_slice() else {
            panic!("bad row: {line}");
        };
        let args: Vec<i128> = args.split(',').map(|x| x.parse().unwrap()).collect();
        let index: usize = index.parse().unwrap();
        let actual = match (*function, args.as_slice()) {
            ("quadratic_cf", &[p, q, d, slots]) => {
                let mut terms = vec![i64::MIN; usize::try_from(slots).unwrap()];
                quadratic_cf(
                    i64::try_from(p).unwrap(),
                    i64::try_from(q).unwrap(),
                    u64::try_from(d).unwrap(),
                    &mut terms,
                )
                .map(|(pre, period)| {
                    assert!(terms.iter().skip(pre + period).all(|&a| a == i64::MIN));
                    let mut out = vec![
                        i128::try_from(pre).unwrap(),
                        i128::try_from(period).unwrap(),
                    ];
                    out.extend(terms.into_iter().take(pre + period).map(i128::from));
                    out
                })
            }
            ("pell_negative", &[n]) => pell_negative(u64::try_from(n).unwrap())
                .map(|(x, y)| vec![i128::from(x), i128::from(y)]),
            ("pell_nth", &[n, k]) => pell_nth(u64::try_from(n).unwrap(), u32::try_from(k).unwrap())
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
    assert!(rows > 150 && errors >= 20);
}

#[test]
fn signed_prefixes_and_unused_slots() {
    for (p, q, d) in [(1, -2, 5), (-5, -3, 7), (7, -1, 2), (0, 1, 151)] {
        let mut long = [i64::MIN; 100];
        let lengths = quadratic_cf(p, q, d, &mut long).unwrap();
        for size in 0..=long.len() {
            let mut short = vec![i64::MIN; size];
            assert_eq!(quadratic_cf(p, q, d, &mut short), Ok(lengths));
            assert!(short.iter().eq(long.iter().take(size)));
        }
    }
}

#[test]
fn pell_power_recurrence() {
    for n in [2_u64, 3, 5, 7, 13, 61] {
        let (x1, y1) = pell(n).unwrap();
        for k in 1..=30 {
            let Ok((x, y)) = pell_nth(n, k) else { break };
            let (x, y) = (u128::from(x), u128::from(y));
            assert_eq!(x * x - u128::from(n) * y * y, 1);
            let nx = u128::from(x1) * x + u128::from(n) * u128::from(y1) * y;
            let ny = u128::from(x1) * y + u128::from(y1) * x;
            match (u64::try_from(nx), u64::try_from(ny)) {
                (Ok(nx), Ok(ny)) => assert_eq!(pell_nth(n, k + 1), Ok((nx, ny))),
                _ => assert!(matches!(
                    pell_nth(n, k + 1),
                    Err(ricemath_expmath::Error::NoValue { .. })
                )),
            }
        }
    }
}
