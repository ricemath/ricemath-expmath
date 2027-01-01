// Used only by the standalone locked-source oracle built in target/blood.
use std::io::{self, Write};

fn evaluate(name: &str, x: f64, y: f64, mode: i32) -> u64 {
    match name {
        "k_cos" => k_cos(x, y).to_bits(),
        "k_cosf" => u64::from(k_cosf(x).to_bits()),
        "exp" => exp(x).to_bits(),
        "k_expo2" => k_expo2(x).to_bits(),
        "expf" => u64::from(expf(x as f32).to_bits()),
        "k_expo2f" => u64::from(k_expo2f(x as f32).to_bits()),
        "k_sin" => k_sin(x, y, mode).to_bits(),
        "k_sinf" => u64::from(k_sinf(x).to_bits()),
        "k_tan" => k_tan(x, y, mode).to_bits(),
        "k_tanf" => u64::from(k_tanf(x, mode != 0).to_bits()),
        _ => unreachable!(),
    }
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
                 "k_sin", "k_sinf", "k_tan", "k_tanf"] {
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
                "k_expo2" => 709.782712893383973096 + unit * (6.93147180369123816490e-01 + 1.90821492927058770002e-10),
                "k_expo2f" => f64::from(f32::from_bits(0x42b17218)) + unit * (6.9314575195e-01 + 1.4286067653e-06),
                _ => (unit * 2.0 - 1.0) * f64::from_bits(0x3fe921fb54442d18),
            };
            emit(x, if i % 2 == 0 { 1.0e-20 } else { -1.0e-20 }, i % 4 - 1)?;
        }
        assert_eq!(index, 4064);
    }
    out.flush()
}
