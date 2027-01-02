//! Fresh native Blood comparison values, computed only by the Rust library.
//!
//! All 32 private routines are replayed, including direct large argument reduction.
//! Exponential-minus-one and hyperbolic rows use libm exports; `expo2` is a private kernel.
//! Logarithm/asinh rows use libm exports; private kernels use the locked plain sources.
//! Each routine has special/threshold cases and 2048 additional fixed-sequence inputs.
use ricemath_expmath::Error;
use std::io::{self, Write};

#[path = "blood_kernel_cases/constants.rs"]
mod constants;
#[path = "blood_kernel_cases/contfrac.rs"]
mod contfrac;
#[path = "blood_kernel_cases/hyperbolic.rs"]
mod hyperbolic;
#[path = "blood_kernel_cases/identify.rs"]
mod identify;
#[path = "blood_kernel_cases/inverse_roots.rs"]
mod inverse_roots;
#[path = "blood_kernel_cases/lll.rs"]
mod lll;
#[path = "blood_kernel_cases/pade.rs"]
mod pade;
#[path = "blood_kernel_cases/pslq.rs"]
mod pslq;
#[path = "blood_kernel_cases/quadratic.rs"]
mod quadratic;
#[path = "blood_kernel_cases/rational.rs"]
mod rational;
#[path = "blood_kernel_cases/trig.rs"]
mod trig;

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for (name, reason) in [("x", "r"), ("a", "b"), ("f", "must be finite")] {
        let error = Error::InvalidInput { name, reason };
        writeln!(out, "InvalidInput\t{name}\t{reason}\t{error}")?;
    }
    for reason in ["r", "c", "an integer result is outside i64"] {
        let error = Error::NoValue { reason };
        writeln!(out, "NoValue\t{reason}\t{error}")?;
    }
    let oracle = std::env::args_os().nth(1).ok_or_else(|| {
        io::Error::other("supply target/blood/reference; build with tools/blood_reference.py")
    })?;
    let result = std::process::Command::new(oracle).output()?;
    if !result.status.success() {
        return Err(io::Error::other(
            String::from_utf8_lossy(&result.stderr).into_owned(),
        ));
    }
    out.write_all(&result.stdout)?;
    inverse_roots::emit(&mut out)?;
    hyperbolic::emit(&mut out)?;
    trig::emit(&mut out)?;
    pade::emit(&mut out)?;
    contfrac::emit(&mut out)?;
    pslq::emit(&mut out)?;
    constants::emit(&mut out)?;
    identify::emit(&mut out)?;
    quadratic::emit(&mut out)?;
    rational::emit(&mut out)?;
    lll::emit(&mut out)?;
    out.flush()
}
