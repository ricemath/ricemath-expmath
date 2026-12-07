//! The error type of every function, and the shared input checks.
//!
//! Design point E3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order that its module doc states, and computes nothing before they pass. The
//! first input that fails is the name in the error. A row module writes a check that is not
//! here with [`invalid`], for example
//! `if max_coeff < 1 { return Err(invalid("max_coeff", "must be at least 1")); }`.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
///
/// # Examples
///
/// ```
/// use ricemath_expmath::{Error, pell};
/// assert_eq!(pell(2), Ok((3, 2)));
/// assert!(matches!(pell(0), Err(Error::InvalidInput { name: "n", .. })));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: `NaN`, infinite, outside its domain (for example a continued
    /// fraction term below 1 after the first), or a slice with the wrong length.
    InvalidInput {
        /// The name of the argument (for example `"x"`, `"terms"`, `"max_coeff"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the method has no result there: an integer result outside
    /// its type, a singular system, an input outside the exact range of the method, or no
    /// integer relation within the stated bounds.
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error of the input `name`: [`Error::InvalidInput`] with `reason`.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// The error of valid inputs without a value: [`Error::NoValue`] with `reason`.
pub(crate) fn no_value(reason: &'static str) -> Error {
    Error::NoValue { reason }
}

/// Checks that `v` is finite (name `name`).
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// The checked integer step `a * b + c` (i64); `NoValue` when the result is outside `i64`.
pub(crate) fn mul_add_i64(a: i64, b: i64, c: i64) -> Result<i64, Error> {
    a.checked_mul(b)
        .and_then(|p| p.checked_add(c))
        .ok_or_else(|| no_value("an integer result is outside i64"))
}

#[cfg(test)]
mod tests {
    use super::{Error, check_finite, invalid, mul_add_i64, no_value};

    #[test]
    fn checks() {
        assert_eq!(check_finite("x", -1e300_f64), Ok(()));
        assert!(matches!(
            check_finite("x", f32::NAN),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert_eq!(mul_add_i64(3, 4, 5), Ok(17));
        assert!(matches!(
            mul_add_i64(i64::MAX, 2, 0),
            Err(Error::NoValue { .. })
        ));
        assert!(mul_add_i64(1, i64::MAX, 1).is_err());
        assert_eq!(
            invalid("a", "b"),
            Error::InvalidInput {
                name: "a",
                reason: "b"
            }
        );
        assert_eq!(no_value("c"), Error::NoValue { reason: "c" });
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        let e = Error::InvalidInput {
            name: "x",
            reason: "r",
        };
        assert_eq!(e.to_string(), "invalid input x: r");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
