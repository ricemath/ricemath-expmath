//! Truncated series: independent oracle replay and exact defining properties.
use ricemath_expmath::pade::{series_exp, series_log, series_reciprocal};
use ricemath_expmath::{Error, Float};

fn run<T: Float>(function: &str, f: &[T], out: &mut [T]) -> Result<(), Error> {
    match function {
        "series_reciprocal" => series_reciprocal(f, out),
        "series_exp" => series_exp(f, out),
        "series_log" => series_log(f, out),
        _ => panic!("unknown function {function}"),
    }
}

fn replay<T: Float>(data: &str) {
    let mut count = 0;
    let mut errors = 0;
    for line in data
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
    {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 9);
        let args: Vec<_> = fields[2].split(',').collect();
        let n: usize = args[0].parse().unwrap();
        let f: Vec<T> = args[1..]
            .iter()
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let mut out = vec![T::from_f64(7.0); n];
        let result = run(fields[0], &f, &mut out);
        match (fields[4], result) {
            ("-", Ok(())) => {
                let index: usize = fields[3].parse().unwrap();
                let o: f64 = fields[5].parse().unwrap();
                let scale: f64 = fields[6].parse().unwrap();
                let k: f64 = fields[7].parse().unwrap();
                let x: f64 = fields[8].parse().unwrap();
                let bound = k * T::EPSILON.to_f64() * scale;
                let y = out[index].to_f64();
                assert!(
                    (y - o).abs() <= bound,
                    "{} {} index {index}: {y} vs {o}, bound {bound}",
                    fields[0],
                    fields[1]
                );
                assert!(
                    (y - x).abs() <= bound + (x - o).abs(),
                    "route X {} {}",
                    fields[0],
                    fields[1]
                );
            }
            ("no_value", Err(Error::NoValue { .. })) => errors += 1,
            (e, Err(Error::InvalidInput { name, .. })) => {
                assert_eq!(e, format!("invalid:{name}"));
                errors += 1;
            }
            (e, got) => panic!("{} {}: expected {e}, got {got:?}", fields[0], fields[1]),
        }
        count += 1;
    }
    assert!(count > 200);
    assert!(errors >= 24);
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/series.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/series_f32.tsv"));
}

fn exact_properties<T: Float>() {
    for n in [1, 8, 16, 32] {
        let mut f = vec![T::ZERO; n];
        f[0] = T::ONE;
        if n > 1 {
            f[1] = -T::ONE;
        }
        let mut out = vec![T::ZERO; n];
        series_reciprocal(&f, &mut out).unwrap();
        assert!(
            out.iter()
                .all(|v| v.to_f64().to_bits() == 1.0_f64.to_bits())
        );
        f.fill(T::ZERO);
        series_exp(&f, &mut out).unwrap();
        assert_eq!(out[0].to_f64().to_bits(), 1.0_f64.to_bits());
        f[0] = T::ONE;
        series_log(&f, &mut out).unwrap();
        assert!(
            out.iter()
                .all(|v| v.to_f64().to_bits() == 0.0_f64.to_bits())
        );
    }
}

#[test]
fn route_p_exact() {
    exact_properties::<f64>();
    exact_properties::<f32>();
}

#[test]
fn unused_tail_and_validation_before_output() {
    for function in ["series_reciprocal", "series_exp", "series_log"] {
        let mut out = [7.0_f64; 2];
        assert!(matches!(
            run(function, &[1.0, f64::NAN], &mut out),
            Err(Error::InvalidInput { name: "f", .. })
        ));
        assert!(out.iter().all(|v| v.to_bits() == 7.0_f64.to_bits()));
        run(function, &[1.0, 0.0, f64::NAN], &mut out).unwrap();
        let mut single = [0.0_f64];
        run(function, &[1.0], &mut single).unwrap();
        assert_eq!(out[0].to_bits(), single[0].to_bits());
    }
}
