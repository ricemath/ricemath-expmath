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

## batch_kernel

**Definition:** this infallible query returns the name of the batch kernel
selected at the time of the call. Without the `simd` feature it always
returns `"scalar"`. With that feature, the rule is:

- On `x86_64`, return `"avx2"` if the scalar override is false and AVX2
  is detected. With `std`, detection uses the runtime processor check;
  without `std`, it uses the compile-time `target_feature = "avx2"`.
  Otherwise return `"scalar"`.
- On `aarch64`, return `"neon"` if the scalar override is false, and
  `"scalar"` otherwise.
- On every other architecture, return `"scalar"` regardless of the override.

**Steps in the code.** Without `simd`, return the literal name. Otherwise
call `simd::kernel_name`, which tests `active()` before choosing the name
for the architecture. The query has no arguments, changes no state,
allocates nothing and returns no error. The scalar override starts false.

The name describes dispatch eligibility for both `pade_eval_batch` and
`series_reciprocal_batch`; individual lanes, short tails and unsupported
lane cases can still use scalar evaluation. Empty batches have no lane
work and do not change this query's rule. All kernels preserve scalar
value bits and errors. A concurrent override change can change the next
query or batch call; a returned name does not lock subsequent dispatch.

**Source.** A definition of the implementation, not a mathematical claim;
no outside source is needed.

## force_scalar_kernel

**Definition:** this hidden test hook exists only with the `simd` feature.
For either Boolean argument, it stores that argument in the process-wide
scalar override with relaxed atomic ordering. `true` disables SIMD dispatch;
`false` releases the override so the architecture and detection rules of
`batch_kernel` apply again. It does not enable unsupported instructions,
change a feature at runtime, or select a particular vector kernel.

**Steps in the code.** Forward `on` to `simd::force_scalar`, which performs
one atomic store and returns `()`. Repeated calls with the same argument
leave the same override value. The call is infallible and allocates
nothing. It affects future dispatch checks in this process, not a kernel
already running. It has no thread-local scope, automatic reset, or
cross-thread synchronization promise beyond its relaxed atomic access;
tests that change it must restore it and coordinate with other users.
Results retain the scalar value bits and errors under either choice.

**Source.** A definition of the implementation; no outside source is needed.
