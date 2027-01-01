//! Fresh native Blood comparison values, computed only by the Rust library.
//!
//! Private kernel reference rows come from the locked plain Rust sources outside Blood.
use ricemath_expmath::Error;
use std::io::{self, Write};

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
    out.flush()
}
