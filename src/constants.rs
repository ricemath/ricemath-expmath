//! Mathematical constants: the value nearest to each constant in `f32` and `f64`, and a
//! double-double pair `(hi, lo)` with about 106 bits.
//!
//! Status: planned. Row `CONSTANTS-DOUBLE-DOUBLE` writes this module and its test file
//! `tests/constants.rs`, and sets `status: implemented` in `spec/constants.yaml`. Nothing else
//! is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the citations
//! and the routes):
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq, Eq)]
//! #[non_exhaustive]
//! pub enum Constant { Pi, E, Ln2, Ln10, Sqrt2, Sqrt3, GoldenRatio, EulerGamma, Catalan, Zeta3, Khinchin, Glaisher }
//! impl Constant { pub const ALL: [Constant; 12] = [/* the 12 variants in the order above */]; }
//! pub fn constant<T: Float>(c: Constant) -> T
//! pub fn constant_dd(c: Constant) -> (f64, f64)
//! ```
//!
//! `constant::<f64>(c)` is `hi`, the `f64` nearest to the constant; `constant::<f32>(c)` is the
//! `f32` nearest to the constant (one rounding: NOT the rounding of `hi`); write it as
//! `T::from_f64` of the `f32` value of the table below for `T::MANTISSA_DIGITS == 24` (that
//! value is exact in `f64`). `constant_dd(c)` is `(hi, lo)` with `lo` the `f64` nearest to
//! `c - hi`. Each doc comment of a variant gives the constant's definition and its first 20
//! digits. No input can fail, so no function returns `Result`.
//!
//! The table (printed by the generator, `tools/oracle/gen_fixtures.py`, from mpmath at 60
//! digits; write the `hi`, `lo` and `f32` literals as `f64` literals with these digits, with
//! `_` digit groups where clippy asks for them; the 40-digit column is for the doc comments):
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
//! The `hi`, `lo` and `f32` columns are the shortest decimal forms that give the exact `f64`
//! values (so the lint `excessive_precision` does not fire). Where `core`
//! has the constant (`core::f64::consts::PI`, `E`, `LN_2`, `LN_10`, `SQRT_2`), its `hi` is the
//! same value; a test may compare them.
//!
//! Fixture rows: `tests/fixtures/cases.tsv` and `cases_f32.tsv`. `args` = the index `#` of
//! the constant in `Constant::ALL`. `constant`: result vector `[value]` (exact row: scale 0,
//! the same bits); `constant_dd`: `[hi, lo]` (the same rows in both files).
