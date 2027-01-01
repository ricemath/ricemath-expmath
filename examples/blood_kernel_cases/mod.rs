// Used only by the standalone locked-source oracle built in target/blood.
use std::io::{self, Write};
fn evaluate(name: &str, x: f64, y: f64, mode: i32) -> u64 {
    match name {
        "k_cos" => k_cos(x, y).to_bits(),
        "k_cosf" => u64::from(k_cosf(x).to_bits()),
        "exp" => exp(x).to_bits(),
        "k_expo2" => k_expo2(x).to_bits(),
        "expo2" => expo2(x).to_bits(),
        "expf" => u64::from(expf(x as f32).to_bits()),
        "k_expo2f" => u64::from(k_expo2f(x as f32).to_bits()),
        "k_sin" => k_sin(x, y, mode).to_bits(),
        "k_sinf" => u64::from(k_sinf(x).to_bits()),
        "k_tan" => k_tan(x, y, mode).to_bits(),
        "k_tanf" => u64::from(k_tanf(x, mode != 0).to_bits()),
        _ => unreachable!(),
    }
}
// Reduction integer (sign extended) and result bits for the reduction and inverse rows.
fn reduce_eval(name: &str, x: u64) -> (u64, u64, u64) {
    match name {
        "rem_pio2" => {
            let (n, y0, y1) = rem_pio2(f64::from_bits(x));
            (i64::from(n) as u64, y0.to_bits(), y1.to_bits())
        }
        "rem_pio2f" => {
            let (n, y0) = rem_pio2f(f32::from_bits(x as u32));
            (i64::from(n) as u64, y0.to_bits(), 0)
        }
        "acos" => (0, libm::acos(f64::from_bits(x)).to_bits(), 0),
        "asin" => (0, libm::asin(f64::from_bits(x)).to_bits(), 0),
        "acosf" => (0, u64::from(libm::acosf(f32::from_bits(x as u32)).to_bits()), 0),
        "asinf" => (0, u64::from(libm::asinf(f32::from_bits(x as u32)).to_bits()), 0),
        "log" => (0, libm::log(f64::from_bits(x)).to_bits(), 0),
        "log1p" => (0, libm::log1p(f64::from_bits(x)).to_bits(), 0),
        "asinh" => (0, libm::asinh(f64::from_bits(x)).to_bits(), 0),
        "logf" => (0, libm::logf(f32::from_bits(x as u32)).to_bits() as u64, 0),
        "log1pf" => (0, libm::log1pf(f32::from_bits(x as u32)).to_bits() as u64, 0),
        "asinhf" => (0, libm::asinhf(f32::from_bits(x as u32)).to_bits() as u64, 0),
        _ => unreachable!(),
    }
}
// Threshold words (high word of an f64 or the whole f32 word) taken from the locked sources.
fn reduce_thresholds(name: &str) -> &'static [u64] {
    match name {
        "rem_pio2" => &[0x400f6a7a, 0x4002d97c, 0x4012d97c, 0x4015fdbc, 0x401921fb, 0x401c463b,
            0x413921fb, 0x7ff00000, 0x3ff921fb, 0x400921fb, 0x3fe921fb, 0x3e400000, 0x3ff00000],
        "rem_pio2f" => &[0x4dc90fdb, 0x7f800000, 0x7f7fffff, 0x3fc90fdb, 0x4016cbe4, 0x3f490fdb,
            0x00800000, 0x007fffff, 0x4b800000, 0x4a000000, 0x5d000000],
        "log" => &[0x00100000, 0x3ff00000, 0x3fe6a09e, 0x7ff00000],
        "log1p" => &[0x3fda827a, 0x3ca00000, 0xbfd2bec4, 0xbff00000, 0x3fe6a09e, 0x43500000],
        "asinh" => &[0x41900000, 0x40000000, 0x3e500000],
        "logf" => &[0x00800000, 0x3f800000, 0x3f3504f3, 0x7f800000],
        "log1pf" => &[0x3ed413d0, 0x33800000, 0xbe95f619, 0xbf800000, 0x3f3504f3, 0x4c000000],
        "asinhf" => &[0x45800000, 0x40000000, 0x39800000],
        "acos" => &[0x3ff00000, 0x3fe00000, 0x3c600000, 0x3fef3333, 0x00100000, 0x3e500000],
        "asin" => &[0x3ff00000, 0x3fe00000, 0x3c600000, 0x3fef3333, 0x00100000, 0x3e500000],
        "acosf" => &[0x3f800000, 0x3f000000, 0x32800000, 0x00800000, 0x39800000],
        _ => &[0x3f800000, 0x3f000000, 0x32800000, 0x00800000, 0x39800000],
    }
}
fn emit_reduce(out: &mut impl Write) -> io::Result<()> {
    for name in ["rem_pio2", "rem_pio2f", "acos", "acosf", "asin", "asinf", "log", "log1p", "asinh", "logf", "log1pf", "asinhf"].iter() {
        let name = *name;
        let single = name.ends_with('f');
        let mut index = 0u64;
        let mut emit = |x: u64| -> io::Result<()> {
            let (n, y0, y1) = reduce_eval(name, x);
            writeln!(out, "Reduce\t{name}\t{index}\t{x}\t{n}\t{y0}\t{y1}\tbits")?;
            index += 1;
            Ok(())
        };
        let sign_bit: u64 = if single { 0x80000000 } else { 0x8000000000000000 };
        let one_bits: u64 = if single { 0x3f800000 } else { 0x3ff0000000000000 };
        let max_bits: u64 = if single { 0x7f7fffff } else { 0x7fefffffffffffff };
        let inf_bits: u64 = if single { 0x7f800000 } else { 0x7ff0000000000000 };
        let nan_bits: u64 = if single { 0x7fc00001 } else { 0x7ff8000000000001 };
        // Zero, subnormal, smallest normal, largest, infinity and NaN, both signs.
        let sub_max: u64 = if single { 0x007fffff } else { 0x000fffffffffffff };
        let min_norm: u64 = if single { 0x00800000 } else { 0x0010000000000000 };
        for bits in [0, 1, sub_max, min_norm, one_bits, max_bits, inf_bits, nan_bits, nan_bits + 1] {
            for sign in [0, sign_bit] {
                emit(bits | sign)?;
            }
        }
        // Each threshold word and its neighbours; an f64 high word also gets a low word of
        // zero and of all ones, so both sides of the word boundary are tried.
        for word in reduce_thresholds(name) {
            let fulls: Vec<u64> = if single { vec![*word] } else {
                vec![word << 32, (word << 32) | 0xffffffff, (word << 32) | 0x54442d18] };
            for full in fulls {
                for adjacent in [full.wrapping_sub(1), full, full + 1] {
                    for sign in [0, sign_bit] {
                        emit((adjacent & !sign_bit) | sign)?;
                    }
                }
            }
        }
        // Multiples of pi/2 and powers of two across the whole range.
        if name.starts_with("rem_pio2") {
            for k in 1..=40u64 {
                let half_pi = if single { f64::from(f32::from_bits(0x3fc90fdb)) } else { f64::from_bits(0x3ff921fb54442d18) };
                let v = half_pi * k as f64;
                let bits = if single { u64::from((v as f32).to_bits()) } else { v.to_bits() };
                for adjacent in [bits - 1, bits, bits + 1] {
                    emit(adjacent)?;
                    emit(adjacent | sign_bit)?;
                }
            }
            let top = if single { 0xfe } else { 0x7fe };
            let (shift, start) = if single { (23, 0x60u64) } else { (52, 0x3f0u64) };
            for e in (start..=top).step_by(if single { 1 } else { 7 }) {
                emit(e << shift)?;
                emit((e << shift) | 1)?;
                emit(((e << shift) | sign_bit) - 1)?;
            }
        }
        // Xorshift64 with a fixed seed; 2048 more distinct inputs, half uniform in the
        // interesting interval, half spread over the exponent range.
        let mut state = 0x243f6a8885a308d3u64 ^ (name.len() as u64);
        for i in 0..2048u64 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let unit = f64::from_bits(0x3ff0000000000000 | (state >> 12)) - 1.0;
            let bits = if name.starts_with("rem_pio2") {
                if i % 2 == 0 {
                    let span = if single { 3.0e8 } else { 3.3e6 };
                    let v = (unit * 2.0 - 1.0) * span;
                    if single { u64::from((v as f32).to_bits()) } else { v.to_bits() }
                } else if single {
                    ((0x60 + (state >> 40) % (0xff - 0x60)) << 23) | (state & 0x7fffff) | (((state >> 33) & 1) << 31)
                } else {
                    ((0x3e0 + (state >> 40) % (0x7ff - 0x3e0)) << 52) | (state & 0xfffffffffffff) | (((state >> 33) & 1) << 63)
                }
            } else if matches!(name, "log" | "logf" | "log1p" | "log1pf" | "asinh" | "asinhf") {
                // Full finite exponent range, both signs, with small/domain-focused values.
                if i % 2 == 0 {
                    let v = unit * 4.0 - 2.0;
                    if single { u64::from((v as f32).to_bits()) } else { v.to_bits() }
                } else if single {
                    ((state >> 32) as u32 & 0xff7fffff) as u64
                } else { state & 0xffefffffffffffff }
            } else if i % 2 == 0 {
                let v = unit * 2.0 - 1.0;
                if single { u64::from((v as f32).to_bits()) } else { v.to_bits() }
            } else if single {
                ((0x60 + (state >> 40) % (0x7f - 0x60)) << 23) | (state & 0x7fffff) | (((state >> 33) & 1) << 31)
            } else {
                ((0x380 + (state >> 40) % (0x3ff - 0x380)) << 52) | (state & 0xfffffffffffff) | (((state >> 33) & 1) << 63)
            };
            emit(bits)?;
        }
        eprintln!("reduce {name}: {index} rows");
    }
    Ok(())
}
// Direct large-reduction replay includes all four precision modes and 1..3 chunks.
// Zero, NaN and infinities are dispatched by rem_pio2/f before this private kernel.
fn emit_large(out: &mut impl Write) -> io::Result<()> {
    let mut index = 0u64;
    let mut emit = |x: [f64; 3], nx: usize, e0: i32, prec: usize| -> io::Result<()> {
        let mut y = [0.0; 3];
        let n = rem_pio2_large(&x[..nx], &mut y, e0, prec);
        writeln!(out, "Large\trem_pio2_large\t{index}\t{}\t{}\t{}\t{nx}\t{e0}\t{prec}\t{n}\t{}\t{}\t{}\tbits",
            x[0].to_bits(), x[1].to_bits(), x[2].to_bits(), y[0].to_bits(), y[1].to_bits(), y[2].to_bits())?;
        index += 1;
        Ok(())
    };
    for prec in 0..4 {
        for nx in 1..=3 {
            for e0 in [-24, -1, 0, 2, 3, 23, 24, 25, 47, 48, 1000, 16359, 16360] {
                for x in [[8388608.0, 0.0, 1.0], [16777215.0; 3], [1.0, 0.0, 0.0]] {
                    emit(x, nx, e0, prec)?;
                }
            }
        }
    }
    let mut state = 0x243f6a8885a308d3u64;
    for i in 0..2048usize {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let x = [f64::from(((state >> 40) as u32) | 0x800000),
            f64::from(((state >> 16) & 0xffffff) as u32), f64::from((state & 0xffffff) as u32)];
        emit(x, i % 3 + 1, ((state >> 32) % 16385) as i32 - 24, i % 4)?;
    }
    assert_eq!(index, 2516);
    Ok(())
}
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    // Every special input crosses all mode and signed/tiny tail combinations.
    let specials = [0, 1, 0x000fffffffffffff, 0x0010000000000000,
                    0x7fefffffffffffff, 0x7ff0000000000000,
                    0x7ff8000000000001, 0x7ff0000000000001];
    // Threshold words are taken from the ten locked sources. Exp32 words are
    // converted exactly to f64, then their adjacent f32 inputs are added below.
    let thresholds = [0x3e30000000000000, 0x3fd62e4200000000,
        0x3ff0a2b200000000, 0x4086232b00000000, 0x3fe5942800000000,
        0x3fe921fb54442d18, 0x40862e42fefa39ef, 0x4086232bdd7abcd2,
        0x40874910d52d3051, 0x40962066151add8b];
    for name in ["k_cos", "k_cosf", "exp", "k_expo2", "expf", "k_expo2f",
                 "expo2", "k_sin", "k_sinf", "k_tan", "k_tanf"] {
        let mut index = 0u64;
        let mut emit = |x: f64, y: f64, mode: i32| -> io::Result<()> {
            let result = evaluate(name, x, y, mode);
            writeln!(out, "Kernel\t{name}\t{index}\t{}\t{}\t{mode}\t{result}\tbits",
                     x.to_bits(), y.to_bits())?;
            index += 1;
            Ok(())
        };
        for bits in specials {
            for sign in [0, 0x8000000000000000] {
                for mode in [0, 1, -1, 2] {
                    for tail in [0.0, -0.0, 1.0e-20, -1.0e-20,
                        f64::from_bits(1), -f64::from_bits(1), f64::MAX, -f64::MAX,
                        f64::INFINITY, f64::NEG_INFINITY,
                        f64::from_bits(0x7ff8000000000001), -f64::from_bits(0x7ff8000000000001)] {
                        emit(f64::from_bits(bits | sign), tail, mode)?;
                    }
                }
            }
        }
        for bits in thresholds {
            for adjacent in [bits - 1, bits, bits + 1] {
                for sign in [0, 0x8000000000000000] {
                    for mode in [0, 1, -1, 2] {
                        for tail in [0.0, -0.0, 1.0e-20, -1.0e-20] {
                            emit(f64::from_bits(adjacent | sign), tail, mode)?;
                        }
                    }
                }
            }
        }
        for word in [0x42aeac50u32, 0x42b17218, 0x42cff1b5, 0x3eb17218,
                     0x3f851592, 0x39000000, 0x4322e3bc, 0x7f7fffff,
                     1, 0x007fffff, 0x00800000, 0x7fc00001] {
            for adjacent in [word - 1, word, word + 1] {
                for sign in [0, 0x80000000] {
                    for mode in [0, 1, -1, 2] {
                        emit(f64::from(f32::from_bits(adjacent | sign)), -0.0, mode)?;
                    }
                }
            }
        }
        // Xorshift64 with a fixed seed; 2048 distinct finite values in range.
        let mut state = 0x243f6a8885a308d3u64;
        for i in 0..2048 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let unit = f64::from_bits(0x3ff0000000000000 | (state >> 12)) - 1.0;
            let x = match name {
                "exp" => -746.0 + unit * 1457.0,
                "expf" => -105.0 + unit * 195.0,
                "k_expo2" | "expo2" => 709.782712893383973096 + unit * (6.93147180369123816490e-01 + 1.90821492927058770002e-10),
                "k_expo2f" => f64::from(f32::from_bits(0x42b17218)) + unit * (6.9314575195e-01 + 1.4286067653e-06),
                _ => (unit * 2.0 - 1.0) * f64::from_bits(0x3fe921fb54442d18),
            };
            emit(x, if i % 2 == 0 { 1.0e-20 } else { -1.0e-20 }, i % 4 - 1)?;
        }
        assert_eq!(index, 4064);
    }
    emit_reduce(&mut out)?;
    emit_large(&mut out)?;
    out.flush()
}
