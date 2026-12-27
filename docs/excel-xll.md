# Excel XLL

The XLL is a native add-in file for **64-bit Excel for Windows only**. It registers the same worksheet functions as the Office.js add-in.

## Install

The XLL supports **64-bit Excel for Windows only**. It is not published. The add-in is never code-signed. There is no
signing step or certificate placeholder in the build.

### Which route

Use the [Office.js add-in](excel.md) where supported on Excel for the web, Mac,
and Windows. Use the XLL for Windows desktop Excel without a web server. Native
calls avoid the web transport and can be faster on large sheets. Both routes register the same names, `EXPMATH.<ID>`.
**Load only one route at a time.** The XLL needs no Office.js runtime or wasm file.

### Build

Run from the repository root. Prerequisites are Rust with the
`x86_64-pc-windows-gnu` target and mingw-w64 (`x86_64-w64-mingw32-gcc`).
Install toolchains separately; the build is offline and does not install them.
Build the C static library with:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-expmath-capi
```

The artifact is `target/xll/ricemath_expmath.xll`. No SDK download, signing
operation or certificate is part of the build.

### Install and unblock

Do these steps by hand on your computer, on Windows.

1. Copy `ricemath_expmath.xll` to a trusted local folder. Keep the file there;
   Excel stores its path. Use only a build whose origin you trust.
2. For a downloaded file, right-click the copied XLL, choose **Properties**,
   tick **Unblock** on the General tab, then choose **Apply** and **OK**.
   If the Unblock box is absent, the file may have no download mark.
3. In 64-bit Excel for Windows, open **File > Options > Add-ins**. Choose
   **Excel Add-ins** in Manage, select **Go**, then **Browse** to the XLL.
   Enable its checkbox and select **OK**. Unload the Office.js route first.
4. Try a formula from the example below. Leave space for array results.

The add-in is never code-signed. Windows SmartScreen or Excel may warn about
an unsigned add-in. Unblock removes the download mark; it does not sign the
file or establish trust. Organization policy may still block it. Ask your
administrator to approve use under that policy; do not disable protections.

## Functions

All arguments and results are unitless. Counts, capacities and iteration limits
count elements or iterations, not bytes. Arguments below follow worksheet order.
Ranges flatten row by row. Coefficients are in increasing powers. Every array
result spills into one row; keep neighboring cells clear. Calculations use f64.

Scalar integer arguments must be exact Excel numbers: signed values are limited
to ±2^53 and unsigned values to 0..2^53; u32 arguments are limited to 0..2^32-1.
There is no digit-text interface. Integer range cells must represent i64 values;
Excel may already have rounded large integers. Integer outputs convert to Excel
doubles and may lose precision above 2^53. Use the [C API](c-api.md) for exact
64-bit integer transport. Unless a smaller limit applies, capacities are integer
counts from 0 through 16382. The total output row cannot exceed 16384 cells.
Core domains and smaller dimension limits still apply; see the [specs](../spec/).

| Excel name | Arguments (all unitless) | C function |
| --- | --- | --- |
| `EXPMATH.CF_TERMS` | x: finite real, zero or 2^-62 ≤ magnitude < 2^62; terms: capacity 1..16382. | `rm_expmath_cf_terms` |
| `EXPMATH.CONVERGENTS` | terms: nonempty integer range, later terms ≥ 1; p, q: capacities both equal to the term count (at most 8191). | `rm_expmath_convergents` |
| `EXPMATH.CF_VALUE` | terms: nonempty integer range, later terms ≥ 1. | `rm_expmath_cf_value` |
| `EXPMATH.LLL_REDUCE` | basis: integer range, 1..8 vectors, entry magnitude ≤ 2^20; dim: dimension 1..8 dividing the entry count. | `rm_expmath_lll_reduce` |
| `EXPMATH.HERMITE_NORMAL_FORM` | a: integer matrix, 1..8 rows and columns, entry magnitude ≤ 2^20; cols: column count. | `rm_expmath_hermite_normal_form` |
| `EXPMATH.SMITH_NORMAL_FORM` | a: integer matrix, 1..8 rows and columns, entry magnitude ≤ 2^20; cols: column count; diag: capacity at least min(rows, cols). | `rm_expmath_smith_normal_form` |
| `EXPMATH.INTEGER_KERNEL` | a: integer matrix, positive rows and columns with rows + cols ≤ 8, entry magnitude ≤ 2^20; cols: column count; kernel: capacity at least cols * cols. | `rm_expmath_integer_kernel` |
| `EXPMATH.SOLVE_INTEGER` | a: integer matrix, positive rows and columns with rows + cols ≤ 8, entry magnitude ≤ 2^20; cols: column count; b: integer right-hand-side range, one per row; x: capacity equal to cols. | `rm_expmath_solve_integer` |
| `EXPMATH.PADE` | c: finite coefficient range, at least num + den - 1 entries; num, den: positive capacities; work: capacity at least (den - 1) * den; input plus all three capacities ≤ 16382. | `rm_expmath_pade` |
| `EXPMATH.PADE_EVAL` | num, den: nonempty finite coefficient ranges, combined length ≤ 16382; x: finite evaluation point. | `rm_expmath_pade_eval` |
| `EXPMATH.SERIES_RECIPROCAL` | f: finite coefficient range, length 1..32; f[0] nonzero. | `rm_expmath_series_reciprocal` |
| `EXPMATH.SERIES_EXP` | f: finite coefficient range, length 1..32. | `rm_expmath_series_exp` |
| `EXPMATH.SERIES_LOG` | f: finite coefficient range, length 1..32; f[0] positive. | `rm_expmath_series_log` |
| `EXPMATH.PSLQ` | x: finite range of 2..8 values; max_coeff: positive integer; max_iter: u32 iteration limit; rel: capacity equal to x length. | `rm_expmath_pslq` |
| `EXPMATH.FIND_POLY` | x: finite real; max_coeff: positive integer; max_iter: u32 iteration limit; coeffs: capacity 2..8. | `rm_expmath_find_poly` |
| `EXPMATH.IDENTIFY_LINEAR` | x: finite real; basis: finite range of 1..7 constants; max_coeff: positive integer; max_iter: u32 iteration limit; coeffs: capacity equal to basis length + 1. | `rm_expmath_identify_linear` |
| `EXPMATH.SQRT_CF` | n: nonnegative integer, including squares; terms: capacity. | `rm_expmath_sqrt_cf` |
| `EXPMATH.PELL` | n: nonnegative nonsquare integer. | `rm_expmath_pell` |
| `EXPMATH.QUADRATIC_CF` | p, q: integers with magnitude ≤ 2^20; q nonzero and divides d - p*p; d: nonsquare integer 0..2^20; terms: capacity. | `rm_expmath_quadratic_cf` |
| `EXPMATH.PELL_NEGATIVE` | n: nonnegative nonsquare integer. | `rm_expmath_pell_negative` |
| `EXPMATH.PELL_NTH` | n: nonnegative nonsquare integer; k: positive u32 solution index. | `rm_expmath_pell_nth` |
| `EXPMATH.PELL_GENERAL` | n: nonsquare integer ≥ 2; c: integer with 0 < c*c < n; out: pair capacity 0..8191. | `rm_expmath_pell_general` |
| `EXPMATH.PELL_GENERAL_NEXT` | n: nonsquare integer ≥ 2; x, y: nonnegative integer solution coordinates, y positive. | `rm_expmath_pell_general_next` |
| `EXPMATH.FAREY_NEIGHBORS` | p: integer numerator, magnitude ≤ 2^31, coprime to q; q: denominator 1..2^31; n: order q..2^31. | `rm_expmath_farey_neighbors` |
| `EXPMATH.SIMPLEST_BETWEEN` | p1, q1, p2, q2: reduced left and right fraction numerators and denominators; numerator magnitudes ≤ 2^31, denominators 1..2^31; left < right. | `rm_expmath_simplest_between` |
| `EXPMATH.BEST_RATIONAL` | x: finite real, zero or 2^-30 ≤ magnitude < 2^30; max_den: integer denominator bound 1..2^31. | `rm_expmath_best_rational` |
| `EXPMATH.RATIONAL_WITHIN` | x: finite real, zero or 2^-30 ≤ magnitude < 2^30; tol: finite tolerance 2^-30..2^30. | `rm_expmath_rational_within` |

Not in this language: constant, constant_dd. A worksheet function would need the constant enum as an
argument, and the XLL has no registered function with an enum argument. Excel has `PI()` and `EXP(1)`,
and a cell can hold a constant typed from a reference table.

No UDF takes a constant enum or an error-kind enum as an argument. The twelve
C constant codes (0..11) have no registered XLL function. For interoperability,
Excel value type numbers used by the declarations are number 1, string 2,
Boolean 4, error 16, array 64 and integer 2048. Error numbers are 15 (`#VALUE!`)
and 36 (`#NUM!`); they are returned as error cells, not numeric results.

Output rows use these orders:

- `CF_TERMS`: n, complete (numeric 0 or 1), terms. `CONVERGENTS`: all p, then all q.
  `CF_VALUE` returns a scalar.
- `LLL_REDUCE`: swaps, basis. `HERMITE_NORMAL_FORM`: rank, matrix.
  `SMITH_NORMAL_FORM`: rank, diagonal, matrix. `INTEGER_KERNEL`: dimension, kernel.
  `SOLVE_INTEGER`: solution vector.
- `PADE`: numerator, denominator. `PADE_EVAL` returns a scalar. Each `SERIES_*`
  returns a coefficient row with the input length; there is no output argument.
- `PSLQ`: iterations, relation. `FIND_POLY`: polynomial coefficients.
  `IDENTIFY_LINEAR`: x coefficient, then basis coefficients. Recognition and
  PSLQ return numerical candidates, not proofs.
- `SQRT_CF`: a0, period length, terms. `QUADRATIC_CF`: prefix length, period
  length, terms. Pell functions: x, y. `PELL_GENERAL`: full count, then x,y pairs.
- `FAREY_NEIGHBORS`: left numerator, left denominator, right numerator, right
  denominator. `SIMPLEST_BETWEEN`, `BEST_RATIONAL`, `RATIONAL_WITHIN`: p, q.

Capacity-sized outputs can contain zero-filled unused entries. Read the returned
length or count; a full count can exceed the supplied capacity. `PADE` workspace
is internal to the call and is not returned. Scratch and output capacity limits
can reject a request before the core call.

## Errors

Invalid numerical arguments and unavailable numerical results give `#NUM!`.
This includes nonfinite inputs, wrong capacities, integer overflow, a perfect
square passed to `PELL`, a singular Padé system and failure to find a relation.
A zero denominator at `PADE_EVAL` also gives `#NUM!`. Failed range coercion or
nonnumeric range cells are treated as invalid input and give `#NUM!`.
Other C errors (including a caught panic or an unexpected internal error) give
`#VALUE!`. Excel can reject a formula before calling the XLL. The XLL returns
Excel error codes without the detailed field/reason strings of the C API.

## The declarations

`excel-xll/src/xll_abi.h` contains our own interoperability declarations from
public Excel C API reference facts, as recorded in [PROVENANCE.md](../PROVENANCE.md).
The declaration text is our own and uses this project's **MIT OR Apache-2.0**
licence. No Microsoft SDK file or sample code is in the tree or fetched for the
build. The declarations cover only the needed 64-bit interface.

Compile-time size checks pin pointers to 8 bytes, XCHAR to 2 bytes, XLOPER12 to
32 bytes, and its type tag offset to 24 bytes. The 24-byte union and 8-byte
alignment account for that layout. These checks detect incompatible layouts;
the harness supplies the Excel callback and checks registration and coercion.
It does not replace a manual test in Excel.

## Example

The harness calls three modules (continued fractions, quadratic and Padé) and
one `#NUM!` case through exported XLL functions. It prints numbers with twelve
significant digits, including trailing zeros; spill columns are comma-separated.
The formulas below use English-locale argument separators. Adjust them for the
Excel locale. This block is checked, not an independent reference fixture.

<!-- expected output of the XLL harness example -->
```text
=EXPMATH.CF_VALUE({1,2,2}) | 1.40000000000
=EXPMATH.PELL(2) | 3.00000000000, 2.00000000000
=EXPMATH.PADE_EVAL({1,0.5},{1,-0.5},0.5) | 1.66666666667
=EXPMATH.PELL(4) | #NUM!
```

## Technical notes

These notes are for people who maintain the XLL.

### Build steps

Run from the repository root. Prerequisites are Rust with the
`x86_64-pc-windows-gnu` target, mingw-w64 (`x86_64-w64-mingw32-gcc`), and the
normal project gate tools. Wine is needed to execute the cross-built harness.
Install toolchains separately; the gate builds offline and does not install them.

```sh
nice -n 10 tools/gate.sh
```

The XLL gate steps build the C static library, cross-build the XLL and harness,
run static analysis, then execute the harness under Wine. The artifact is
`target/xll/ricemath_expmath.xll`; the harness is `target/xll/harness.exe`.
The Rust build command used by these steps is:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-expmath-capi
```

The gate also obtains native link libraries with `cargo rustc --print
native-static-libs`. It links `excel-xll/src/xll.c` with the static library using
`-static-libgcc -shared`; it links `excel-xll/tests/harness.c` as the executable.
`docs.inc` and `replay.inc` are included in that translation unit. No SDK download,
signing operation or certificate is part of the build. A successful complete
gate ends with `GATE GREEN`; inspect `SKIPPED:` messages for missing tools.

### Lint and tests

The gate's mingw-w64 flags are:

```text
-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion
-Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align
-Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
-Icapi/include -Iexcel-xll/src
```

Clang-tidy uses `excel-xll/.clang-tidy`, warnings as errors, the Windows target,
C11, the project include paths and the mingw-w64 system include directory.
Cppcheck uses `--platform=win64 --enable=warning,style,performance,portability
--error-exitcode=1 --inline-suppr --std=c11 --quiet` and both include paths.
The gate analyzes `xll.c` and `harness.c`, including the test C files they include.
Exceptions must use `// NOLINT(<check>): <reason>` for clang-tidy or
`// cppcheck-suppress <id> ; <reason>` for cppcheck.

The harness checks registration of every UDF, C result bits, invalid inputs,
range coercion, and generated fixture replay. It reads fixture results from the
Rust wasm example; it does not generate or edit the fixture values. Run the same
Wine harness step from the repository root after building:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-expmath-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_expmath.xll target/xll/fixture_results.tsv tests/fixtures
```

The prefix is isolated in `target/xll/wine`. DLL overrides disable `mscoree` and
`mshtml` so Wine needs neither its .NET nor HTML component for this harness.
`excel-xll/tests/docs.inc` checks one table entry for every registered Excel id,
then compares the marked text block with results of the exported UDFs. A
missing document or changed example fails; the first differing line is printed.
To check only registration and this document, use the same Wine command with
`--docs-only` in place of the fixture-results argument and omit `tests/fixtures`.
The normal gate still runs the full harness and fixture replay.
The gate does not test installation, SmartScreen, or an Excel UI session.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
