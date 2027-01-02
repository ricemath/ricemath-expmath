//! Constant rows: `constant` (both precisions), `constant_dd` and its `f32` form, computed by the
//! Rust library. Row: `Constants`, name, the index of the constant in `Constant::ALL` (decimal),
//! then the result as float bits in hexadecimal (16 digits for `f64`, 8 for `f32`); the pair of
//! `constant_dd` is `HI;LO`. The inputs are in this source only.
use ricemath_expmath::{Constant, constant, constant_dd, constant_dd_f32};
use std::io::{self, Write};

pub(crate) fn emit(out: &mut impl Write) -> io::Result<()> {
    for (i, c) in Constant::ALL.iter().copied().enumerate() {
        let v: f64 = constant(c);
        writeln!(out, "Constants\tconstant\t{i}\t{:016x}", v.to_bits())?;
    }
    for (i, c) in Constant::ALL.iter().copied().enumerate() {
        let v: f32 = constant(c);
        writeln!(out, "Constants\tconstant_f32\t{i}\t{:08x}", v.to_bits())?;
    }
    for (i, c) in Constant::ALL.iter().copied().enumerate() {
        let (hi, lo) = constant_dd(c);
        writeln!(
            out,
            "Constants\tconstant_dd\t{i}\t{:016x};{:016x}",
            hi.to_bits(),
            lo.to_bits()
        )?;
    }
    for (i, c) in Constant::ALL.iter().copied().enumerate() {
        let (hi, lo) = constant_dd_f32(c);
        writeln!(
            out,
            "Constants\tconstant_dd_f32\t{i}\t{:08x};{:08x}",
            hi.to_bits(),
            lo.to_bits()
        )?;
    }
    Ok(())
}
