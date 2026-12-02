//! Exact fixture replay and residual properties for integer kernels and solutions.
use ricemath_expmath::Error;
use ricemath_expmath::lll::{integer_kernel, solve_integer};

#[test]
fn validation_precedes_computation() {
    assert!(matches!(
        integer_kernel(&[], 0, &mut []),
        Err(Error::InvalidInput { name: "cols", .. })
    ));
    assert!(matches!(
        solve_integer(&[1], 1, &[1], &mut []),
        Err(Error::InvalidInput { name: "x", .. })
    ));
}

struct Row {
    function: String,
    case: String,
    args: Vec<i64>,
    error: String,
    result: Vec<i64>,
}

fn ints(s: &str) -> Vec<i64> {
    if s == "-" {
        Vec::new()
    } else {
        s.split(',').map(|v| v.parse().unwrap()).collect()
    }
}

fn rows() -> Vec<Row> {
    include_str!("data/kernel.tsv")
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
        .map(|s| {
            let f: Vec<_> = s.split('\t').collect();
            Row {
                function: f[0].to_owned(),
                case: f[1].to_owned(),
                args: ints(f[2]),
                error: f[3].to_owned(),
                result: ints(f[4]),
            }
        })
        .collect()
}

fn run(r: &Row) -> Result<Vec<i64>, Error> {
    let cols = usize::try_from(r.args[0]).unwrap();
    let count = usize::try_from(r.args[1]).unwrap();
    let len = usize::try_from(r.args[2]).unwrap();
    let end = (3 + count.saturating_mul(cols)).min(r.args.len());
    let a = &r.args[3..end];
    let mut out = vec![99; len];
    if r.function == "integer_kernel" {
        let d = integer_kernel(a, cols, &mut out)?;
        out.insert(0, i64::try_from(d).unwrap());
    } else {
        solve_integer(a, cols, &r.args[end..], &mut out)?;
    }
    Ok(out)
}

#[test]
fn replay_every_row() {
    let all = rows();
    assert!(all.len() >= 60);
    for r in all {
        match (r.error.as_str(), run(&r)) {
            ("-", Ok(v)) => assert_eq!(v, r.result, "{} {}", r.function, r.case),
            ("no_value", Err(Error::NoValue { .. })) => {}
            (e, Err(Error::InvalidInput { name, .. })) => {
                assert_eq!(e, format!("invalid:{name}"), "{} {}", r.function, r.case);
            }
            (e, g) => panic!("{} {}: expected {e}, got {g:?}", r.function, r.case),
        }
    }
}

fn product(a: &[i64], cols: usize, x: &[i64]) -> Vec<i128> {
    a.chunks(cols)
        .map(|r| {
            r.iter()
                .zip(x)
                .map(|(&v, &w)| i128::from(v) * i128::from(w))
                .sum()
        })
        .collect()
}

#[test]
fn residuals_translates_and_permuted_equations() {
    let mut seen = 0;
    for r in rows()
        .iter()
        .filter(|r| r.error == "-" && r.function == "integer_kernel")
    {
        let cols = usize::try_from(r.args[0]).unwrap();
        let count = usize::try_from(r.args[1]).unwrap();
        let a = &r.args[3..3 + count * cols];
        let mut k = vec![99; cols * cols + 2];
        let d = integer_kernel(a, cols, &mut k).unwrap();
        for v in k[..d * cols].chunks(cols) {
            assert_eq!(product(a, cols, v), vec![0; count]);
        }
        assert!(k[d * cols..].iter().all(|&v| v == 0));
        let reversed: Vec<_> = a.chunks(cols).rev().flatten().copied().collect();
        let mut other = vec![99; k.len()];
        assert_eq!(integer_kernel(&reversed, cols, &mut other), Ok(d));
        assert_eq!(other, k, "{}", r.case);
        let chosen: Vec<_> = (0..cols).map(|j| i64::try_from(j).unwrap() - 2).collect();
        let rhs = product(a, cols, &chosen);
        if rhs.iter().any(|v| v.abs() > 1 << 20) {
            continue;
        }
        let b: Vec<_> = rhs.iter().map(|&v| i64::try_from(v).unwrap()).collect();
        let mut x = vec![99; cols + 2];
        solve_integer(a, cols, &b, &mut x).unwrap();
        assert_eq!(product(a, cols, &x), rhs);
        assert_eq!(&x[cols..], &[0, 0]);
        for v in k[..d * cols].chunks(cols) {
            let translated: Vec<_> = x.iter().zip(v).map(|(&u, &w)| u + w).collect();
            assert_eq!(product(a, cols, &translated), rhs);
        }
        seen += 1;
    }
    assert!(seen >= 15);
}
