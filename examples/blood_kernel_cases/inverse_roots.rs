//! Exact reference rows for private inverse tangents and cube roots.
use std::io::{self, Write};

fn evaluate(name: &str, x: u64, y: u64) -> io::Result<u64> {
    let single = name.ends_with('f');
    let a = if single {
        f32::from_bits(u32::try_from(x).map_err(io::Error::other)?)
    } else {
        0.0
    };
    let b = if single {
        f32::from_bits(u32::try_from(y).map_err(io::Error::other)?)
    } else {
        0.0
    };
    Ok(match name {
        "atan" => libm::atan(f64::from_bits(x)).to_bits(),
        "atanf" => u64::from(libm::atanf(a).to_bits()),
        "atan2" => libm::atan2(f64::from_bits(x), f64::from_bits(y)).to_bits(),
        "atan2f" => u64::from(libm::atan2f(a, b).to_bits()),
        "atanh" => libm::atanh(f64::from_bits(x)).to_bits(),
        "atanhf" => u64::from(libm::atanhf(a).to_bits()),
        "cbrt" => libm::cbrt(f64::from_bits(x)).to_bits(),
        "cbrtf" => u64::from(libm::cbrtf(a).to_bits()),
        _ => return Err(io::Error::other("unknown inverse-root function")),
    })
}

// Branch words read from locked libm 0.2.16; f64 entries are high words.
fn thresholds(name: &str) -> &'static [u64] {
    match name {
        "atan" => &[
            0x4410_0000,
            0x3fdc_0000,
            0x3e40_0000,
            0x0010_0000,
            0x3ff3_0000,
            0x3fe6_0000,
            0x4003_8000,
        ],
        "atanf" => &[
            0x4c80_0000,
            0x3ee0_0000,
            0x3980_0000,
            0x0080_0000,
            0x3f98_0000,
            0x3f30_0000,
            0x401c_0000,
        ],
        "atan2" => &[0x3ff0_0000, 0x7ff0_0000, 0x43f0_0000, 0x3bf0_0000],
        "atan2f" => &[0x3f80_0000, 0x7f80_0000, 0x4c80_0000, 0x3280_0000],
        "atanh" => &[0x3fe0_0000, 0x3df0_0000, 0x0010_0000, 0x3ff0_0000],
        "atanhf" => &[0x3f00_0000, 0x2f80_0000, 0x0080_0000, 0x3f80_0000],
        "cbrt" => &[
            0x0010_0000,
            0x7ff0_0000,
            0x3ff0_0000,
            0x4000_0000,
            0x4010_0000,
        ],
        "cbrtf" => &[0x0080_0000, 0x7f80_0000],
        _ => &[],
    }
}

fn inputs(name: &str) -> Vec<(u64, u64)> {
    let single = name.ends_with('f');
    let binary = name.starts_with("atan2");
    let (sign, one, max, inf, nan, sub, normal) = if single {
        (
            0x8000_0000,
            0x3f80_0000,
            0x7f7f_ffff,
            0x7f80_0000,
            0x7fc0_0001,
            0x007f_ffff,
            0x0080_0000,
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
    let mut specials = Vec::new();
    for bits in [0, 1, sub, normal, one, max, inf, nan, inf + 1] {
        for s in [0, sign] {
            specials.push(bits | s);
        }
    }
    for &x in &specials {
        if binary {
            for &y in &specials {
                cases.push((x, y));
            }
        } else {
            cases.push((x, 0));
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
                    if binary {
                        for t in [0, sign] {
                            cases.push((adjacent | s, one | t));
                            cases.push((one | t, adjacent | s));
                        }
                    } else {
                        cases.push((adjacent | s, 0));
                    }
                }
            }
        }
    }
    if name == "cbrt" {
        // Both rare nearest-rounding corrections, their scaled copies and neighbours.
        for value in [
            0x4009_b782_23aa_307c_u64,
            0x401a_202b_fc89_ddff,
            0xf7f7_92b2_8f60_0000,
        ] {
            for bits in [value - 1, value, value + 1] {
                for s in [0, sign] {
                    cases.push((bits ^ s, 0));
                }
            }
        }
        // Exact powers of eight exercise the final integer rounding guard.
        for e in (3u64..2046).step_by(3) {
            cases.push((e << 52, 0));
        }
    }
    append_sequence(&mut cases, single, binary);
    // With two different NaN operands the payload of `x + y` is chosen by the
    // processor and compiler, not by the source: keep only pairs it cannot change.
    let is_nan = |v: u64| (v & !sign) > inf;
    cases.retain(|&(x, y)| !(binary && is_nan(x) && is_nan(y) && x != y));
    cases
}

pub(super) fn emit(out: &mut impl Write) -> io::Result<()> {
    for name in [
        "atan", "atanf", "atan2", "atan2f", "atanh", "atanhf", "cbrt", "cbrtf",
    ] {
        for (index, (x, y)) in inputs(name).into_iter().enumerate() {
            let result = evaluate(name, x, y)?;
            writeln!(out, "Inverse\t{name}\t{index}\t{x}\t{y}\t0\t{result}\tbits")?;
        }
    }
    Ok(())
}

fn append_sequence(cases: &mut Vec<(u64, u64)>, single: bool, binary: bool) {
    // A fixed multiplicative sequence: no RNG or runtime seed. Alternate full exponent
    // coverage with the central domain. Every function gets 2048 additional rows.
    for i in 0..2048u32 {
        let bits = u64::from(i + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let other = bits.rotate_left(29).wrapping_mul(0xd1b5_4a32_d192_ed03);
        let finite = |v: u64| {
            if single {
                (v >> 32) & 0xff7f_ffff
            } else {
                v & 0xffef_ffff_ffff_ffff
            }
        };
        let central = |v: u64| {
            if single {
                ((v >> 32) & 0x807f_ffff) | if i % 4 == 0 { 0x3e80_0000 } else { 0x3f80_0000 }
            } else {
                (v & 0x800f_ffff_ffff_ffff)
                    | if i % 4 == 0 {
                        0x3fd0_0000_0000_0000
                    } else {
                        0x3ff0_0000_0000_0000
                    }
            }
        };
        let x = if i % 2 == 0 {
            central(bits)
        } else {
            finite(bits)
        };
        let y = if binary {
            if i % 2 == 0 {
                central(other)
            } else {
                finite(other)
            }
        } else {
            0
        };
        cases.push((x, y));
    }
}
