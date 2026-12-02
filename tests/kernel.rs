//! Exact fixture replay and residual properties for integer kernels and solutions.
use ricemath_expmath::Error;
use ricemath_expmath::lll::{integer_kernel, solve_integer};

fn ints(s: &str) -> Vec<i64> {
    if s == "-" {
        Vec::new()
    } else {
        s.split(',').map(|v| v.parse().unwrap()).collect()
    }
}

fn rows() -> impl Iterator<Item = [&'static str; 5]> {
    include_str!("data/kernel.tsv")
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
        .map(|s| s.split('\t').collect::<Vec<_>>().try_into().unwrap())
}

fn run(function: &str, args: &[i64]) -> Result<Vec<i64>, Error> {
    let cols = usize::try_from(args[0]).unwrap();
    let count = usize::try_from(args[1]).unwrap();
    let len = usize::try_from(args[2]).unwrap();
    let end = (3 + count.saturating_mul(cols)).min(args.len());
    let a = &args[3..end];
    let mut out = vec![99; len];
    if function == "integer_kernel" {
        let d = integer_kernel(a, cols, &mut out)?;
        out.insert(0, i64::try_from(d).unwrap());
    } else {
        solve_integer(a, cols, &args[end..], &mut out)?;
    }
    Ok(out)
}

#[test]
fn replay_every_row() {
    assert!(rows().count() >= 60);
    for [function, case, args, error, result] in rows() {
        match (error, run(function, &ints(args))) {
            ("-", Ok(v)) => assert_eq!(v, ints(result), "{function} {case}"),
            ("no_value", Err(Error::NoValue { .. })) => {}
            (e, Err(Error::InvalidInput { name, .. })) => {
                assert_eq!(e, format!("invalid:{name}"), "{function} {case}");
            }
            (e, g) => panic!("{function} {case}: expected {e}, got {g:?}"),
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
    for [_, case, args, _, _] in rows().filter(|r| r[0] == "integer_kernel" && r[3] == "-") {
        let args = ints(args);
        let cols = usize::try_from(args[0]).unwrap();
        let count = usize::try_from(args[1]).unwrap();
        let a = &args[3..3 + count * cols];
        let mut k = vec![99; cols * cols + 2];
        let d = integer_kernel(a, cols, &mut k).unwrap();
        for v in k[..d * cols].chunks(cols) {
            assert_eq!(product(a, cols, v), vec![0; count]);
        }
        assert!(k[d * cols..].iter().all(|&v| v == 0));
        let reversed: Vec<_> = a.chunks(cols).rev().flatten().copied().collect();
        let mut other = vec![99; k.len()];
        assert_eq!(integer_kernel(&reversed, cols, &mut other), Ok(d));
        assert_eq!(other, k, "{case}");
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
