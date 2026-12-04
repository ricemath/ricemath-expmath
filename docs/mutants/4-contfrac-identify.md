Previously not caught: 4; killed by this row: 0; equivalent: 4.

All four reported mutations preserve behavior; the boundary tests accompany
the code arguments below and do not claim to kill equivalent mutations.

| Location | Mutation | Reason |
| --- | --- | --- |
| `src/contfrac.rs`, `binary_fraction`, subnormal exponent `-1074_i32` | Delete unary `-` | A nonzero subnormal has at most 51 trailing zeros, so the original denominator exponent is at least 1023 and the mutated numerator shift is at least 1074, both exceeding the helper's limit of 126 and returning `None`, while zero returns before either limit check. |
| `src/contfrac.rs`, `binary_fraction`, `frac \| (1_u64 << 52)` | Replace `\|` with `^` | The mask defining `frac` clears bit 52, so its bits never overlap the inserted bit and OR equals XOR. |
| `src/contfrac.rs`, `binary_fraction`, `v < 0.0` | Replace `<` with `<=` | Both signed zeros return at `m == 0` before this comparison, and every other floating-point value has the same result for these comparisons, including NaN for which both are false. |
| `src/identify.rs`, `positive_last`, `c < 0` | Replace `<` with `<=` | The preceding `find` excludes every zero coefficient, so any coefficient reaching this comparison is nonzero and both comparisons agree. |

Boundary checks:

- `src/contfrac.rs::tests::subnormal_fractions_are_outside_the_exact_range`
  checks the smallest and largest subnormals and a subnormal power of two,
  each with both signs.
- `tests/mutants_4_contfrac_identify.rs::signed_zero_has_the_same_complete_continued_fraction`
  checks completion, count, output, and the untouched buffer tail for both float types.
- `tests/mutants_4_contfrac_identify.rs::zero_root_has_a_positive_last_nonzero_coefficient`
  checks the exact polynomial `x` with trailing zero coefficients for both float types.

Validation used cargo-mutants 27.1.0 with the requested command:

```sh
CARGO_NET_OFFLINE=true cargo mutants -p ricemath-expmath -f src/contfrac.rs -f src/identify.rs --no-shuffle -j 4 -o target/mutants-contfrac-identify
```

Both full runs tested 101 mutants: 89 caught, the four equivalent mutants above
missed, eight unviable, and no timeouts; exit status 2 reflects those four survivors.
The repeat run included the new tests. The three new tests each completed in
0.00 seconds in focused runs, and also passed in the gate's default and `no_std`
test suites. No production defect was found at the four reported sites.

The full gate was attempted after the repeat run with a writable cache and
system utilities preferred over the launcher's `find` wrapper:

```sh
PATH="/usr/bin:/bin:$PATH" XDG_CACHE_HOME="$PWD/target/check-cache" nice -n 10 tools/gate.sh
```

It passed the Rust default and `no_std` tests and the Go, C, Perl, WebAssembly,
Python, MATLAB, and Excel checks, then stopped at XLL clang-tidy 18.1.3:
`misc-include-cleaner` requires a direct header for `size_t` at
`excel-xll/src/xll.c:30` and `excel-xll/tests/harness.c:16`.
Both files are unchanged from the base and outside this row's permitted paths;
the gate did not reach `GATE GREEN`.
