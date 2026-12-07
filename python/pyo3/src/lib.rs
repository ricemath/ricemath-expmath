//! The pyo3 native module `pyrmexpmath._native_pyo3` over the `ricemath-expmath` crate.
//!
//! Part (a): the exception classes. They have the names, bases, fields and status numbers of
//! `python/pyrmexpmath/_errors.py`, and a Rust [`Error`] maps to the class that the ctypes layer
//! raises for the same C status. The private `_raise_for_status` lets tests check that map
//! before the functions exist.

#![forbid(unsafe_code)]

use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_expmath::Error;

/// The full module name, the `__module__` of each class.
const MODULE: &str = "pyrmexpmath._native_pyo3";

/// The C kind codes (`RM_EXPMATH_*` of the C library).
const INVALID_INPUT: i32 = 1;
/// C kind code of `NoValue`.
const NO_VALUE: i32 = 2;
/// C kind code of an unknown Rust error.
const UNKNOWN_ERROR: i32 = 5;

/// The class names in the order of the ctypes `ERRORS` tuple: the index is the C kind.
const NAMES: [&str; 6] = [
    "ExpmathError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
];

/// The optional numeric fields of the C detail; the pyo3 layer has none of them set.
const NUMBERS: [&str; 5] = [
    "expected",
    "found",
    "index",
    "expected_value",
    "found_value",
];

/// The name of a kind, as `rm_expmath_error_kind_name` of the C library gives it.
fn kind_name(status: i32) -> &'static str {
    match status & 255 {
        0 => "ok",
        1 => "invalid_input",
        2 => "no_value",
        3 => "null_pointer",
        4 => "panic",
        5 => "unknown_error",
        _ => "unknown",
    }
}

/// The index in [`NAMES`] of the class for `status`, as `check` of `_errors.py` selects it.
fn class_index(status: i32) -> usize {
    let kind = status & 255;
    usize::try_from(kind)
        .ok()
        .filter(|k| (1..NAMES.len()).contains(k))
        .unwrap_or(0)
}

/// The C status of a Rust error, as `error_code` of the C library encodes it: the kind plus
/// 256 times the 1-based position of the named input in `params` (when it is there).
fn status_of(error: &Error, params: &[&str]) -> i32 {
    match error {
        Error::InvalidInput { name, .. } => (1..)
            .zip(params)
            .find(|(_, p)| *p == name)
            .map_or(INVALID_INPUT, |(p, _)| INVALID_INPUT + 256 * p),
        Error::NoValue { .. } => NO_VALUE,
        _ => UNKNOWN_ERROR,
    }
}

/// The field name and reason of a Rust error, as the C detail holds them.
fn text_of(error: &Error) -> (&'static str, &'static str) {
    match error {
        Error::InvalidInput { name, reason } => (name, reason),
        Error::NoValue { reason } => ("", reason),
        _ => ("", ""),
    }
}

/// The Python exception for `status` with the detail `field` and `reason`.
fn status_error(
    module: &Bound<'_, PyModule>,
    status: i32,
    field: &str,
    reason: &str,
) -> PyResult<PyErr> {
    let py = module.py();
    let name = NAMES.get(class_index(status)).copied().unwrap_or(NAMES[0]);
    let class = module.getattr(name)?;
    let kind = kind_name(status);
    let value = class.call1((format!("{kind}: {field}: {reason}"),))?;
    value.setattr("status", status)?;
    value.setattr("kind", status & 255)?;
    value.setattr("kind_name", kind)?;
    value.setattr("name", field)?;
    value.setattr("reason", reason)?;
    value.setattr("position", (status >= 256).then_some((status >> 8) - 1))?;
    for number in NUMBERS {
        value.setattr(number, py.None())?;
    }
    Ok(PyErr::from_value(value))
}

/// The Python exception of a Rust error for a function with the C parameter names `params`.
#[expect(dead_code, reason = "the function rows of part (b) call it")]
fn rust_error(module: &Bound<'_, PyModule>, error: &Error, params: &[&str]) -> PyErr {
    let (field, reason) = text_of(error);
    status_error(module, status_of(error, params), field, reason).unwrap_or_else(|e| e)
}

/// Raise the class that the ctypes layer raises for `status` (private, for tests).
#[pyfunction]
#[pyo3(name = "_raise_for_status", pass_module, signature = (status, field = "", reason = ""))]
fn raise_for_status(
    module: &Bound<'_, PyModule>,
    status: i32,
    field: &str,
    reason: &str,
) -> PyResult<()> {
    if status == 0 {
        return Ok(());
    }
    Err(status_error(module, status, field, reason)?)
}

/// Make one class with `type(name, bases, {"__module__": MODULE})`.
fn new_class<'py>(
    py: Python<'py>,
    name: &str,
    bases: &Bound<'py, PyTuple>,
) -> PyResult<Bound<'py, PyAny>> {
    let namespace = PyDict::new(py);
    namespace.set_item("__module__", MODULE)?;
    namespace.set_item("__qualname__", name)?;
    py.get_type::<PyType>().call1((name, bases, namespace))
}

/// The module `pyrmexpmath._native_pyo3`.
#[pymodule]
#[pyo3(name = "_native_pyo3")]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let exception = py.get_type::<PyException>();
    let value = py.get_type::<PyValueError>();
    let arithmetic = py.get_type::<PyArithmeticError>();
    let base = new_class(py, NAMES[0], &PyTuple::new(py, [exception])?)?;
    let mut errors = vec![base.clone()];
    for (name, extra) in NAMES.iter().skip(1).zip([
        Some(&value),
        Some(&arithmetic),
        Some(&value),
        Some(&arithmetic),
        None,
    ]) {
        let bases = match extra {
            Some(extra) => PyTuple::new(py, [base.clone(), extra.clone().into_any()])?,
            None => PyTuple::new(py, [base.clone()])?,
        };
        errors.push(new_class(py, name, &bases)?);
    }
    for (name, class) in NAMES.iter().zip(&errors) {
        module.add(*name, class)?;
    }
    module.add("ERRORS", PyTuple::new(py, errors)?)?;
    module.add_function(wrap_pyfunction!(raise_for_status, module)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Error, class_index, kind_name, status_of, text_of};

    #[test]
    fn rust_errors_map_to_c_statuses() {
        let invalid = Error::InvalidInput {
            name: "x",
            reason: "r",
        };
        assert_eq!(status_of(&invalid, &["n", "x"]), 1 + 512);
        assert_eq!(status_of(&invalid, &[]), 1);
        assert_eq!(status_of(&Error::NoValue { reason: "r" }, &["x"]), 2);
        assert_eq!(text_of(&invalid), ("x", "r"));
        assert_eq!(text_of(&Error::NoValue { reason: "q" }), ("", "q"));
    }

    #[test]
    fn statuses_select_the_ctypes_class() {
        let cases = [
            (1, 1),
            (513, 1),
            (2, 2),
            (3, 3),
            (4, 4),
            (5, 5),
            (6, 0),
            (256, 0),
            (-1, 0),
        ];
        for (status, index) in cases {
            assert_eq!(class_index(status), index, "status {status}");
        }
        assert_eq!(kind_name(513), "invalid_input");
        assert_eq!(kind_name(7), "unknown");
    }
}
