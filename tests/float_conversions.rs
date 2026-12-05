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
