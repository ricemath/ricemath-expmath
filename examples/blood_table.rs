//! Fresh native Blood comparison values, computed only by the Rust library.
//!
//! Batch is deferred until the native Padé module and its math dependencies exist.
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
    out.flush()
}
