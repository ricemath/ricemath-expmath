# MATLAB and Octave functions

## Status

Not published on File Exchange or as an Octave package. The `ricemath.expmath`
namespace calls the Rust core through the C library and one MEX gateway.
The binary package requires Octave 8 or later and matches the platform and Octave
ABI of its MEX file. It is built locally, not downloaded or published.

## Build with Octave

From the repository root, with Cargo, Python 3, Octave and `mkoctfile` installed:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-expmath-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_expmath_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_expmath_mex.mex
```

In Octave, from the same directory:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/pkg');
run('matlab/examples/example.m');
archive = build_pkg(fullfile(tempdir(), 'ricemath-package'), ...
                    fullfile(pwd(), 'target/matlab/ricemath_expmath_mex.mex'));
pkg('install', '-local', archive);
```

`build_pkg` stages the helper sources, generated namespace, MEX, DESCRIPTION,
an INDEX from `gen_mex.py --list`, and both licence files under `out_dir`.
It rejects output inside the checkout and removes its temporary staging folder.
Python 3 is needed for the build inventory; the installed package needs neither
Python nor the checkout. Remove checkout paths before loading the package:

```octave
rmpath('matlab/src', 'matlab/generated', 'target/matlab');
pkg('load', 'ricemath-expmath');
r = ricemath.expmath.best_rational(0.5, 10);
pkg('unload', 'ricemath-expmath');
pkg('uninstall', '-local', 'ricemath-expmath');
```

## Build with MATLAB

Build the C static library with Cargo as above. On Linux, in MATLAB:

```octave
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_expmath_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_expmath_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Adapt linker libraries and output suffixes for other platforms. MATLAB requires
the owner's licence. MATLAB compilation and `checkcode` are owner steps (D54),
not run by the gate. Octave package management is for Octave only.

## API

All calls use the `ricemath.expmath` namespace. C exports below omit the common
`rm_expmath_` prefix. `varargin` is an optional final struct of explicit C buffer
lengths, for example `struct('terms_len', 1)` for a truncated `sqrt_cf` period.
See wrapper `help` and [the C API](c-api.md) for domains, constant codes and limits.
Arguments are dimensionless; lengths and iterations are counts.

| C export after `rm_expmath_` | MATLAB call and arguments | Result or struct fields |
|---|---|---|
| `best_rational` and `best_rational_f32` | `ricemath.expmath.best_rational(x, max_den)` | out_p, out_q |
| `cf_terms` and `cf_terms_f32` | `ricemath.expmath.cf_terms(x, terms_len, varargin)` | terms, out_n, out_complete |
| `cf_value` and `cf_value_f32` | `ricemath.expmath.cf_value(terms, varargin)` | array of the input shape, class of the C output; buffers are column vectors, matrices row-major |
| `constant` and `constant_f32` | `ricemath.expmath.constant(c)` | array of the input shape, class of the C output |
| `constant_dd` | `ricemath.expmath.constant_dd(c)` | out_hi, out_lo |
| `convergents` | `ricemath.expmath.convergents(terms, varargin)` | p, q |
| `farey_neighbors` and `farey_neighbors_f32` | `ricemath.expmath.farey_neighbors(p, q, n)` | left_num, left_den, right_num, right_den |
| `find_poly` and `find_poly_f32` | `ricemath.expmath.find_poly(x, max_coeff, max_iter, coeffs_len, varargin)` | array of the input shape, class of the C output; buffers are column vectors, matrices row-major |
| `hermite_normal_form` and `hermite_normal_form_f32` | `ricemath.expmath.hermite_normal_form(a, cols, varargin)` | a, out |
| `identify_linear` and `identify_linear_f32` | `ricemath.expmath.identify_linear(x, basis, max_coeff, max_iter, varargin)` | array of the input shape, class of the C output; buffers are column vectors, matrices row-major |
| `integer_kernel` and `integer_kernel_f32` | `ricemath.expmath.integer_kernel(a, cols, varargin)` | kernel, out |
| `lll_reduce` | `ricemath.expmath.lll_reduce(basis, dim, varargin)` | basis, out |
| `pade` and `pade_f32` | `ricemath.expmath.pade(c, num_len, den_len, varargin)` | num, den |
| `pade_eval` and `pade_eval_f32` | `ricemath.expmath.pade_eval(num, den, x, varargin)` | array of the input shape, class of the C output; buffers are column vectors, matrices row-major |
| `pell` | `ricemath.expmath.pell(n)` | out_x, out_y |
| `pell_general` and `pell_general_f32` | `ricemath.expmath.pell_general(n, c, varargin)` | out, out_count |
| `pell_general_next` and `pell_general_next_f32` | `ricemath.expmath.pell_general_next(n, x, y)` | out_x, out_y |
| `pell_negative` and `pell_negative_f32` | `ricemath.expmath.pell_negative(n)` | out_x, out_y |
| `pell_nth` and `pell_nth_f32` | `ricemath.expmath.pell_nth(n, k)` | out_x, out_y |
| `pslq` and `pslq_f32` | `ricemath.expmath.pslq(x, max_coeff, max_iter, varargin)` | rel, out |
| `quadratic_cf` and `quadratic_cf_f32` | `ricemath.expmath.quadratic_cf(p, q, d, varargin)` | terms, out_k, out_period |
| `rational_within` and `rational_within_f32` | `ricemath.expmath.rational_within(x, tol)` | out_p, out_q |
| `series_exp` and `series_exp_f32` | `ricemath.expmath.series_exp(f, out_len, varargin)` | array of the input shape, class of the C output; buffers are column vectors, matrices row-major |
| `series_log` and `series_log_f32` | `ricemath.expmath.series_log(f, out_len, varargin)` | array of the input shape, class of the C output; buffers are column vectors, matrices row-major |
| `series_reciprocal` and `series_reciprocal_f32` | `ricemath.expmath.series_reciprocal(f, out_len, varargin)` | array of the input shape, class of the C output; buffers are column vectors, matrices row-major |
| `simplest_between` and `simplest_between_f32` | `ricemath.expmath.simplest_between(p1, q1, p2, q2)` | out_p, out_q |
| `smith_normal_form` and `smith_normal_form_f32` | `ricemath.expmath.smith_normal_form(a, cols, varargin)` | a, diag, out |
| `solve_integer` and `solve_integer_f32` | `ricemath.expmath.solve_integer(a, cols, b, varargin)` | array of the input shape, class of the C output; buffers are column vectors, matrices row-major |
| `sqrt_cf` | `ricemath.expmath.sqrt_cf(n, varargin)` | terms, out_a0, out_period |
| `version` | `ricemath.expmath.version()` | char row, the version of the C library |

Floating-point inputs default to `double`. Any `single` input selects the `_f32`
export; floating outputs then have class `single`. Integer outputs retain their
C classes (`int64`, `uint64`, `uint32`, `int32`). Integer-only exports without
`_f32` are shared by both precision choices; `constant_dd` always returns doubles.
The optional buffer-length struct can also select `precision = 32`. Use integer
classes above the exact integer range of double. Invalid conversions throw.

Scalar calls broadcast compatible shapes and stretch scalars. Slice and buffer
functions take vectors, not batches of matrices. Buffer outputs are columns;
flatten matrices in row-major order, for example `reshape(A.', [], 1)`.
Returned buffers are trimmed to the successful result length. Padé coefficients
are in increasing powers; the denominator constant is one.

The one-output form `r = ricemath.expmath.pell(4)` throws with identifier
`ricemath:expmath:invalid_input` and the core reason. The two-output form
`[r, err] = ricemath.expmath.pell(4)` returns empty `r` and an error struct:
`status`, `code` (the same C code), `kind_name`, `field`, `reason`, and `message`.
On success `err` is empty. Other core identifiers use the suffix `no_value`,
`null_pointer`, `panic`, or `unknown_error`. Wrapper and gateway argument validation
throws `ricemath:expmath:invalid_input` even in the two-output form. Array errors
discard the whole result. `version()` returns a char row and has one output.
The C error helpers `rm_expmath_error_kind` and `rm_expmath_error_kind_name`
are used internally rather than exposed in the namespace.

## Bits

The MEX passes typed arrays to the C library without reimplementing mathematics.
`test_replay.m` replays Rust fixture results, comparing floats by IEEE bit pattern,
integers exactly, and errors by code and detail fields. The gate produces the TSV
using the Rust `fixture_results` example and sets `RICEMATH_EXPMATH_RESULTS`.
Floating work stays in the Rust core using `libm`, including single precision;
native MATLAB transcendental functions are not the reference for equal bits.

## Lint and tests

`tools/gate.sh` checks generated files with
`python3 -I tools/matlab/gen_mex.py --check`, runs `mh_style matlab`,
`mh_lint matlab` and `mh_metric --ci matlab` when installed, and lints the
gateway C with GCC, clang-tidy and cppcheck when available. It builds the MEX
with `mkoctfile --mex` and runs every `matlab/tests/test_*.m` through
`matlab/tests/run_tests.m`, including the fixture replay. After building the MEX,
run the focused checks with:

```sh
octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); test_docs(); test_pkg();"
```

`test_docs.m` checks the script block byte for byte and each output line, including
a negative test that changes an output line and requires its number in the error.
It also checks the API inventory. `test_pkg.m` builds and installs in a temporary
prefix and package list, loads the installed binding without checkout paths,
calls it, uninstalls it and removes temporary folders with `onCleanup`.
Package state is isolated in a child Octave process.
Lint exceptions require a reason and the smallest scope:
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`.

## Example

The script [example.m](../matlab/examples/example.m) prints:

```matlab
% Typical calls through the MATLAB/Octave namespace.
% Copyright (c) 2026 Kevin J. Rice
pi_value = ricemath.expmath.constant(0);
fprintf('pi: %.12g\n', pi_value);
fraction = ricemath.expmath.best_rational(pi_value, 1000);
fprintf('rational: %.12g/%.12g\n', double(fraction.out_p), double(fraction.out_q));
solution = ricemath.expmath.pell(61);
fprintf('pell: %.12g %.12g\n', double(solution.out_x), double(solution.out_y));
approximation = ricemath.expmath.pade([1, 1, 0.5], 2, 2);
fprintf('pade numerator: %.12g %.12g\n', approximation.num);
fprintf('pade denominator: %.12g %.12g\n', approximation.den);
polynomial = ricemath.expmath.find_poly(2, 10, 100, 2);
fprintf('polynomial: %.12g %.12g\n', double(polynomial));
[unused, err] = ricemath.expmath.pell(4);
fprintf('error: %.12g %s %s: %s\n', double(err.status), err.kind_name, err.field, err.reason);
```

<!-- expected output of matlab/examples/example.m -->
```text
pi: 3.14159265359
rational: 355/113
pell: 1766319049 226153980
pade numerator: 1 0.5
pade denominator: 1 -0.5
polynomial: -2 1
error: 257 invalid_input n: must not be a perfect square
```
