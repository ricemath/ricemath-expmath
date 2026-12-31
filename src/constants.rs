//! Mathematical constants: the value nearest to each constant in `f32` and `f64`, and a
//! double-double pair `(hi, lo)` with about 106 bits.
//!
//! [`constant`]`::<f64>` returns `hi`, the `f64` nearest to the constant.
//! [`constant`]`::<f32>` returns the `f32` nearest to the constant (one rounding of the
//! constant, not the rounding of `hi`): [`Float::from_f64`] of the `f32` column below when
//! [`Float::MANTISSA_DIGITS`] is 24. That column is exact in `f64`. [`constant_dd`] returns
//! `(hi, lo)` with `lo` the `f64` nearest to `c - hi`. No input can fail, so neither function
//! returns [`Result`].
//!
//! The table was printed by the generator `tools/oracle/gen_fixtures.py` from mpmath at 60
//! digits. The `hi`, `lo` and `f32` columns are the shortest decimal forms of those exact
//! `f64` values. Where `core` has the constant (`core::f64::consts::PI`, `E`, `LN_2`,
//! `LN_10`, `SQRT_2`), `hi` is that value.
//!
//! ```text
//!  # name         value (40 digits)                           hi                    lo                       f32 value (exact in f64)
//!  0 Pi           3.141592653589793238462643383279502884197  3.141592653589793     1.2246467991473532e-16   3.1415927410125732
//!  1 E            2.718281828459045235360287471352662497757  2.718281828459045     1.4456468917292502e-16   2.7182817459106445
//!  2 Ln2          0.6931471805599453094172321214581765680755 0.6931471805599453    2.3190468138462996e-17   0.6931471824645996
//!  3 Ln10         2.302585092994045684017991454684364207601  2.302585092994046     -2.1707562233822494e-16  2.3025851249694824
//!  4 Sqrt2        1.41421356237309504880168872420969807857   1.4142135623730951    -9.667293313452913e-17   1.4142135381698608
//!  5 Sqrt3        1.732050807568877293527446341505872366943  1.7320508075688772    1.0035084221806903e-16   1.7320507764816284
//!  6 GoldenRatio  1.61803398874989484820458683436563811772   1.618033988749895     -5.432115203682506e-17   1.6180340051651
//!  7 EulerGamma   0.5772156649015328606065120900824024310422 0.5772156649015329    -4.942915152430645e-18   0.5772156715393066
//!  8 Catalan      0.9159655941772190150546035149323841107741 0.915965594177219     3.747558421514984e-18    0.9159656167030334
//!  9 Zeta3        1.202056903159594285399738161511449990765  1.2020569031595942    4.875891010379532e-17    1.202056884765625
//! 10 Khinchin     2.68545200106530644530971483548179569382   2.6854520010653062    2.0746165217062932e-16   2.6854519844055176
//! 11 Glaisher     1.282427129100622636875342568869791727768  1.2824271291006226    1.6547388686645398e-17   1.2824270725250244
//! ```
//!
//! Fixture rows are in `tests/fixtures/cases.tsv` and `cases_f32.tsv`. `args` is the index of
//! the constant in [`Constant::ALL`]. [`constant`] returns `[value]` (scale 0: the same bits).
//! [`constant_dd`] returns `[hi, lo]` (the same rows in both files).

use crate::float::Float;

/// A named mathematical constant.
///
/// The variants are the twelve constants of release 0.1. [`Constant::ALL`] lists them in
/// the order of the module table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Constant {
    /// The ratio of a circle's circumference to its diameter.
    ///
    /// The first 20 digits are 3.1415926535897932384.
    Pi,
    /// The base of the natural logarithm.
    ///
    /// The first 20 digits are 2.7182818284590452353.
    E,
    /// The natural logarithm of 2.
    ///
    /// The first 20 digits are 0.69314718055994530941.
    Ln2,
    /// The natural logarithm of 10.
    ///
    /// The first 20 digits are 2.3025850929940456840.
    Ln10,
    /// The positive square root of 2.
    ///
    /// The first 20 digits are 1.4142135623730950488.
    Sqrt2,
    /// The positive square root of 3.
    ///
    /// The first 20 digits are 1.7320508075688772935.
    Sqrt3,
    /// The golden ratio `(1 + sqrt(5)) / 2`.
    ///
    /// The first 20 digits are 1.6180339887498948482.
    GoldenRatio,
    /// The Euler-Mascheroni constant, the limit of the harmonic numbers minus `ln n`.
    ///
    /// The first 20 digits are 0.57721566490153286060.
    EulerGamma,
    /// Catalan's constant, the alternating sum of the reciprocals of the odd squares.
    ///
    /// The first 20 digits are 0.91596559417721901505.
    Catalan,
    /// Apery's constant, the Riemann zeta function at 3.
    ///
    /// The first 20 digits are 1.2020569031595942853.
    Zeta3,
    /// Khinchin's constant, the geometric mean of almost every continued fraction.
    ///
    /// The first 20 digits are 2.6854520010653064453.
    Khinchin,
    /// The Glaisher-Kinkelin constant.
    ///
    /// The first 20 digits are 1.2824271291006226368.
    Glaisher,
}

impl Constant {
    /// The twelve constants in the order of the module table.
    pub const ALL: [Self; 12] = [
        Self::Pi,
        Self::E,
        Self::Ln2,
        Self::Ln10,
        Self::Sqrt2,
        Self::Sqrt3,
        Self::GoldenRatio,
        Self::EulerGamma,
        Self::Catalan,
        Self::Zeta3,
        Self::Khinchin,
        Self::Glaisher,
    ];

    /// `(hi, lo, f32 value)` from the module table. `hi` and `lo` are the double-double
    /// pair; the third entry is the nearest `f32`, exact in `f64`.
    fn parts(self) -> (f64, f64, f64) {
        match self {
            // `hi` of Pi, E, Ln2, Ln10 and Sqrt2 is the `core` constant (same bits as the table).
            Self::Pi => (
                core::f64::consts::PI,
                1.224_646_799_147_353_2e-16,
                3.141_592_741_012_573_2,
            ),
            Self::E => (
                core::f64::consts::E,
                1.445_646_891_729_250_2e-16,
                2.718_281_745_910_644_5,
            ),
            Self::Ln2 => (
                core::f64::consts::LN_2,
                2.319_046_813_846_299_6e-17,
                0.693_147_182_464_599_6,
            ),
            Self::Ln10 => (
                core::f64::consts::LN_10,
                -2.170_756_223_382_249_4e-16,
                2.302_585_124_969_482_4,
            ),
            Self::Sqrt2 => (
                core::f64::consts::SQRT_2,
                -9.667_293_313_452_913e-17,
                1.414_213_538_169_860_8,
            ),
            Self::Sqrt3 => (
                1.732_050_807_568_877_2,
                1.003_508_422_180_690_3e-16,
                1.732_050_776_481_628_4,
            ),
            Self::GoldenRatio => (
                1.618_033_988_749_895,
                -5.432_115_203_682_506e-17,
                1.618_034_005_165_1,
            ),
            Self::EulerGamma => (
                0.577_215_664_901_532_9,
                -4.942_915_152_430_645e-18,
                0.577_215_671_539_306_6,
            ),
            Self::Catalan => (
                0.915_965_594_177_219,
                3.747_558_421_514_984e-18,
                0.915_965_616_703_033_4,
            ),
            Self::Zeta3 => (
                1.202_056_903_159_594_2,
                4.875_891_010_379_532e-17,
                1.202_056_884_765_625,
            ),
            Self::Khinchin => (
                2.685_452_001_065_306_2,
                2.074_616_521_706_293_2e-16,
                2.685_451_984_405_517_6,
            ),
            Self::Glaisher => (
                1.282_427_129_100_622_6,
                1.654_738_868_664_539_8e-17,
                1.282_427_072_525_024_4,
            ),
        }
    }
}

/// The value of `c` nearest to the constant in the float type `T`.
///
/// For `f64`, the result is `hi` in the module table (the `f64` nearest to the constant).
/// For `f32`, the result is the `f32` column (the `f32` nearest to the constant), read with
/// [`Float::from_f64`]. That is one rounding of the constant, not the rounding of `hi`.
///
/// No input can fail.
///
/// # Usage
///
/// Use for one constant rounded once to `f32` or `f64`. Use [`constant_dd`] for about 106 bits.
/// Input: a [`Constant`] variant; the result is dimensionless. No input can fail.
/// For `f32`, ask for `f32` directly: the result is the `f32` nearest to the constant.
/// Common mistake: casting the `f64` value to `f32` rounds twice.
///
/// # Examples
///
/// ```
/// use ricemath_expmath::{Constant, constant};
///
/// let pi: f64 = constant(Constant::Pi);
/// assert_eq!(pi.to_bits(), core::f64::consts::PI.to_bits());
/// ```
///
/// # How it fits
///
/// [`constant_dd`] gives about twice the digits. Pass a result as one of the known numbers in
/// `basis` of [`identify_linear`](crate::identify::identify_linear). Method: [Mathematical
/// constant](https://en.wikipedia.org/wiki/Mathematical_constant).
///
/// # See also
///
/// - [`constant_dd`]: the same constant as a double-double pair `(hi, lo)`.
///
/// # References
///
/// - No source has been read for this method yet.
/// - Method steps: `docs/methods/constants.md#constant`
#[must_use]
pub fn constant<T: Float>(c: Constant) -> T {
    let (hi, _, f32_value) = c.parts();
    let bits = if T::MANTISSA_DIGITS == 24 {
        f32_value
    } else {
        hi
    };
    T::from_f64(bits)
}

/// The double-double pair `(hi, lo)` of `c`.
///
/// `hi` is the `f64` nearest to the constant and `lo` is the `f64` nearest to
/// `constant - hi`, so `hi + lo` keeps about 106 bits. Both values are the `hi` and `lo`
/// columns of the module table.
///
/// No input can fail. For every constant, `|lo| <= |hi| * f64::EPSILON / 2`.
///
/// # Usage
///
/// Use when `f64` precision is not enough: `hi + lo` keeps about 106 bits.
/// Use [`constant`] for a plain `f32` or `f64` value.
/// Input: a [`Constant`] variant. No input can fail. There is no `f32` pair.
/// Common mistake: adding `hi + lo` in `f64` gives only `hi` again.
///
/// # Examples
///
/// ```
/// use ricemath_expmath::{Constant, constant_dd};
///
/// let (hi, lo) = constant_dd(Constant::E);
/// assert_eq!(hi.to_bits(), core::f64::consts::E.to_bits());
/// assert!(lo.abs() <= hi.abs() * f64::EPSILON / 2.0);
/// ```
///
/// # How it fits
///
/// [`constant`] gives the nearest single value. There is no `f32` pair. Use the pair for work that
/// needs more than the 15 digits of one `f64`. Method: [Double-double
/// arithmetic](https://en.wikipedia.org/wiki/Double-double_arithmetic).
///
/// # See also
///
/// - [`constant`]: the nearest value in one float type.
///
/// # References
///
/// - No source has been read for this method yet.
/// - Method steps: `docs/methods/constants.md#constant_dd`
#[must_use]
pub fn constant_dd(c: Constant) -> (f64, f64) {
    let (hi, lo, _) = c.parts();
    (hi, lo)
}

#[rustfmt::skip]
#[path = "generated/constants.rs"]
mod forms;
pub use forms::*;
