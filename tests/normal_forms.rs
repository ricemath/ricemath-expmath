//! Tests of the Hermite and Smith normal forms: replay of `tests/data/normal_forms.tsv` and route P.

use ricemath_expmath::Error;
use ricemath_expmath::lll::{hermite_normal_form, smith_normal_form};

const DATA: &str = include_str!("data/normal_forms.tsv");

struct Row {
    function: String,
    case: String,
    args: Vec<i64>,
    error: String,
    result: Vec<i64>,
}

fn ints(s: &str) -> Vec<i64> {
    if s == "-" || s.is_empty() {
        return Vec::new();
    }
    s.split(',').map(|x| x.parse().unwrap()).collect()
}

fn rows() -> Vec<Row> {
    DATA.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            Row {
                function: f[0].to_string(),
                case: f[1].to_string(),
                args: ints(f[2]),
                error: f[3].to_string(),
                result: ints(f[4]),
            }
        })
        .collect()
}

fn run(r: &Row) -> Result<Vec<i64>, Error> {
    let cols = usize::try_from(r.args[0]).unwrap();
    let mut a = r.args[1..].to_vec();
    let rows = a.len().checked_div(cols).unwrap_or(0);
    if r.function == "hermite_normal_form" {
        let rank = hermite_normal_form(&mut a, cols)?;
        let mut v = vec![i64::try_from(rank).unwrap()];
        v.extend(a);
        Ok(v)
    } else {
        let n = rows.min(cols) - usize::from(r.case == "diag_short");
        let mut d = vec![-1; n];
        let rank = smith_normal_form(&mut a, cols, &mut d)?;
        let mut v = vec![i64::try_from(rank).unwrap()];
        v.extend(d);
        Ok(v)
    }
}

#[test]
fn replay_every_row() {
    let all = rows();
    assert!(all.len() >= 80);
    let mut errs = 0;
    for r in &all {
        let got = run(r);
        match (r.error.as_str(), got) {
            ("-", Ok(v)) => assert_eq!(v, r.result, "{} {}", r.function, r.case),
            ("no_value", Err(Error::NoValue { .. })) => errs += 1,
            (e, Err(Error::InvalidInput { name, .. })) => {
                assert_eq!(e, format!("invalid:{name}"), "{} {}", r.function, r.case);
                errs += 1;
            }
            (e, g) => panic!("{} {}: expected {e}, got {g:?}", r.function, r.case),
        }
    }
    assert!(errs >= 16);
}

/// Determinant of a square matrix by fraction-free elimination in i128.
fn det(m: &[Vec<i128>]) -> i128 {
    let n = m.len();
    let mut m = m.to_vec();
    let (mut prev, mut sign) = (1_i128, 1_i128);
    for i in 0..n - 1 {
        if m[i][i] == 0 {
            let Some(s) = (i + 1..n).find(|&r| m[r][i] != 0) else {
                return 0;
            };
            m.swap(i, s);
            sign = -sign;
        }
        for r in i + 1..n {
            for c in i + 1..n {
                m[r][c] = (m[r][c] * m[i][i] - m[r][i] * m[i][c]) / prev;
            }
        }
        prev = m[i][i];
    }
    sign * m[n - 1][n - 1]
}

fn lcg(s: &mut u64) -> i64 {
    *s = s
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    i64::try_from((*s >> 33) % 13).unwrap() - 6
}

#[test]
fn square_nonsingular_pivots_and_diagonal_give_det() {
    let mut s = 7_u64;
    let mut seen = 0;
    for n in 2..=5_usize {
        for _ in 0..12 {
            let a: Vec<i64> = (0..n * n).map(|_| lcg(&mut s)).collect();
            let m: Vec<Vec<i128>> = a
                .chunks(n)
                .map(|r| r.iter().map(|&x| i128::from(x)).collect())
                .collect();
            let d = det(&m).abs();
            if d == 0 {
                continue;
            }
            seen += 1;
            let mut h = a.clone();
            assert_eq!(hermite_normal_form(&mut h, n), Ok(n));
            let pivots: i128 = (0..n).map(|i| i128::from(h[i * n + i])).product();
            assert_eq!(pivots, d);
            let mut dg = vec![0; n];
            assert_eq!(smith_normal_form(&mut a.clone(), n, &mut dg), Ok(n));
            assert_eq!(dg.iter().map(|&x| i128::from(x)).product::<i128>(), d);
            for w in dg.windows(2) {
                assert_eq!(w[1] % w[0], 0);
            }
        }
    }
    assert!(seen >= 20);
}

#[test]
fn hermite_is_idempotent_and_row_permutation_invariant() {
    let mut s = 99_u64;
    for (rows, cols) in [(3_usize, 3_usize), (4, 3), (2, 5), (5, 4)] {
        for _ in 0..10 {
            let a: Vec<i64> = (0..rows * cols).map(|_| lcg(&mut s)).collect();
            let mut h = a.clone();
            let rank = hermite_normal_form(&mut h, cols).unwrap();
            let mut h2 = h.clone();
            assert_eq!(hermite_normal_form(&mut h2, cols), Ok(rank));
            assert_eq!(h, h2);
            let mut p = Vec::new();
            for r in (0..rows).rev() {
                p.extend_from_slice(&a[r * cols..(r + 1) * cols]);
            }
            let k = cols.min(p.len());
            p.rotate_left(k);
            assert_eq!(hermite_normal_form(&mut p, cols), Ok(rank));
            assert_eq!(h, p);
        }
    }
}
