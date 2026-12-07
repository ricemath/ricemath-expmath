//! Tests for the mutants not caught in `src/float.rs` and `src/contfrac.rs`.
//!
//! The other mutants not caught there and in `src/lll.rs` and `src/identify.rs` are
//! equivalent; see `docs/mutants/7-float-contfrac.md`. Reference values are exact
//! mathematics: the IEEE 754 binary32 and binary64 encodings and exact integer sums.

use ricemath_expmath::{Float, cf_value};

/// The binary32 bits of the narrowing conversion of the binary64 value with bits `bits`.
fn narrowed(bits: u64) -> u32 {
    <f32 as Float>::from_f64(f64::from_bits(bits)).to_bits()
}

/// The default quiet NaN of binary64 (only the quiet bit of the fraction set) narrows to
/// the default quiet NaN of binary32, not to infinity.
#[test]
fn quiet_nan_narrows_to_quiet_nan() {
    assert_eq!(narrowed(0x7ff8_0000_0000_0000), 0x7fc0_0000);
    assert_eq!(narrowed(0xfff8_0000_0000_0000), 0xffc0_0000);
}

/// The high 23 fraction bits of a NaN are kept (fraction bit `29 + i` becomes bit `i`).
#[test]
fn nan_payload_high_bits_are_kept() {
    // Quiet NaN with fraction bit 29 set: payload bit 0 of binary32.
    assert_eq!(narrowed(0x7ff8_0000_2000_0000), 0x7fc0_0001);
    // Quiet NaN with fraction bits 50 and 29 set.
    assert_eq!(narrowed(0x7ffc_0000_2000_0000), 0x7fe0_0001);
    // Fraction bits below 29 are dropped.
    assert_eq!(narrowed(0x7ff8_0000_1fff_ffff), 0x7fc0_0000);
}

/// A signalling NaN is quieted, and its high payload bits are kept.
#[test]
fn signalling_nan_is_quieted() {
    assert_eq!(narrowed(0x7ff0_0000_2000_0000), 0x7fc0_0001);
    assert_eq!(narrowed(0xfff4_0000_0000_0000), 0xffe0_0000);
}

/// Infinities keep their sign and have no fraction bits.
#[test]
fn infinities_narrow_to_infinities() {
    assert_eq!(narrowed(0x7ff0_0000_0000_0000), 0x7f80_0000);
    assert_eq!(narrowed(0xfff0_0000_0000_0000), 0xff80_0000);
}

/// `[2^53 + 1; 2]` is the dyadic `2^53 + 3/2`, whose odd numerator `2^54 + 3` has 55 bits:
/// it is not representable in `f64`, so `cf_value` must not take the exact dyadic path
/// (which would give the nearest value `2^53 + 2`). The documented other path uses rounded
/// terms: the term `2^53 + 1` rounds to `2^53` (tie to even) and `2^53 + 1/2` rounds to
/// `2^53` (tie to even).
#[test]
fn wide_dyadic_f64_uses_rounded_terms() -> Result<(), ricemath_expmath::Error> {
    let two_53: i64 = 1 << 53;
    let v: f64 = cf_value(&[two_53 + 1, 2])?;
    assert_eq!(v.to_bits(), f64::from_bits(0x4340_0000_0000_0000).to_bits());
    Ok(())
}

/// The same rule for `f32`: `[2^24 + 1; 2]` is `2^24 + 3/2` (odd numerator of 26 bits), and
/// the rounded terms give `2^24` where the nearest value is `2^24 + 2`.
#[test]
fn wide_dyadic_f32_uses_rounded_terms() -> Result<(), ricemath_expmath::Error> {
    let two_24: i64 = 1 << 24;
    let v: f32 = cf_value(&[two_24 + 1, 2])?;
    assert_eq!(v.to_bits(), 0x4b80_0000);
    Ok(())
}

/// At the limit: an odd numerator of exactly 24 bits (f32) is representable and stays exact.
#[test]
fn dyadic_at_mantissa_limit_is_exact() -> Result<(), ricemath_expmath::Error> {
    // [2^22 + 1; 2] = (2^23 + 3) / 2, odd numerator of 24 bits.
    let two_22: i64 = 1 << 22;
    let v: f32 = cf_value(&[two_22 + 1, 2])?;
    // 2^22 + 1.5: exponent 22 (biased 149), fraction (1 + 1.5 / 2^22) - 1 = 3 / 2^23.
    assert_eq!(v.to_bits(), (149 << 23) | 3);
    Ok(())
}
