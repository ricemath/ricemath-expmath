//! Batch fixture replay and scalar lane equivalence.
mod common;

use common::{Case, Out, fl};
use ricemath_expmath::batch::series_reciprocal_batch;
use ricemath_expmath::pade::series_reciprocal;
use ricemath_expmath::{BatchError, Error, Float, batch_kernel, pade_eval, pade_eval_batch};

fn bits<T: Float>(v: T) -> u64 {
    v.to_f64().to_bits()
}

fn eval_lanes<T: Float>(num: &[T], den: &[T], x: &[T]) -> Vec<Result<T, Error>> {
    let mut out = vec![Ok(T::ZERO); x.len()];
    pade_eval_batch(num, den, x, &mut out).unwrap();
    for (&point, &got) in x.iter().zip(&out) {
        assert_eq!(got.map(bits), pade_eval(num, den, point).map(bits));
    }
    out
}

fn eval<T: Float>(c: &Case) -> Result<Vec<Out>, Error> {
    let (l, m) = (c.size(0), c.size(1));
    let num = c.floats::<T>(2, 3 + l);
    let den = c.floats::<T>(3 + l, 4 + l + m);
    let x = c.arg::<T>(4 + l + m);
    for n in [0, 1, 63, 64, 65, 200] {
        eval_lanes(&num, &den, &vec![x; n]);
    }
    Ok(vec![fl(eval_lanes(&num, &den, &[x])[0]?)])
}

fn reciprocal_lanes<T: Float>(inputs: &[&[T]], n: usize) -> Vec<Result<Vec<T>, Error>> {
    let mut outputs = vec![vec![T::ZERO; n]; inputs.len()];
    let mut refs: Vec<_> = outputs.iter_mut().map(Vec::as_mut_slice).collect();
    let mut status = vec![Ok(()); inputs.len()];
    series_reciprocal_batch(inputs, &mut refs, &mut status).unwrap();
    inputs
        .iter()
        .zip(outputs)
        .zip(status)
        .map(|((&f, values), got)| {
            let mut expected = vec![T::ZERO; n];
            assert_eq!(got, series_reciprocal(f, &mut expected));
            assert_eq!(
                values.iter().copied().map(bits).collect::<Vec<_>>(),
                expected.into_iter().map(bits).collect::<Vec<_>>()
            );
            got.map(|()| values)
        })
        .collect()
}

fn reciprocal<T: Float>(f: &[T], n: usize) -> Result<Vec<T>, Error> {
    for count in [0, 1, 63, 64, 65, 200] {
        reciprocal_lanes(&vec![f; count], n);
    }
    reciprocal_lanes(&[f], n).pop().unwrap()
}

fn series_rows<T: Float>(text: &str) {
    let mut rows = 0;
    for row in text
        .lines()
        .filter(|s| s.starts_with("series_reciprocal\t"))
    {
        let fields: Vec<_> = row.split('\t').collect();
        let mut args = fields[2].split(',');
        let n = args.next().unwrap().parse().unwrap();
        let f: Vec<_> = args.map(|s| T::from_f64(s.parse().unwrap())).collect();
        match (fields[4], reciprocal(&f, n)) {
            ("-", Ok(values)) => {
                let i: usize = fields[3].parse().unwrap();
                let [o, scale, k, x] =
                    [fields[5], fields[6], fields[7], fields[8]].map(|s| s.parse::<f64>().unwrap());
                let y = values[i].to_f64();
                let bound = k * T::EPSILON.to_f64() * scale;
                assert!((y - o).abs() <= bound);
                assert!((y - x).abs() <= bound + (x - o).abs());
            }
            ("no_value", Err(Error::NoValue { .. })) => (),
            (e, Err(Error::InvalidInput { name, .. })) => assert_eq!(e, format!("invalid:{name}")),
            (e, got) => panic!("expected {e}, got {got:?}"),
        }
        rows += 1;
    }
    assert!(rows > 0);
}

#[test]
fn fixture_lanes_match_scalar_bits_and_errors() {
    // Given oracle rows, when batched at chunk boundaries, then scalar bits and O/X bounds hold.
    for report in [
        common::replay::<f64, _>("pade_eval", eval::<f64>),
        common::replay::<f32, _>("pade_eval", eval::<f32>),
    ] {
        assert!(report.unwrap().rows > 0);
    }
    series_rows::<f64>(include_str!("data/series.tsv"));
    series_rows::<f32>(include_str!("data/series_f32.tsv"));
    assert_eq!(batch_kernel(), "scalar");
}

fn isolation<T: Float>() {
    let nan = T::from_f64(f64::NAN);
    let inf = T::from_f64(f64::INFINITY);
    eval_lanes(
        &[T::ONE],
        &[T::ONE, -T::ONE],
        &[T::ZERO, nan, T::ZERO, inf, T::ONE, T::ZERO],
    );
    let good = [T::ONE, T::ONE];
    for bad in [[T::ZERO, T::ONE], [nan, T::ONE], [inf, T::ONE]] {
        reciprocal_lanes(&[&good, &bad, &good], 2);
    }
}

#[test]
fn exceptional_lanes_are_independent() {
    // Given one invalid lane, when evaluated, then its neighbors still match scalar calls.
    isolation::<f64>();
    isolation::<f32>();
}

fn wrong_length(result: Result<(), BatchError>, name: &'static str, actual: usize) {
    let e = result.unwrap_err();
    assert_eq!((e.name, e.expected, e.actual), (name, 2, actual));
}

#[test]
fn wrong_lengths_write_nothing() {
    // Given each length mismatch, when called, then its typed error precedes every write.
    for n in [0, 1, 3] {
        let mut out = vec![Ok(7.0_f64); n];
        wrong_length(
            pade_eval_batch(&[1.0], &[1.0], &[0.0; 2], &mut out),
            "out",
            n,
        );
        assert!(out.iter().all(|v| v.map(bits) == Ok(bits(7.0))));
    }
    for n in 0..=3 {
        for results_len in 0..=3 {
            if n == 2 && results_len == 2 {
                continue;
            }
            let mut values = vec![[7.0_f64; 2]; n];
            let mut refs: Vec<_> = values.iter_mut().map(|v| &mut v[..]).collect();
            let mut results = vec![Ok(()); results_len];
            let (name, actual) = if n == 2 {
                ("results", results_len)
            } else {
                ("out", n)
            };
            wrong_length(
                series_reciprocal_batch(&[&[1.0; 2][..]; 2], &mut refs, &mut results),
                name,
                actual,
            );
            assert!(values.iter().flatten().all(|&v| bits(v) == bits(7.0)));
            assert_eq!(results, vec![Ok(()); results_len]);
        }
    }
}

#[test]
fn batch_spec_references_reject_missing_evidence() {
    // Given scalar references, when evidence is missing, then the spec checker rejects them.
    let result = std::process::Command::new("python3")
        .args(["-I", "-c", r"
import pathlib
import runpy
from unittest.mock import patch

check = runpy.run_path('tools/check_specs.py')['check_fixture']
where = pathlib.Path('spec/batch.yaml')
parts = ['cases.tsv', 'pade_eval']
assert not check(where, parts, ['batch_kernel', 'pade_eval_batch', 'series_reciprocal_batch'], set())
assert check(where, parts, ['unknown_batch'], set())
assert check(pathlib.Path('spec/pade.yaml'), parts, ['pade_eval_batch'], set())
assert check(where, ['missing.tsv', 'pade_eval'], ['pade_eval_batch'], set())
assert check(where, ['cases.tsv', 'missing'], ['pade_eval_batch'], set())
original = check.__globals__['keys_of']
with patch.dict(check.__globals__, keys_of=lambda f: set() if f == '../data/series.tsv' else original(f)):
    assert check(where, parts, ['series_reciprocal_batch'], set())
read = pathlib.Path.read_text
with patch.object(pathlib.Path, 'read_text', lambda p, **kw: '' if p.name == 'batch.rs' else read(p, **kw)):
    assert 'exact scalar assertion' in check(where, parts, ['batch_kernel'], set())[0]
"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
}
