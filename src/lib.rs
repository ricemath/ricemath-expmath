//! An experimental-mathematics toolkit for `f32` and `f64`, with exact integer parts.
//!
//! Continued fractions of the exact value of a float, their convergents and values; best
//! rational approximations; the periodic continued fraction of `sqrt(n)` and the Pell
//! equation; Pade approximants; integer relations by PSLQ; LLL reduction of small integer
//! lattices (with Hermite and Smith normal forms, integer kernel and solve); mathematical constants in `f32`, `f64` and double-double; and constant
//! recognition (minimal polynomials and rational combinations of given constants) on top of
//! PSLQ. Every function that can fail returns a value or an [`Error`]. The float functions
//! are generic over the sealed trait [`Float`].
//!
//! Units: every angle-free quantity is dimensionless; a float argument is a plain number, never a
//! unit-carrying value. Integer ranges are stated in each function's `# Usage` section. The
//! caller chooses the float type `T` (`f32` or `f64`); the method runs in `T`, so `f32` gives
//! about 7 digits and `f64` about 15.
//!
//! The precision is that of the type: a relation that PSLQ finds in `f64` is a candidate to
//! about 12 digits, not a proof. Arbitrary precision (big integers and big floats) is later
//! work (`PLAN.md`).
//!
//! The modules are [`constants`], [`contfrac`], [`identify`], [`lll`], [`mod@pade`],
//! [`mod@pslq`], [`quadratic`] and [`rational`]. The main functions, and the enum
//! [`Constant`], are re-exported at the crate root; the others (for example
//! `lll::hermite_normal_form`, `pade::series_exp`, `quadratic::pell_general`,
//! `rational::farey_neighbors`) are reached through their module path:
//!
//! ```
//! use ricemath_expmath::{
//!     Constant, best_rational, cf_terms, cf_value, constant, constant_dd, convergents, find_poly,
//!     identify_linear, lll_reduce, pade, pade_eval, pell, pslq, rational_within, sqrt_cf,
//! };
//! assert_eq!(best_rational(core::f64::consts::PI, 113), Ok((355, 113)));
//! assert_eq!(constant::<f64>(Constant::Pi).to_bits(), constant_dd(Constant::Pi).0.to_bits());
//! assert_eq!(pell(2), Ok((3, 2)));
//! ```
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing: the caller
//! gives the output slices. All transcendental math goes through `libm`, so results are the
//! same bits on every platform.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! ```
//! use ricemath_expmath::{cf_terms, convergents};
//! let mut t = [0_i64; 4];
//! assert_eq!(cf_terms(core::f64::consts::PI, &mut t), Ok((4, false)));
//! assert_eq!(t, [3, 7, 15, 1]);
//! let (mut p, mut q) = ([0_i64; 4], [0_i64; 4]);
//! convergents(&t, &mut p, &mut q).unwrap();
//! assert_eq!((p[3], q[3]), (355, 113));
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

mod error;
mod float;
mod number;
#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

pub mod batch;
pub mod constants;
pub mod contfrac;
pub mod identify;
pub mod lll;
pub mod pade;
pub mod pslq;
pub mod quadratic;
pub mod rational;

pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};

// Root-level re-exports of the main functions, and of `Constant` (design point E4).
pub use batch::{BatchError, batch_kernel, pade_eval_batch, series_reciprocal_batch};
pub use constants::{Constant, constant, constant_dd, constant_dd_f32};
pub use contfrac::{cf_terms, cf_terms_ratio, cf_value, convergents};
pub use identify::{find_poly, find_poly_ratio, identify_linear, identify_linear_ratio};
pub use lll::lll_reduce;
pub use pade::{pade, pade_eval, pade_eval_ratio};
pub use pslq::{pslq, pslq_ratio};
pub use quadratic::{pell, sqrt_cf};
pub use rational::{best_rational, best_rational_ratio, rational_within, rational_within_ratio};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}
