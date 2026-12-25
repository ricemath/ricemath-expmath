# Methods of `batch`

Each section states what the function calculates, the steps that the code does, and the range. It is written from the code.

## pade_eval_batch

**What it calculates.** The value of `P(x) / Q(x)` for each point of a list, with shared coefficients.

**Steps in the code.**

1. Check that `out.len() == x.len()`; else return `BatchError` before any write.
2. Evaluate each point with the kernel (scalar or SIMD; the bits are the same as `pade_eval`).
3. Write each `Ok(value)` or the scalar `Error` into its slot.

**Valid range and errors.** Wrong `out` length gives `BatchError`. Per-point errors are those of `pade_eval`.

**Source.** No source was read for this method. The steps above come from the code.

## series_reciprocal_batch

**What it calculates.** The reciprocal series of each input series, in one call.

**Steps in the code.**

1. Check `out.len() == f.len()`, then `results.len() == f.len()`; else return `BatchError` before any write.
2. Run the scalar `series_reciprocal` on each lane.
3. Write each lane result into `results`.

**Valid range and errors.** Wrong outer lengths give `BatchError`. Lane errors are those of `series_reciprocal`; each output series has 1 to 32 coefficients.

**Source.** No source was read for this method. The steps above come from the code.
