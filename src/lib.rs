//! An experimental-mathematics toolkit for `f32` and `f64`, with exact integer parts.
//!
//! Continued fractions of the exact value of a float, their convergents and values; best
//! rational approximations; the periodic continued fraction of `sqrt(n)` and the Pell
//! equation; Pade approximants; integer relations by PSLQ; LLL reduction of small integer
//! lattices; mathematical constants in `f32`, `f64` and double-double; and constant
//! recognition (minimal polynomials and rational combinations of given constants) on top of
//! PSLQ. Every function that can fail returns a value or an [`Error`]. The float functions
//! are generic over the sealed trait [`Float`].
//!
//! The precision is that of the type: a relation that PSLQ finds in `f64` is a candidate to
//! about 12 digits, not a proof. Arbitrary precision (big integers and big floats) is later
//! work (`PLAN.md`).
//!
//! The modules are [`constants`], [`contfrac`], [`identify`], [`lll`], [`mod@pade`],
//! [`mod@pslq`], [`quadratic`] and [`rational`]. Every public function, and the enum
//! [`Constant`], is also re-exported at the crate root:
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
#![forbid(unsafe_code)]

mod error;
mod float;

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

// Root-level re-exports of every public function, and of `Constant` (design point E4).
pub use constants::{Constant, constant, constant_dd};
pub use contfrac::{cf_terms, cf_value, convergents};
pub use identify::{find_poly, identify_linear};
pub use lll::lll_reduce;
pub use pade::{pade, pade_eval};
pub use pslq::pslq;
pub use quadratic::{pell, sqrt_cf};
pub use rational::{best_rational, rational_within};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}
