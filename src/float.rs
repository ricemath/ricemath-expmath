//! The float trait of the crate: the operations that the experimental-math methods need, for
//! `f32` and `f64`.
//!
//! Design point E1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so a
//! function gives the same bits on every platform. Small integer constants come from
//! `From<u16>` (exact in both types), for example `T::from(120)`.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it. Values are dimensionless plain
/// numbers; the computation runs in the caller's type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_expmath::Float;
/// fn half<T: Float>() -> T { T::ONE / T::TWO }
/// assert_eq!(half::<f64>(), 0.5);
/// assert_eq!(half::<f32>(), 0.5_f32);
/// ```
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + From<u16>
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// The circle constant pi.
    const PI: Self;
    /// The full turn 2 pi.
    const TAU: Self;
    /// A quiet `NaN`.
    const NAN: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v` (`f32`: the rounding of `v` to `f32`).
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The value nearest to the integer `v` (one rounding; exact when `|v| <= 2^24` (f32) or
    /// `2^53` (f64)).
    fn from_i64(v: i64) -> Self;
    /// `self` rounded to the nearest integer (halfway cases away from 0, as [`Float::round`]),
    /// as `i64`; `None` when `self` is not finite or the rounded value is outside `i64`.
    fn round_to_i64(self) -> Option<i64>;
    /// The largest integer value not above `self` (libm).
    #[must_use]
    fn floor(self) -> Self;
    /// The absolute value (libm).
    #[must_use]
    fn abs(self) -> Self;
    /// The smaller of two values (`other` when `self` is `NaN`).
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// The larger of two values (`other` when `self` is `NaN`).
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// `self` with the sign of `sign` (libm).
    #[must_use]
    fn copysign(self, sign: Self) -> Self;
    /// The nearest integer value, halfway cases away from 0 (libm).
    #[must_use]
    fn round(self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// The cube root (libm).
    #[must_use]
    fn cbrt(self) -> Self;
    /// `sqrt(self^2 + other^2)` without overflow or underflow of the squares (libm).
    #[must_use]
    fn hypot(self, other: Self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// `exp(self) - 1`, exact also for small `self` (libm).
    #[must_use]
    fn exp_m1(self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    fn ln(self) -> Self;
    /// `ln(1 + self)`, exact also for small `self` (libm).
    #[must_use]
    fn ln_1p(self) -> Self;
    /// The sine (libm).
    #[must_use]
    fn sin(self) -> Self;
    /// The cosine (libm).
    #[must_use]
    fn cos(self) -> Self;
    /// The tangent (libm).
    #[must_use]
    fn tan(self) -> Self;
    /// The arc sine (libm).
    #[must_use]
    fn asin(self) -> Self;
    /// The arc cosine (libm).
    #[must_use]
    fn acos(self) -> Self;
    /// The arc tangent (libm).
    #[must_use]
    fn atan(self) -> Self;
    /// The arc tangent of `self / other` in the quadrant of the point `(other, self)` (libm).
    #[must_use]
    fn atan2(self, other: Self) -> Self;
    /// The hyperbolic sine (libm).
    #[must_use]
    fn sinh(self) -> Self;
    /// The hyperbolic cosine (libm).
    #[must_use]
    fn cosh(self) -> Self;
    /// The hyperbolic tangent (libm).
    #[must_use]
    fn tanh(self) -> Self;
    /// The inverse hyperbolic sine (libm).
    #[must_use]
    fn asinh(self) -> Self;
    /// The inverse hyperbolic tangent (libm).
    #[must_use]
    fn atanh(self) -> Self;
    /// True for `NaN`.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor `NaN`.
    fn is_finite(self) -> bool;
}

/// The low word, used only after the result has been bounded to 32 bits.
fn low_word(bits: u64) -> u32 {
    let [a, b, c, d, _, _, _, _] = bits.to_le_bytes();
    u32::from_le_bytes([a, b, c, d])
}

/// Discard low bits with round-to-nearest, ties-to-even, using integer arithmetic only.
fn rounded_shift(value: u64, shift: u32) -> u64 {
    if shift == 0 {
        return value;
    }
    if shift >= 64 {
        // All callers are at most 2^63, so even a tie rounds to zero.
        return 0;
    }
    let retained = value >> shift;
    let remainder = value & ((1_u64 << shift) - 1);
    let halfway = 1_u64 << (shift - 1);
    retained + u64::from(remainder > halfway || (remainder == halfway && retained & 1 != 0))
}

fn f64_to_f32(v: f64) -> f32 {
    let bits = v.to_bits();
    let sign = low_word(bits >> 32) & (1_u32 << 31);
    let exponent = low_word((bits >> 52) & 0x7ff);
    let fraction = bits & ((1_u64 << 52) - 1);
    let magnitude = if exponent == 0x7ff {
        // Retain the high payload bits and quiet a NaN, as a narrowing conversion does.
        0x7f80_0000
            | if fraction == 0 {
                0
            } else {
                low_word(fraction >> 29) | 0x0040_0000
            }
    } else if exponent > 1150 {
        0x7f80_0000
    } else if exponent >= 897 {
        // The hidden bit supplies the first exponent unit. A rounding carry can
        // advance the exponent, including from the largest finite value to infinity.
        ((exponent - 897) << 23) + low_word(rounded_shift((1_u64 << 52) | fraction, 29))
    } else if exponent >= 873 {
        // Subnormals have fixed spacing 2^-149. The carry can produce a normal.
        low_word(rounded_shift((1_u64 << 52) | fraction, 926 - exponent))
    } else {
        0
    };
    f32::from_bits(sign | magnitude)
}

/// Encode an integer magnitude with one rounding to the requested significand width.
fn integer_magnitude_bits(value: u64, fraction_bits: u32, bias: u32) -> u64 {
    if value == 0 {
        return 0;
    }
    let exponent = value.ilog2();
    let significand = if exponent <= fraction_bits {
        value << (fraction_bits - exponent)
    } else {
        rounded_shift(value, exponent - fraction_bits)
    };
    // Addition, rather than OR, propagates a rounding carry into the exponent.
    (u64::from(exponent + bias) << fraction_bits) + (significand - (1_u64 << fraction_bits))
}

fn i64_to_f32(v: i64) -> f32 {
    let sign = u32::from(v < 0) << 31;
    f32::from_bits(sign | low_word(integer_magnitude_bits(v.unsigned_abs(), 23, 127)))
}

fn i64_to_f64(v: i64) -> f64 {
    let sign = u64::from(v < 0) << 63;
    f64::from_bits(sign | integer_magnitude_bits(v.unsigned_abs(), 52, 1023))
}

/// `r` (an integer value) as `i64`, when it is in range. `2^63` is the first value out of range.
fn integral_to_i64(r: f64) -> Option<i64> {
    const LIMIT: f64 = 9.223_372_036_854_776e18;
    if r.is_finite() && (-LIMIT..LIMIT).contains(&r) {
        let bits = r.to_bits();
        let exponent = low_word((bits >> 52) & 0x7ff);
        let significand = (bits & ((1_u64 << 52) - 1)) | (1_u64 << 52);
        let magnitude = if exponent < 1023 {
            0
        } else if exponent < 1075 {
            significand >> (1075 - exponent)
        } else {
            significand << (exponent - 1075)
        };
        let signed = if r.is_sign_negative() {
            -i128::from(magnitude)
        } else {
            i128::from(magnitude)
        };
        i64::try_from(signed).ok()
    } else {
        None
    }
}

macro_rules! impl_float {
    ($t:ident, $from64:expr, $to64:expr, $fromi64:path, $floor:path, $abs:path, $copysign:path, $round:path, $sqrt:path, $cbrt:path,
     $hypot:path, $exp:path, $expm1:path, $ln:path, $ln1p:path, $sin:path, $cos:path,
     $tan:path, $asin:path, $acos:path, $atan:path, $atan2:path, $sinh:path, $cosh:path,
     $tanh:path, $asinh:path, $atanh:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const PI: Self = core::$t::consts::PI;
            const TAU: Self = core::$t::consts::TAU;
            const NAN: Self = $t::NAN;
            const EPSILON: Self = $t::EPSILON;
            const MAX: Self = $t::MAX;
            const MIN_POSITIVE: Self = $t::MIN_POSITIVE;
            const MANTISSA_DIGITS: u32 = $t::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from64(v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                $to64(self)
            }
            #[inline]
            fn from_i64(v: i64) -> Self {
                $fromi64(v)
            }
            #[inline]
            fn round_to_i64(self) -> Option<i64> {
                integral_to_i64($to64($round(self)))
            }
            #[inline]
            fn floor(self) -> Self {
                $floor(self)
            }
            #[inline]
            fn abs(self) -> Self {
                $abs(self)
            }
            #[inline]
            fn min(self, other: Self) -> Self {
                if self < other { self } else { other }
            }
            #[inline]
            fn max(self, other: Self) -> Self {
                if self > other { self } else { other }
            }
            #[inline]
            fn copysign(self, sign: Self) -> Self {
                $copysign(self, sign)
            }
            #[inline]
            fn round(self) -> Self {
                $round(self)
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn cbrt(self) -> Self {
                $cbrt(self)
            }
            #[inline]
            fn hypot(self, other: Self) -> Self {
                $hypot(self, other)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn exp_m1(self) -> Self {
                $expm1(self)
            }
            #[inline]
            fn ln(self) -> Self {
                $ln(self)
            }
            #[inline]
            fn ln_1p(self) -> Self {
                $ln1p(self)
            }
            #[inline]
            fn sin(self) -> Self {
                $sin(self)
            }
            #[inline]
            fn cos(self) -> Self {
                $cos(self)
            }
            #[inline]
            fn tan(self) -> Self {
                $tan(self)
            }
            #[inline]
            fn asin(self) -> Self {
                $asin(self)
            }
            #[inline]
            fn acos(self) -> Self {
                $acos(self)
            }
            #[inline]
            fn atan(self) -> Self {
                $atan(self)
            }
            #[inline]
            fn atan2(self, other: Self) -> Self {
                $atan2(self, other)
            }
            #[inline]
            fn sinh(self) -> Self {
                $sinh(self)
            }
            #[inline]
            fn cosh(self) -> Self {
                $cosh(self)
            }
            #[inline]
            fn tanh(self) -> Self {
                $tanh(self)
            }
            #[inline]
            fn asinh(self) -> Self {
                $asinh(self)
            }
            #[inline]
            fn atanh(self) -> Self {
                $atanh(self)
            }
            #[inline]
            fn is_nan(self) -> bool {
                $t::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                $t::is_finite(self)
            }
        }
    };
}

impl_float!(
    f32,
    f64_to_f32,
    f64::from,
    i64_to_f32,
    libm::floorf,
    libm::fabsf,
    libm::copysignf,
    libm::roundf,
    libm::sqrtf,
    libm::cbrtf,
    libm::hypotf,
    libm::expf,
    libm::expm1f,
    libm::logf,
    libm::log1pf,
    libm::sinf,
    libm::cosf,
    libm::tanf,
    libm::asinf,
    libm::acosf,
    libm::atanf,
    libm::atan2f,
    libm::sinhf,
    libm::coshf,
    libm::tanhf,
    libm::asinhf,
    libm::atanhf
);
impl_float!(
    f64,
    core::convert::identity,
    core::convert::identity,
    i64_to_f64,
    libm::floor,
    libm::fabs,
    libm::copysign,
    libm::round,
    libm::sqrt,
    libm::cbrt,
    libm::hypot,
    libm::exp,
    libm::expm1,
    libm::log,
    libm::log1p,
    libm::sin,
    libm::cos,
    libm::tan,
    libm::asin,
    libm::acos,
    libm::atan,
    libm::atan2,
    libm::sinh,
    libm::cosh,
    libm::tanh,
    libm::asinh,
    libm::atanh
);

#[cfg(test)]
mod tests {
    use super::Float;

    fn same<T: Float>(a: T, b: T) -> bool {
        a.to_f64().to_bits() == b.to_f64().to_bits()
    }

    #[test]
    fn libm_functions_are_used() {
        assert!(same(Float::sqrt(4.0_f64), 2.0));
        assert!(same(Float::sqrt(9.0_f32), 3.0));
        assert!(same(Float::cbrt(27.0_f64), 3.0));
        assert!(same(Float::hypot(3.0_f32, 4.0), 5.0));
        assert!(same(Float::ln(1.0_f64), 0.0));
        assert!(same(Float::exp(0.0_f32), 1.0));
        assert!(same(Float::exp_m1(0.0_f64), 0.0));
        assert!(same(Float::ln_1p(0.0_f64), 0.0));
        assert!(same(Float::sin(0.0_f64), 0.0));
        assert!(same(Float::cos(0.0_f32), 1.0));
        assert!(same(Float::tan(0.0_f64), 0.0));
    }

    #[test]
    fn inverse_and_hyperbolic_functions_use_libm() {
        assert!(same(Float::asin(1.0_f64), core::f64::consts::FRAC_PI_2));
        assert!(same(Float::acos(1.0_f32), 0.0));
        assert!(same(Float::atan(0.0_f64), 0.0));
        assert!(same(
            Float::atan2(1.0_f64, 0.0),
            core::f64::consts::FRAC_PI_2
        ));
        assert!(same(Float::sinh(0.0_f32), 0.0));
        assert!(same(Float::cosh(0.0_f64), 1.0));
        assert!(same(Float::tanh(0.0_f64), 0.0));
        assert!(same(Float::asinh(0.0_f32), 0.0));
        assert!(same(Float::atanh(0.0_f64), 0.0));
        assert!(same(Float::abs(-2.5_f32), 2.5));
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert!(same(Float::copysign(2.0_f64, -1.0), -2.0));
        assert!(same(Float::round(2.5_f64), 3.0));
        assert!(same(Float::round(-0.4_f32), -0.0));
    }

    #[test]
    fn integer_conversions() {
        assert!(same(<f64 as Float>::from_i64(-3), -3.0));
        assert_eq!(
            <f32 as Float>::from_i64(16_777_217).to_bits(),
            16_777_216.0_f32.to_bits()
        );
        assert_eq!(
            <f64 as Float>::from_i64(i64::MAX).to_bits(),
            9.223_372_036_854_776e18_f64.to_bits()
        );
        assert_eq!(Float::round_to_i64(2.5_f64), Some(3));
        assert_eq!(Float::round_to_i64(-2.5_f32), Some(-3));
        assert_eq!(Float::round_to_i64(0.5_f64 - f64::EPSILON / 4.0), Some(0));
        assert_eq!(
            Float::round_to_i64(-9.223_372_036_854_776e18_f64),
            Some(i64::MIN)
        );
        assert_eq!(Float::round_to_i64(9.223_372_036_854_776e18_f64), None);
        assert_eq!(Float::round_to_i64(f64::NAN), None);
        assert_eq!(Float::round_to_i64(f32::INFINITY), None);
        assert!(same(Float::floor(-0.5_f64), -1.0));
        assert!(same(Float::floor(2.75_f32), 2.0));
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert!(same(<f32 as From<u16>>::from(120), 120.0));
        assert_eq!(<f32 as Float>::from_f64(0.1).to_bits(), 0.1_f32.to_bits());
        assert_eq!(<f64 as Float>::from_f64(0.1).to_bits(), 0.1_f64.to_bits());
        assert_eq!(Float::to_f64(0.5_f32).to_bits(), 0.5_f64.to_bits());
        assert!(Float::is_nan(f64::NAN));
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert!(same(<f64 as Float>::TWO * <f64 as Float>::HALF, 1.0));
        assert!(same(<f64 as Float>::TAU, 2.0 * <f64 as Float>::PI));
        assert!(same(<f32 as Float>::MAX, f32::MAX));
        assert!(same(<f64 as Float>::MIN_POSITIVE, f64::MIN_POSITIVE));
        assert!(same(<f64 as Float>::EPSILON, f64::EPSILON));
        assert!(same(<f32 as Float>::ZERO + <f32 as Float>::ONE, 1.0));
        assert!(same(Float::min(1.0_f64, 2.0), 1.0));
        assert!(same(Float::max(1.0_f32, 2.0), 2.0));
    }
}
