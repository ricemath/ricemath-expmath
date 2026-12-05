//! Conversion regression checks for the float lint refactor.

use ricemath_expmath::Float;

#[test]
fn conversion_exceptions_are_cleared() {
    // Given the float module, when inspected, then the four cast exceptions are absent.
    let source = include_str!("../src/float.rs");
    assert!(!source.contains("clippy::cast_possible_truncation"));
    assert!(!source.contains("clippy::cast_precision_loss"));
}

#[test]
fn integer_conversions_match_independent_decimal_parsing() {
    // Given integers near each binary boundary, when converted, then rounding matches parsing.
    for shift in 0..63 {
        let boundary = 1_i64 << shift;
        for offset in -65_i64..=65 {
            for value in [
                boundary.checked_add(offset),
                boundary.checked_neg().and_then(|n| n.checked_add(offset)),
            ]
            .into_iter()
            .flatten()
            {
                let decimal = value.to_string();
                assert_eq!(
                    <f32 as Float>::from_i64(value).to_bits(),
                    decimal.parse::<f32>().expect("f32 integer").to_bits(),
                    "{value}"
                );
                assert_eq!(
                    <f64 as Float>::from_i64(value).to_bits(),
                    decimal.parse::<f64>().expect("f64 integer").to_bits(),
                    "{value}"
                );
            }
        }
    }
    for value in [i64::MIN, i64::MAX] {
        let decimal = value.to_string();
        assert_eq!(
            <f32 as Float>::from_i64(value).to_bits(),
            decimal.parse::<f32>().expect("f32 integer").to_bits()
        );
        assert_eq!(
            <f64 as Float>::from_i64(value).to_bits(),
            decimal.parse::<f64>().expect("f64 integer").to_bits()
        );
    }
}

#[test]
fn narrowing_matches_exact_decimal_parsing() {
    // Given finite values around exponent and rounding boundaries, when narrowed, then bits match.
    for exponent in 0_u64..2047 {
        for fraction in [
            0,
            1,
            (1_u64 << 28) - 1,
            1_u64 << 28,
            (1_u64 << 28) + 1,
            (1_u64 << 52) - 1,
        ] {
            for sign in [0, 1_u64 << 63] {
                let value = f64::from_bits(sign | (exponent << 52) | fraction);
                let expected = format!("{value:.1074}")
                    .parse::<f32>()
                    .expect("exact decimal");
                assert_eq!(
                    <f32 as Float>::from_f64(value).to_bits(),
                    expected.to_bits(),
                    "{value:e}"
                );
            }
        }
    }
}

#[test]
fn rounding_to_integer_matches_decimal_range_checks() {
    // Given rounded values at binary boundaries, when converted, then the integer or rejection matches.
    for exponent in 0_u64..2048 {
        for fraction in [0, 1, (1_u64 << 51), (1_u64 << 52) - 1] {
            for sign in [0, 1_u64 << 63] {
                let value = f64::from_bits(sign | (exponent << 52) | fraction);
                let expected = format!("{:.0}", libm::round(value)).parse::<i64>().ok();
                assert_eq!(Float::round_to_i64(value), expected, "{value:e}");
                let narrow = <f32 as Float>::from_f64(value);
                let expected = format!("{:.0}", libm::roundf(narrow)).parse::<i64>().ok();
                assert_eq!(Float::round_to_i64(narrow), expected, "{narrow:e}");
            }
        }
    }
}

#[test]
fn distributed_bit_patterns_match_decimal_parsing() {
    // Given distributed significands and signs, when converted, then independently parsed bits match.
    let mut bits = 1_u64;
    for _ in 0..8192 {
        bits = bits.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        let integer = i64::from_ne_bytes(bits.to_ne_bytes());
        let decimal = integer.to_string();
        assert_eq!(
            <f32 as Float>::from_i64(integer).to_bits(),
            decimal.parse::<f32>().expect("f32 integer").to_bits()
        );
        assert_eq!(
            <f64 as Float>::from_i64(integer).to_bits(),
            decimal.parse::<f64>().expect("f64 integer").to_bits()
        );
        let value = f64::from_bits(bits);
        if value.is_finite() {
            let expected = format!("{value:.1074}")
                .parse::<f32>()
                .expect("exact decimal");
            assert_eq!(
                <f32 as Float>::from_f64(value).to_bits(),
                expected.to_bits(),
                "{value:e}"
            );
        } else if value.is_nan() {
            assert!(<f32 as Float>::from_f64(value).is_nan());
        } else {
            assert_eq!(
                <f32 as Float>::from_f64(value).to_bits(),
                if value.is_sign_negative() {
                    f32::NEG_INFINITY
                } else {
                    f32::INFINITY
                }
                .to_bits()
            );
        }
    }
}
