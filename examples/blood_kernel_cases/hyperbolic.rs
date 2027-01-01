//! Exact reference rows for exponential-minus-one and hyperbolic functions.
//! Every result is the public `libm` export; `expo2` is replayed by the locked oracle.
use std::io::{self, Write};

const NAMES: [&str; 8] = [
    "expm1", "expm1f", "cosh", "coshf", "sinh", "sinhf", "tanh", "tanhf",
];

fn evaluate(name: &str, x: u64) -> io::Result<u64> {
    let a = f32::from_bits(u32::try_from(x & 0xffff_ffff).map_err(io::Error::other)?);
    let b = f64::from_bits(x);
    Ok(match name {
        "expm1" => libm::expm1(b).to_bits(),
        "expm1f" => u64::from(libm::expm1f(a).to_bits()),
        "cosh" => libm::cosh(b).to_bits(),
        "coshf" => u64::from(libm::coshf(a).to_bits()),
        "sinh" => libm::sinh(b).to_bits(),
        "sinhf" => u64::from(libm::sinhf(a).to_bits()),
        "tanh" => libm::tanh(b).to_bits(),
        "tanhf" => u64::from(libm::tanhf(a).to_bits()),
        _ => return Err(io::Error::other("unknown hyperbolic function")),
    })
}

// Branch words read from locked libm 0.2.16; f64 entries are high words.
fn thresholds(name: &str) -> &'static [u64] {
    match name {
        "expm1" => &[
            0x4043_687a,
            0x3fd6_2e42,
            0x3ff0_a2b2,
            0x3c90_0000,
            0x0010_0000,
        ],
        "expm1f" => &[
            0x4195_b844,
            0x7f80_0000,
            0x42b1_7217,
            0x3eb1_7218,
            0x3f85_1592,
            0x3300_0000,
            0x0080_0000,
        ],
        "cosh" => &[0x3fe6_2e42, 0x3e50_0000, 0x4086_2e42],
        "coshf" => &[0x3f31_7217, 0x3980_0000, 0x42b1_7217],
        "sinh" => &[0x4086_2e42, 0x3ff0_0000, 0x3e50_0000],
        "sinhf" => &[0x42b1_7217, 0x3f80_0000, 0x3980_0000],
        "tanh" => &[0x3fe1_93ea, 0x4034_0000, 0x3fd0_58ae, 0x0010_0000],
        "tanhf" => &[0x3f0c_9f54, 0x4120_0000, 0x3e82_c578, 0x0080_0000],
        _ => &[],
    }
}

// Inclusive range of the fixed sequence for each function.
fn range(name: &str) -> (f64, f64) {
    match name {
        "expm1" => (-60.0, 720.0),
        "expm1f" => (-30.0, 92.0),
        "cosh" | "sinh" => (-712.0, 712.0),
        "coshf" | "sinhf" => (-90.0, 90.0),
        "tanh" => (-22.0, 22.0),
        _ => (-11.0, 11.0),
    }
}

fn to_single(v: f64) -> f32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "correctly rounded narrowing is the intended conversion"
    )]
    let single = v as f32;
    single
}

fn encode(single: bool, v: f64) -> u64 {
    if single {
        u64::from(to_single(v).to_bits())
    } else {
        v.to_bits()
    }
}

fn inputs(name: &str) -> io::Result<Vec<u64>> {
    let single = name.ends_with('f');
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
    let mut cases = Vec::new();
    for bits in [0, 1, sub, normal, one, max, inf, nan, inf + 1] {
        for s in [0, sign] {
            cases.push(bits | s);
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
                    cases.push(adjacent | s);
                }
            }
        }
    }
    // Overflow and reduction boundaries: every multiple of ln 2 with neighbours,
    // the exp overflow threshold and the quarter point of the expm1 k = 1 branch.
    let ln2 = core::f64::consts::LN_2;
    let (lo, hi) = range(name);
    let mut k = (lo / ln2).floor();
    while k * ln2 <= hi {
        let centre = encode(single, k * ln2);
        for adjacent in [centre.wrapping_sub(1), centre, centre + 1] {
            cases.push(adjacent);
        }
        k += 1.0;
    }
    for v in [
        709.782_712_893_384,
        88.722_839_052_068_35,
        -0.25,
        0.25,
        0.5,
        -0.5,
        20.0,
        -20.0,
        10.0,
        -10.0,
    ] {
        let c = encode(single, v);
        for adjacent in [c - 1, c, c + 1] {
            for s in [0, sign] {
                cases.push(adjacent | s);
            }
        }
    }
    cases.extend(tiny(single, sign)?);
    cases.extend(sequence(single, lo, hi));
    Ok(cases)
}

fn tiny(single: bool, sign: u64) -> io::Result<Vec<u64>> {
    let mut cases = Vec::new();
    // Tiny inputs: powers of two down through the subnormal range.
    let (low_exp, step) = if single { (149u32, 3usize) } else { (1074, 17) };
    for e in (1..=low_exp).step_by(step) {
        let v = 2f64.powi(-i32::try_from(e).map_err(io::Error::other)?);
        let c = encode(single, v);
        for s in [0, sign] {
            cases.push(c | s);
        }
    }
    Ok(cases)
}

fn sequence(single: bool, lo: f64, hi: f64) -> Vec<u64> {
    let mut cases = Vec::new();
    // A fixed xorshift sequence with a fixed start: no RNG or runtime seed.
    let mut state = 0x243f_6a88_85a3_08d3u64;
    for _ in 0..2048 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let unit = f64::from_bits(0x3ff0_0000_0000_0000 | (state >> 12)) - 1.0;
        cases.push(encode(single, lo + unit * (hi - lo)));
    }
    cases
}

pub(super) fn emit(out: &mut impl Write) -> io::Result<()> {
    for name in NAMES {
        for (index, x) in inputs(name)?.into_iter().enumerate() {
            let result = evaluate(name, x)?;
            writeln!(out, "Hyper\t{name}\t{index}\t{x}\t0\t0\t{result}\tbits")?;
        }
    }
    Ok(())
}
