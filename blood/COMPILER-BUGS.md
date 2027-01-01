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
