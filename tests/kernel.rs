//! Exact fixture replay and residual properties for integer kernels and solutions.
use ricemath_expmath::Error;
use ricemath_expmath::lll::{integer_kernel, solve_integer};

fn ints(s: &str) -> Vec<i64> {
    s.split(',')
        .filter(|v| *v != "-")
        .map(|v| v.parse().unwrap())
        .collect()
}

fn rows() -> impl Iterator<Item = [&'static str; 5]> {
    include_str!("data/kernel.tsv")
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
        .map(|s| s.split('\t').collect::<Vec<_>>().try_into().unwrap())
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
fn replay_every_row() {
    let mut seen = 0;
    let mut left_out = 0;
    for [function, case, args, error, result] in rows() {
        let args = ints(args);
        // A row whose size does not fit in usize (a 32-bit computer) is left out and counted.
        let (Ok(cols), Ok(count), Ok(len)) = (
            usize::try_from(args[0]),
            usize::try_from(args[1]),
            usize::try_from(args[2]),
        ) else {
            left_out += 1;
            continue;
        };
        let end = (3 + count.saturating_mul(cols)).min(args.len());
        let a = &args[3..end];
        let mut k = vec![99; len];
        let got = if function == "integer_kernel" {
            integer_kernel(a, cols, &mut k)
        } else {
            solve_integer(a, cols, &args[end..], &mut k).map(|()| 0)
        };
        let d = match (error, got) {
            ("-", Ok(d)) => {
                let expected = ints(result);
                let offset = usize::from(function == "integer_kernel");
                assert_eq!(k, expected[offset..], "{function} {case}");
                if offset == 0 {
                    continue;
                }
                assert_eq!(i64::try_from(d).unwrap(), expected[0]);
                d
            }
            ("no_value", Err(Error::NoValue { .. })) => continue,
            (e, Err(Error::InvalidInput { name, .. })) => {
                assert_eq!(e, format!("invalid:{name}"), "{function} {case}");
                continue;
            }
            (e, g) => panic!("{function} {case}: expected {e}, got {g:?}"),
        };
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
    // On a 64-bit computer every row fits usize, so no row may be left out.
    #[cfg(target_pointer_width = "64")]
    assert_eq!(left_out, 0);
}
