//! Exact reference rows for private inverse tangents and cube roots.
use std::io::{self, Write};

pub fn evaluate(name: &str, x: u64, y: u64) -> u64 {
    let single = name.ends_with('f');
    let a = if single { f32::from_bits(u32::try_from(x).unwrap()) } else { 0.0 };
    let b = if single { f32::from_bits(u32::try_from(y).unwrap()) } else { 0.0 };
    match name {
        "atan" => libm::atan(f64::from_bits(x)).to_bits(),
        "atanf" => u64::from(libm::atanf(a).to_bits()),
        "atan2" => libm::atan2(f64::from_bits(x), f64::from_bits(y)).to_bits(),
        "atan2f" => u64::from(libm::atan2f(a, b).to_bits()),
        "atanh" => libm::atanh(f64::from_bits(x)).to_bits(),
        "atanhf" => u64::from(libm::atanhf(a).to_bits()),
        "cbrt" => libm::cbrt(f64::from_bits(x)).to_bits(),
        "cbrtf" => u64::from(libm::cbrtf(a).to_bits()),
        _ => unreachable!(),
    }
}

// Branch words read from locked libm 0.2.16; f64 entries are high words.
pub fn thresholds(name: &str) -> &'static [u64] {
    match name {
        "atan" => &[0x44100000, 0x3fdc0000, 0x3e400000, 0x00100000, 0x3ff30000, 0x3fe60000, 0x40038000],
        "atanf" => &[0x4c800000, 0x3ee00000, 0x39800000, 0x00800000, 0x3f980000, 0x3f300000, 0x401c0000],
        "atan2" => &[0x3ff00000, 0x7ff00000, 0x43f00000, 0x3bf00000],
        "atan2f" => &[0x3f800000, 0x7f800000, 0x4c800000, 0x32800000],
        "atanh" => &[0x3fe00000, 0x3df00000, 0x00100000, 0x3ff00000],
        "atanhf" => &[0x3f000000, 0x2f800000, 0x00800000, 0x3f800000],
        "cbrt" => &[0x00100000, 0x7ff00000, 0x3ff00000, 0x40000000, 0x40100000],
        "cbrtf" => &[0x00800000, 0x7f800000],
        _ => unreachable!(),
    }
}

pub fn inputs(name: &str) -> Vec<(u64, u64)> {
    let single = name.ends_with('f');
    let binary = name.starts_with("atan2");
    let (sign, one, max, inf, nan, sub, normal) = if single {
        (0x80000000, 0x3f800000, 0x7f7fffff, 0x7f800000, 0x7fc00001, 0x007fffff, 0x00800000)
    } else {
        (0x8000000000000000, 0x3ff0000000000000, 0x7fefffffffffffff, 0x7ff0000000000000, 0x7ff8000000000001, 0x000fffffffffffff, 0x0010000000000000)
    };
    let mut cases = Vec::new();
    let mut specials = Vec::new();
    for bits in [0, 1, sub, normal, one, max, inf, nan, inf + 1] {
        for s in [0, sign] { specials.push(bits | s); }
    }
    for &x in &specials {
        if binary { for &y in &specials { cases.push((x, y)); } }
        else { cases.push((x, 0)); }
    }
    for word in thresholds(name) {
        let fulls = if single { vec![*word] } else { vec![word << 32, (word << 32) | 0xffffffff] };
        for full in fulls {
            for adjacent in [full - 1, full, full + 1] {
                for s in [0, sign] {
                    if binary {
                        for t in [0, sign] {
                            cases.push((adjacent | s, one | t));
                            cases.push((one | t, adjacent | s));
                        }
                    } else { cases.push((adjacent | s, 0)); }
                }
            }
        }
    }
    if name == "cbrt" {
        // Both rare nearest-rounding corrections, their scaled copies and neighbours.
        for value in [0x4009b78223aa307cu64, 0x401a202bfc89ddff, 0xf7f792b28f600000] {
            for bits in [value - 1, value, value + 1] {
                for s in [0, sign] { cases.push((bits ^ s, 0)); }
            }
        }
        // Exact powers of eight exercise the final integer rounding guard.
        for e in (3u64..2046).step_by(3) { cases.push((e << 52, 0)); }
    }
    // A fixed multiplicative sequence: no RNG or runtime seed. Alternate full exponent
    // coverage with the central domain. Every function gets 2048 additional rows.
    for i in 0..2048u32 {
        let bits = u64::from(i + 1).wrapping_mul(0x9e3779b97f4a7c15);
        let other = bits.rotate_left(29).wrapping_mul(0xd1b54a32d192ed03);
        let finite = |v: u64| if single { (v >> 32) & 0xff7fffff } else { v & 0xffefffffffffffff };
        let central = |v: u64| {
            if single { ((v >> 32) & 0x807fffff) | if i % 4 == 0 { 0x3e800000 } else { 0x3f800000 } }
            else { (v & 0x800fffffffffffff) | if i % 4 == 0 { 0x3fd0000000000000 } else { 0x3ff0000000000000 } }
        };
        let x = if i % 2 == 0 { central(bits) } else { finite(bits) };
        let y = if binary { if i % 2 == 0 { central(other) } else { finite(other) } } else { 0 };
        cases.push((x, y));
    }
    cases
}

pub fn emit(out: &mut impl Write) -> io::Result<()> {
    for name in ["atan", "atanf", "atan2", "atan2f", "atanh", "atanhf", "cbrt", "cbrtf"] {
        for (index, (x, y)) in inputs(name).into_iter().enumerate() {
            let result = evaluate(name, x, y);
            writeln!(out, "Inverse\t{name}\t{index}\t{x}\t{y}\t0\t{result}\tbits")?;
        }
    }
    Ok(())
}
