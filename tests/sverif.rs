//! Independent fresh-point replay and release contract witnesses.
mod common;
use common::Out;
use ricemath_expmath::{
    Error, Float, best_rational, cf_terms, cf_value, convergents, find_poly, identify_linear,
    lll_reduce, pade, pade_eval, pell, pslq, rational_within, sqrt_cf,
};
use ricemath_expmath::{lll as l, pade as p, quadratic as q, rational as r};

fn evaluate<T: Float>(name: &str, raw: &str) -> Result<Vec<Out>, Error> {
    let a: Vec<&str> = raw.split(',').collect();
    let i = |n: usize| a[n].parse::<i64>().unwrap();
    let u = |n: usize| a[n].parse::<u64>().unwrap();
    let s = |n: usize| a[n].parse::<usize>().unwrap();
    let f = |n: usize| T::from_f64(a[n].parse().unwrap());
    let ints = |start: usize| {
        a[start..]
            .iter()
            .map(|v| v.parse::<i64>().unwrap())
            .collect::<Vec<_>>()
    };
    Ok(match name {
        "cf_terms" => {
            let mut t = vec![0; s(1)];
            let (n, b) = cf_terms(f(0), &mut t)?;
            [
                vec![Out::from(n), Out::from(b)],
                t[..n].iter().map(|&v| Out::from(v)).collect(),
            ]
            .concat()
        }
        "convergents" => {
            let t = ints(0);
            let (mut p, mut q) = (vec![0; t.len()], vec![0; t.len()]);
            convergents(&t, &mut p, &mut q)?;
            p.into_iter().chain(q).map(Out::from).collect()
        }
        "cf_value" => vec![common::fl(cf_value::<T>(&ints(0))?)],
        "best_rational" | "rational_within" => {
            let (x, y) = if name == "best_rational" {
                best_rational(f(0), u32::try_from(u(1)).unwrap())?
            } else {
                rational_within(f(0), f(1))?
            };
            vec![Out::from(x), Out::from(y)]
        }
        "farey_neighbors" => {
            let ((x, y), (z, w)) = r::farey_neighbors(
                i(0),
                u32::try_from(u(1)).unwrap(),
                u32::try_from(u(2)).unwrap(),
            )?;
            vec![Out::from(x), Out::from(y), Out::from(z), Out::from(w)]
        }
        "simplest_between" => {
            let (x, y) = r::simplest_between(
                i(0),
                u32::try_from(u(1)).unwrap(),
                i(2),
                u32::try_from(u(3)).unwrap(),
            )?;
            vec![Out::from(x), Out::from(y)]
        }
        _ => return evaluate_quadratic::<T>(name, raw),
    })
}
fn evaluate_quadratic<T: Float>(name: &str, raw: &str) -> Result<Vec<Out>, Error> {
    let a: Vec<&str> = raw.split(',').collect();
    let i = |n: usize| a[n].parse::<i64>().unwrap();
    let u = |n: usize| a[n].parse::<u64>().unwrap();
    let s = |n: usize| a[n].parse::<usize>().unwrap();
    let pair = |(x, y): (u64, u64)| vec![Out::from(x), Out::from(y)];
    Ok(match name {
        "sqrt_cf" => {
            let mut t = vec![0; s(1)];
            let (a, n) = sqrt_cf(u(0), &mut t);
            [
                vec![Out::from(a), Out::from(n)],
                t[..n.min(t.len())].iter().map(|&v| Out::from(v)).collect(),
            ]
            .concat()
        }
        "pell" => pair(pell(u(0))?),
        "pell_negative" => pair(q::pell_negative(u(0))?),
        "pell_nth" => pair(q::pell_nth(u(0), u32::try_from(u(1)).unwrap())?),
        "pell_general_next" => pair(q::pell_general_next(u(0), u(1), u(2))?),
        "quadratic_cf" => {
            let mut t = vec![0; s(3)];
            let (a, b) = q::quadratic_cf(i(0), i(1), u(2), &mut t)?;
            [
                vec![Out::from(a), Out::from(b)],
                t[..(a + b).min(t.len())]
                    .iter()
                    .map(|&v| Out::from(v))
                    .collect(),
            ]
            .concat()
        }
        "pell_general" => {
            let mut t = vec![(0, 0); s(2)];
            let n = q::pell_general(u(0), i(1), &mut t)?;
            [
                vec![Out::from(n)],
                t[..n.min(t.len())].iter().flat_map(|&v| pair(v)).collect(),
            ]
            .concat()
        }
        _ => return evaluate_more::<T>(name, raw),
    })
}
fn evaluate_more<T: Float>(name: &str, raw: &str) -> Result<Vec<Out>, Error> {
    let a: Vec<&str> = raw.split(',').collect();
    let s = |n: usize| a[n].parse::<usize>().unwrap();
    let f = |n: usize| T::from_f64(a[n].parse().unwrap());
    let ints = |start: usize| {
        a[start..]
            .iter()
            .map(|v| v.parse::<i64>().unwrap())
            .collect::<Vec<_>>()
    };
    let floats = |start: usize| (start..a.len()).map(f).collect::<Vec<_>>();
    Ok(match name {
        "pade" => {
            let (mut n, mut d, mut w) =
                (vec![T::ZERO; s(0)], vec![T::ZERO; s(1)], vec![T::ZERO; 64]);
            pade(&floats(2), &mut n, &mut d, &mut w)?;
            n.into_iter().chain(d).map(common::fl).collect()
        }
        "pade_eval" => vec![common::fl(pade_eval(&[f(0), f(1)], &[f(2), f(3)], f(4))?)],
        "series_exp" | "series_log" | "series_reciprocal" => {
            let mut out = vec![T::ZERO; a.len()];
            let f = floats(0);
            match name {
                "series_exp" => p::series_exp(&f, &mut out)?,
                "series_log" => p::series_log(&f, &mut out)?,
                _ => p::series_reciprocal(&f, &mut out)?,
            }
            out.into_iter().map(common::fl).collect()
        }
        "pslq" | "find_poly" | "identify_linear" => {
            let mut rel = vec![0; 2];
            match name {
                "pslq" => {
                    pslq(&floats(0), 1000, 1000, &mut rel)?;
                }
                "find_poly" => {
                    find_poly(f(0), 1000, 1000, &mut rel)?;
                }
                _ => {
                    identify_linear(f(0), &[f(1)], 1000, 1000, &mut rel)?;
                }
            }
            rel.into_iter().map(Out::from).collect()
        }
        "lll_reduce" => {
            let mut b = ints(1);
            let n = lll_reduce(&mut b, s(0))?;
            [vec![Out::from(n)], b.into_iter().map(Out::from).collect()].concat()
        }
        "hermite_normal_form" | "smith_normal_form" => {
            let mut b = ints(1);
            let mut d = vec![0; 2];
            let n = if name == "hermite_normal_form" {
                l::hermite_normal_form(&mut b, s(0))?
            } else {
                l::smith_normal_form(&mut b, s(0), &mut d)?
            };
            [
                vec![Out::from(n)],
                if name == "hermite_normal_form" { b } else { d }
                    .into_iter()
                    .map(Out::from)
                    .collect(),
            ]
            .concat()
        }
        "integer_kernel" => {
            let b = ints(1);
            let mut k = vec![0; s(0) * s(0) + 2];
            let n = l::integer_kernel(&b, s(0), &mut k)?;
            [vec![Out::from(n)], k.into_iter().map(Out::from).collect()].concat()
        }
        "solve_integer" => {
            let b = ints(1);
            let mut x = vec![0; s(0) + 2];
            l::solve_integer(&b[..4], s(0), &b[4..], &mut x)?;
            x.into_iter().map(Out::from).collect()
        }
        _ => panic!("unknown function {name}"),
    })
}

fn fresh<T: Float>() {
    common::replay::<T, _>("cf_value", |c| {
        Ok(vec![common::fl(cf_value::<T>(&c.ints(0, c.len()))?)])
    })
    .unwrap();
    let (_, old) = common::cases::<T>().unwrap();
    let precision = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    let mut count = 0;
    for row in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .filter(|r| !r.starts_with('#'))
    {
        let fields: Vec<_> = row.split('\t').collect();
        let [ty, name, args, expected, scale, k, x] = fields.as_slice() else {
            panic!("bad row")
        };
        if *ty != precision {
            continue;
        }
        let inputs: Vec<f64> = args
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()).to_f64())
            .collect();
        assert!(
            !old.iter()
                .filter(|c| c.function == *name && c.len() == inputs.len())
                .any(|c| (0..c.len())
                    .all(|j| c.arg::<T>(j).to_f64().to_bits() == inputs[j].to_bits())),
            "existing input {name} {args}"
        );
        let got = evaluate::<T>(name, args).unwrap();
        let want: Vec<_> = expected.split(',').collect();
        assert_eq!(got.len(), want.len(), "{name} {args}");
        let scale: f64 = scale.parse().unwrap();
        let bound = k.parse::<f64>().unwrap() * T::EPSILON.to_f64() * scale;
        for (j, (g, w)) in got.iter().zip(want).enumerate() {
            match g {
                Out::I(v) => assert_eq!(*v, w.parse::<i128>().unwrap(), "{name} {args} [{j}]"),
                Out::F(v) => {
                    let o = w.parse::<f64>().unwrap();
                    if scale.to_bits() == 0 {
                        assert_eq!(v.to_bits(), o.to_bits(), "{name} {args}");
                    } else {
                        assert!(
                            (v - o).abs() <= bound,
                            "{name} {args} [{j}]: {v} oracle {o} bound {bound}"
                        );
                    }
                    if *x != "-" {
                        let x = x.split(',').nth(j).unwrap().parse::<f64>().unwrap();
                        assert!((v - x).abs() <= bound + (x - o).abs());
                    }
                }
            }
        }
        count += 1;
    }
    assert!(count >= 60, "fresh input coverage");
}
#[test]
fn fresh_f64() {
    fresh::<f64>();
}
#[test]
fn fresh_f32() {
    fresh::<f32>();
}

#[test]
fn signed_zero_cf_contract() {
    // Given negative zero, when expanded and reconstructed, then its sign is lost by integer terms.
    let mut t = [0; 4];
    let (n, done) = cf_terms(-0.0_f64, &mut t).unwrap();
    assert!(done);
    assert_eq!(
        cf_value::<f64>(&t[..n]).unwrap().to_bits(),
        0.0_f64.to_bits()
    );
}
