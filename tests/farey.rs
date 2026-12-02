//! Farey neighbor and simplest-between behavior: fixture rows, route P, and argument errors.

use ricemath_expmath::Error;
use ricemath_expmath::rational::{farey_neighbors, simplest_between};

const ROWS: &str = include_str!("data/farey.tsv");

/// Parse `a/b` into `(a, b)`.
fn frac(text: &str) -> (i64, u32) {
    let (a, b) = text.split_once('/').expect("fraction has a slash");
    (
        a.parse().expect("numerator"),
        b.parse().expect("denominator"),
    )
}

/// Parse a comma list of integers.
fn ints(text: &str) -> Vec<i64> {
    text.split(',')
        .map(|v| v.parse().expect("integer"))
        .collect()
}

/// Yield `(function, args, result)` of every data row.
fn rows() -> impl Iterator<Item = (&'static str, &'static str, &'static str)> {
    ROWS.lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("function\t"))
        .map(|line| {
            let mut cols = line.split('\t');
            let _case = cols.next();
            let name = cols.next().expect("function column");
            let args = cols.next().expect("args column");
            let result = cols.next().expect("result column");
            (name, args, result)
        })
}

#[test]
fn fixture_rows_pass_exactly() {
    let mut seen = 0;
    for line in ROWS
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
    {
        let cols: Vec<&str> = line.split('\t').collect();
        let (function, args, result) = (cols[0], cols[2], cols[3]);
        seen += 1;
        if let Some(name) = result.strip_prefix("error:") {
            let got = if function == "farey_neighbors" {
                let v = ints(args);
                farey_neighbors(v[0], v[1].try_into().unwrap(), v[2].try_into().unwrap())
                    .map(|_| ())
            } else {
                let v = ints(args);
                simplest_between(
                    v[0],
                    v[1].try_into().unwrap(),
                    v[2],
                    v[3].try_into().unwrap(),
                )
                .map(|_| ())
            };
            match got {
                Err(Error::InvalidInput { name: got_name, .. }) => assert_eq!(got_name, name),
                other => panic!("{line}: expected error {name}, got {other:?}"),
            }
        } else if function == "farey_neighbors" {
            let v = ints(args);
            let (l, r) = result.split_once(' ').expect("two neighbors");
            let want = (frac(l), frac(r));
            let got = farey_neighbors(v[0], v[1].try_into().unwrap(), v[2].try_into().unwrap());
            assert_eq!(got, Ok(want), "{line}");
        } else {
            let v = ints(args);
            let got = simplest_between(
                v[0],
                v[1].try_into().unwrap(),
                v[2],
                v[3].try_into().unwrap(),
            );
            assert_eq!(got, Ok(frac(result)), "{line}");
        }
    }
    assert!(seen > 0, "fixture has rows");
}

#[test]
fn neighbors_satisfy_determinant_identities() {
    for (function, args, _result) in rows() {
        if function != "farey_neighbors" {
            continue;
        }
        let v = ints(args);
        let (p, q, n) = (v[0], v[1], v[2]);
        let Ok(((a, b), (c, d))) =
            farey_neighbors(p, u32::try_from(q).unwrap(), u32::try_from(n).unwrap())
        else {
            continue;
        };
        let (pi, qi) = (i128::from(p), i128::from(q));
        assert_eq!(pi * i128::from(b) - qi * i128::from(a), 1);
        assert_eq!(qi * i128::from(c) - pi * i128::from(d), 1);
        assert!(i64::from(b) + q > n && i64::from(d) + q > n);
        assert_eq!(
            simplest_between(a, b, c, d),
            Ok((p, u32::try_from(q).unwrap()))
        );
    }
}

#[test]
fn simplest_interval_and_symmetry() {
    assert_eq!(simplest_between(1, 3, 1, 2), Ok((2, 5)));
    assert_eq!(simplest_between(-1, 3, 1, 4), Ok((0, 1)));
    assert_eq!(simplest_between(3, 2, 2, 1), Ok((2, 1)));
    assert_eq!(simplest_between(1, 3, 2, 3), Ok((1, 2)));
    let value = simplest_between(2, 7, 1, 2).unwrap();
    assert_eq!(simplest_between(-1, 2, -2, 7), Ok((-value.0, value.1)));
}

#[test]
fn invalid_argument_order() {
    assert!(matches!(
        farey_neighbors(0, 0, 0),
        Err(Error::InvalidInput { name: "q", .. })
    ));
    assert!(matches!(
        farey_neighbors(2, 4, 4),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        farey_neighbors(1, 2, 1),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert!(matches!(
        simplest_between(1, 0, 2, 0),
        Err(Error::InvalidInput { name: "q1", .. })
    ));
    assert!(matches!(
        simplest_between(1, 2, 2, 0),
        Err(Error::InvalidInput { name: "q2", .. })
    ));
    assert!(matches!(
        simplest_between(i64::MAX, 2, 2, 1),
        Err(Error::InvalidInput { name: "p1", .. })
    ));
    assert!(matches!(
        simplest_between(2, 1, 1, 1),
        Err(Error::InvalidInput { name: "p2", .. })
    ));
}
