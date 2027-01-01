# Blood compiler faults found by the port

This file records compiler faults that the Blood port of this library found, for Blood developers.
A fault has its own section. The port continues with a workaround and keeps no failing source.

## Parts of a section

- Smallest complete reproducer (code block) and its `package.blood`
- Exact commands (each `blood` call with `BLOOD_TOOLCHAIN_AUTO=0`, `BLOOD_OFFLINE=1`, `ulimit -v 8388608`)
- Output of `blood --version`, operating system and version, processor architecture
- Expected output
- Actual output, full messages
- Workaround
- Notes, including sizes tried

## Faults

No compiler fault is recorded yet.

## Language limitations seen (not faults)

### A `[[f64]]` value cannot be made from a `Vec<Vec<f64>>`

Reproducer (`package.blood`: `Package { name: "lim", caps: [] }`), file `lim.blood`:

```blood
namespace lim

pub fn total(f: [[f64]]) -> u64 { f.len() }

test "slice of slices" {
    let v: Vec<Vec<f64>> = [[1.0, 2.0]]
    assert total(v) == 1
}
```

Commands: `blood test`, run with the variables above.
Environment: blood 0.0.25 (store vintage #e480e909), Linux 7.0.0, x86_64.
Expected: the test passes (Rust `&[&[T]]` is built from a `Vec<Vec<T>>`).
Actual: `rejected type_mismatch: expected `[[f64]]`, found `std.Vec<std.Vec<f64>>``.
Workaround: the port takes `[Vec<f64>]` for a slice of series.
Notes: one vector of one vector of two numbers was tried.

## Module dependency limits

The batch port is deferred by the module-order rule. `src/batch/kernel.rs` calls
`pade_eval` and `pade::series_reciprocal`. The owning `src/pade.rs` module also
calls `Float::exp` and `Float::ln`; their native implementations are not present.
No private copies of these dependencies remain in the Blood library. `Error`
is now in `expmath/error.blood`, with its own tests and comparison table rows.
This is a port dependency, not a compiler fault or a Blood language limitation.

## NaN payload choice in reciprocal correction (language limitation, worked around)

Blood 0.0.25 and the locked plain Rust kernel select different quiet NaN payloads
for the reciprocal correction in `k_tan`. Both results are NaNs. This is an exact
Rust replay limitation; it is not evidence of an incorrect finite result or of
an IEEE arithmetic violation. No function is omitted.

### Minimized complete source and package

`package.blood`:

```blood
Package { name: "nan_payload", entry: "nan_payload.main", caps: [.Env, .Stdio] }
```

`nan_payload.blood` (the trig polynomial has been reduced to zero coefficients):

```blood
// Copyright 2004 Sun Microsystems, Inc. All Rights Reserved.
// Permission to use, copy, modify, and distribute this
// software is freely granted, provided that this notice
// is preserved.
namespace nan_payload

priv fn k_tan(x_input: f64, y_input: f64, odd: i32) -> f64 {
    let y = y_input
    let x = x_input
    let z = x * x
    let r = 0.0f64
    let v = 0.0f64
    let s = z * x
    let r = y + z * (s * (r + v) + y)
    let w = x + r
    if odd == 0 {
        return w
    }
    let w0 = zero_low_word(w)
    let v = r - (w0 - x) // w0+v = r+x
    let a = -1.0 / w
    let a0 = zero_low_word(a)
    a0 + a * (1.0 + a0 * w0 + a0 * v)
}

priv fn zero_low_word(x: f64) -> f64 {
    std.f64.from_bits(x.to_bits() & 0xFFFF_FFFF_0000_0000)
}

pub fn main() -> u8 fails { std.sys.IoError, std.Malformed, std.Overflow } {
    provide { std.sys.Host } {
        let args = std.os.args()
        if args.len() != 2 { return 1 }
        let xb = std.num.parse_u64(args[0])?
        let yb = std.num.parse_u64(args[1])?
        let result = k_tan(std.f64.from_bits(xb), std.f64.from_bits(yb), 1).to_bits()
        std.sys.Stdio.write_out(std.bytes.of_str("$result\n"))?
        0
    }
}
```

The matching standalone Rust source, `nan_payload.rs`:

```rust
// Copyright 2004 Sun Microsystems, Inc. All Rights Reserved.
// Permission to use, copy, modify, and distribute this
// software is freely granted, provided that this notice
// is preserved.
fn correction(x: f64, y: f64, odd: i32) -> f64 {
    let z = x * x;
    let r = 0.0;
    let v = 0.0;
    let s = z * x;
    let r = y + z * (s * (r + v) + y);
    let w = x + r;
    if odd == 0 { return w; }
    let w0 = f64::from_bits(w.to_bits() & 0xffffffff00000000);
    let v = r - (w0 - x);
    let a = -1.0 / w;
    let a0 = f64::from_bits(a.to_bits() & 0xffffffff00000000);
    a0 + a * (1.0 + a0 * w0 + a0 * v)
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let x = args[1].parse::<u64>().unwrap();
    let y = args[2].parse::<u64>().unwrap();
    println!("{}", correction(f64::from_bits(x), f64::from_bits(y), 1).to_bits());
}
```

### Exact commands

Run these from the directory containing the two sources and the package file:

```sh
ulimit -v 8388608
export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
nice -n 10 blood --version
nice -n 10 rustc --edition=2024 -C opt-level=0 nan_payload.rs -o rust-nan
nice -n 10 ./rust-nan 0 9221120237041090561
nice -n 10 blood build nan_payload.main -o reproduce
nice -n 10 ./reproduce 0 9221120237041090561
```

### Environment

- `blood --version`: `blood 0.0.25 (store vintage #e480e909)`
- Ubuntu 24.04.5 LTS, Linux 7.0.0-1022-gcp, x86_64
- No external service, library, compiler modification or download is required.

### Expected and actual output

The Rust program prints `9221120237041090560` (`0x7ff8000000000000`).
For exact Rust replay, Blood should print the same bits. The Blood program prints
`9221120237041090561` (`0x7ff8000000000001`). Both programs exit successfully.
The compiler's successful build message is `ok: built nan_payload.main -> reproduce`.
Cache-location notices can precede that message when the default cache is not writable;
they do not affect either program's output. There is no compiler diagnostic for this case.

The original replay failure, without the workaround, was:

```text
Mismatch k_tan index=22 x=0 y=9221120237041090561 mode=1 Rust=9221120237041090560 Blood=9221120237041090561
Total differing rows: 48
ERROR: the Blood functions and the table differ or case coverage is incomplete
```

### Workaround

Evaluate the correction with the original operation order. If `a0` is NaN, return
`a0`; otherwise add `a0` and the correction. This makes Rust's left-operand payload
choice explicit at the final addition. Positive and negative payload regressions
are native tests in `expmath/math_tests.blood`. All 4,064 cases for each of the ten
kernels still require exact bits. No NaN canonicalization or tolerance is used by
the replay checker.

### Notes, attempts and sizes

The discrepancy affected 48 special-tail rows, all in `k_tan`; the other nine kernels
matched. A one-addition test and a nine-line reciprocal-only function did not reproduce
the discrepancy. A standalone runtime program retaining the zero-polynomial tail
calculation does reproduce it, without any coefficient array or large-argument branch.
The test harness may choose a different expression lowering from a runtime entry point,
so the reproducer reads its two bit patterns from arguments. The committed library
contains the workaround only. The reproducer exists here as documentation, not as a
failing Blood package.

A language enhancement could specify NaN payload selection, or offer explicit
operand-preserving floating operations. Such a guarantee would simplify exact replay
across independently compiled languages. No external issue was opened.
