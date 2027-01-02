//! Exact reference rows for the sine, cosine, tangent and hypotenuse functions.
//! Every result is the public `libm` export, so the bits are computed outside Blood.
use std::io::{self, Write};

const NAMES: [&str; 8] = [
    "cos", "cosf", "sin", "sinf", "tan", "tanf", "hypot", "hypotf",
];

fn evaluate(name: &str, x: u64, y: u64) -> io::Result<u64> {
    let low = |v: u64| f32::from_bits((v & 0xffff_ffff) as u32);
    let (a, b) = (f64::from_bits(x), f64::from_bits(y));
    Ok(match name {
        "cos" => libm::cos(a).to_bits(),
        "sin" => libm::sin(a).to_bits(),
        "tan" => libm::tan(a).to_bits(),
        "hypot" => libm::hypot(a, b).to_bits(),
        "cosf" => u64::from(libm::cosf(low(x)).to_bits()),
        "sinf" => u64::from(libm::sinf(low(x)).to_bits()),
        "tanf" => u64::from(libm::tanf(low(x)).to_bits()),
        "hypotf" => u64::from(libm::hypotf(low(x), low(y)).to_bits()),
        _ => return Err(io::Error::other("unknown trigonometric function")),
    })
}

// Branch words read from locked libm 0.2.16; f64 entries are high words.
fn thresholds(name: &str) -> &'static [u64] {
    match name {
        "cos" | "sin" | "tan" => &[
            0x3e40_0000,
            0x3e46_a09e,
            0x3e50_0000,
            0x3fe9_21fb,
            0x4003_8000,
            0x4139_21fb,
            0x4139_21fc,
            0x7ff0_0000,
            0x0010_0000,
        ],
        "hypot" => &[0x7ff0_0000, 0x5fd0_0000, 0x2330_0000, 0x0010_0000],
        "hypotf" => &[0x7f80_0000, 0x6c00_0000, 0x2000_0000, 0x0080_0000],
        _ => &[
            0x3980_0000,
            0x39ff_ffff,
            0x3f49_0fda,
            0x4016_cbe3,
            0x407b_53d1,
            0x40af_eddf,
            0x40e2_31d5,
            0x7f80_0000,
            0x0080_0000,
            0x4a80_0000,
        ],
    }
}

fn range(name: &str) -> (f64, f64) {
    match name {
        "hypot" => (-1.0e154, 1.0e154),
        "hypotf" => (-1.0e19, 1.0e19),
        _ => (-1.0e5, 1.0e5),
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "this is the one rounding of a `_f32` row"
)]
fn encode(single: bool, v: f64) -> u64 {
    if single {
        u64::from((v as f32).to_bits())
    } else {
        v.to_bits()
    }
}

/// Exponent of a power of two as a float scale; the range is far inside `i16`.
fn pow2(e: i32) -> f64 {
    2f64.powi(e)
}

fn special_words(name: &str, single: bool) -> Vec<u64> {
    let (sign, one, max, inf, nan, sub, normal) = if single {
        (
            0x8000_0000u64,
            0x3f80_0000u64,
            0x7f7f_ffffu64,
            0x7f80_0000u64,
            0x7fc0_0001u64,
            0x007f_ffffu64,
            0x0080_0000u64,
        )
    } else {
        (
            0x8000_0000_0000_0000,
            0x3ff0_0000_0000_0000,
            0x7fef_ffff_ffff_ffff,
            0x7ff0_0000_0000_0000,
            0x7ff8_0000_0000_0001,
            0x000f_ffff_ffff_ffff,
            0x0010_0000_0000_0000,
        )
    };
    let mut words = Vec::new();
    for bits in [0, 1, sub, normal, one, max, inf, nan, inf + 1] {
        for s in [0, sign] {
            words.push(bits | s);
        }
    }
    for word in thresholds(name) {
        let fulls = if single {
            vec![*word]
        } else {
            vec![word << 32, (word << 32) | 0xffff_ffff]
        };
        for full in fulls {
            for adjacent in [full - 1, full, full + 1] {
                for s in [0, sign] {
                    words.push(adjacent | s);
                }
            }
        }
    }
    words
}

fn sign_bit(single: bool) -> u64 {
    if single {
        0x8000_0000
    } else {
        0x8000_0000_0000_0000
    }
}

/// Multiples of pi/2 exercise every quadrant of the reduction, with neighbours.
fn reduction_words(single: bool, lo: f64, hi: f64) -> Vec<u64> {
    let mut words = Vec::new();
    let mut k = (lo.max(-2000.0) / core::f64::consts::FRAC_PI_2).ceil();
    while k * core::f64::consts::FRAC_PI_2 <= hi.min(2000.0) {
        let c = encode(single, k * core::f64::consts::FRAC_PI_2);
        for adjacent in [c.wrapping_sub(1), c, c + 1] {
            words.push(adjacent);
        }
        k += 1.0;
    }
    for v in [1.0e9, 1.0e15, 1.0e22, 1.0e100, 1.0e300, 5.0e8, 1.0e6] {
        let c = encode(single, v);
        for s in [0, sign_bit(single)] {
            words.push(c | s);
        }
    }
    words
}

fn pair_cases(single: bool, words: &[u64]) -> Vec<(u64, u64)> {
    let sign = sign_bit(single);
    let mut cases: Vec<(u64, u64)> = Vec::new();
    // Unequal magnitudes: every power-of-two ratio near the scaling and skip thresholds.
    let exps: Vec<i32> = if single {
        (-149..=127).step_by(7).collect()
    } else {
        (-1074..=1023).step_by(53).collect()
    };
    for &e in &exps {
        for &f in &exps {
            if (e - f).abs() > 80 && (e + f) % 3 != 0 {
                continue;
            }
            let (a, b) = (pow2(e), 1.5 * pow2(f));
            cases.push((encode(single, a), encode(single, b) | sign));
        }
    }
    for (i, &w) in words.iter().enumerate() {
        if let Some(&other) = words.get((i * 7 + 3) % words.len()) {
            cases.push((w, other));
        }
        cases.push((w, encode(single, 3.0)));
        cases.push((encode(single, 4.0), w));
        cases.push((w, w));
    }
    cases
}

fn tiny_cases(single: bool) -> Vec<(u64, u64)> {
    let sign = sign_bit(single);
    let (low_exp, step) = if single { (149i32, 3usize) } else { (1074, 17) };
    let mut cases = Vec::new();
    // Tiny inputs: powers of two down through the subnormal range.
    for e in (1..=low_exp).step_by(step) {
        let c = encode(single, pow2(-e));
        for s in [0, sign] {
            cases.push((c | s, 0));
        }
    }
    cases
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the scale is in [-100, 100) by construction"
)]
fn scale_exp(u: f64) -> i32 {
    (u * 200.0) as i32 - 100
}

fn inputs(name: &str) -> Vec<(u64, u64)> {
    let single = name.ends_with('f');
    let pair = name.starts_with("hypot");
    let mut words = special_words(name, single);
    let (lo, hi) = range(name);
    if !pair {
        words.extend(reduction_words(single, lo, hi));
    }
    let mut cases = if pair {
        pair_cases(single, &words)
    } else {
        let mut c: Vec<(u64, u64)> = words.into_iter().map(|w| (w, 0)).collect();
        c.extend(tiny_cases(single));
        c
    };
    // A fixed xorshift sequence with a fixed start: no RNG or runtime seed.
    let mut state = 0x243f_6a88_85a3_08d3u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        f64::from_bits(0x3ff0_0000_0000_0000 | (state >> 12)) - 1.0
    };
    for _ in 0..2048 {
        let u = next();
        let x = encode(single, lo + u * (hi - lo));
        let y = if pair {
            // Hypot second operand spans magnitudes from tiny to huge relative to the first.
            let v = next();
            encode(single, (lo + v * (hi - lo)) * pow2(scale_exp(u)))
        } else {
            0
        };
        cases.push((x, y));
    }
    cases
}

pub(super) fn emit(out: &mut impl Write) -> io::Result<()> {
    for name in NAMES {
        for (index, (x, y)) in inputs(name).into_iter().enumerate() {
            let result = evaluate(name, x, y)?;
            writeln!(out, "Trig\t{name}\t{index}\t{x}\t{y}\t0\t{result}\tbits")?;
        }
    }
    Ok(())
}
