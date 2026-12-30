# Changelog

Scalar Rust batches: rational polynomial evaluation and reciprocal power series, with typed outer length errors and independent lane results.

Release notes for users of `ricemath-expmath`. The newest release is first.

## Unreleased

<!-- parts -->
- CI: the GitHub check runs with corrected tool versions in the shared gate image.

- COBOL: the program of the page prints no NUL bytes; it clears the NUL bytes of the error texts with `INSPECT ... REPLACING ALL LOW-VALUE BY SPACE` before the DISPLAY. `cobol/run-tests.sh` compiles the program of the page and compares its output with the page.
- Swift: package `swift/` (library, example, XCTest tests, `swift/gate.sh`) and its page, for Swift 6 on Linux.
- Pages for Kotlin, PHP, Swift and Visual Basic say that each package is in preparation and name the page to use now.
- The C shared library on Linux and macOS no longer records the build folder: a program that links with it finds it in a standard folder or through an rpath, and the release archives are checked for this.
- Wheels: each wheel build stages LICENSE-MIT, LICENSE-APACHE and NOTICE before `maturin build`, and each wheel job checks that its wheels carry them before the upload.

- Licence: the wheel, the npm package and the C archive carry NOTICE with LICENSE-MIT and LICENSE-APACHE; NOTICE ends with the licence texts of the crates compiled into them (`tools/third_party_notices.py`, checked by the gate). NOTICE now says libm is MIT only.

- Python source package: `tools/python/build_sdist.sh` builds it (the gate and `wheels.yml` both use it). It moves LICENSE-MIT, LICENSE-APACHE and NOTICE out of `python/` while maturin runs, because maturin stops when both places hold them, and puts them back on exit, also after a failure. `tests/build_sdist_licences.rs` checks this and that no workflow runs `maturin sdist` directly.
- Package: the gate and `release-ci.yml` run the tests from the unpacked crate package, as a user gets it; tests of the repository itself (`fn_docs`, `go_ports`, `lint_standard`, `python_version_gate`, `validation_report_coverage`, `repo_batch_spec`, `repo_doc_links`) are left out of the package and run in the gate only.
- Ada: the gate runs gnatcheck from `$HOME/.local/opt/gnatcheck/gate-bin` when that folder exists, and fails on any finding; the rules file is unchanged.
- Ada: the gate now builds and runs the AUnit tests and fails when gprbuild or AUnit is missing; the tests found one wrong Ada result: `Quadratic.Quadratic_Cf` raised an overflow for `P` or `Q` equal to the lowest integer, and now returns the invalid-input error.

- Every public function now has a register entry and a method section, shown in the docs and on the pages; open gaps are listed in [docs/pages/bibliography.md](docs/pages/bibliography.md). No result changes.

- CI: the `gate` workflow runs on pushes to `main`, `dev-*` and `release/**` and on tags, and on pull requests; a push of a `task/...` branch no longer starts a GitHub run.

- Python: a source package for systems with Rust and no wheel, and wheels for free-threaded Python 3.14t, built by `wheels.yml` (not on PyPI yet).
- COBOL: a user page at [cobol/README.md](cobol/README.md) with 13 new calls (farey_neighbors, simplest_between, hermite_normal_form, smith_normal_form, solve_integer, pell_negative, pell_nth, pell_general, pell_general_next, quadratic_cf, series_reciprocal, series_exp, series_log). The gate builds and runs the COBOL tests.
- Go README has sections for `Constant` and `ConstantDD`; Ada has `Constant_DD`, `Find_Poly` and `Identify_Linear`, and a user page at `docs/ada.md`. The other Ada functions in the list were there under CamelCase names.
- C release archives for Windows on ARM64, and for x86-64-v3 and x86-64-v4 on Linux and Windows (each replayed against the baseline results).
- Perl, Excel add-in and Excel XLL pages name `constant_dd` (and `constant`) as not offered, with the reason.

## 0.1.2 (2026-12-14)

The Rust crate `ricemath-expmath` 0.1.2 and the Python package `pyrmathexpmath` 0.1.2.

- ARM64 NEON batch kernels with the `simd` feature. Results keep the scalar bits. The gate requires ARM64 tools and tests both float types under QEMU.

- Plain-language pages for the library and for each function, in [docs/pages/functions.md](docs/pages/functions.md).
- A page for each language that has no package yet, in [docs/pages/under-construction.md](docs/pages/under-construction.md).

## 0.1.1 (2026-12-08)

The Rust crate `ricemath-expmath` 0.1.1 is on crates.io since 2026-12-08. The Python and JavaScript packages below have their first release, version 0.1.1, on 2026-12-11.

- Python: install `pyrmathexpmath` from PyPI. It calls the C library and has a checked example in [docs/python.md](docs/python.md).
- JavaScript and TypeScript: install `@ricemath/expmath` from npm. It uses a WebAssembly module with `f64` and `f32` calls, and has a checked example in [docs/wasm.md](docs/wasm.md).
- C library: static and shared library, a `no_std` static library, error codes without hidden state, caller-owned error details, and the header `capi/include/ricemath_expmath.h`. It has 15 functions, and 10 of them work in `f64` and `f32`. Build it from a checkout.

## 0.1.0 (2026-12-08)

The first release of the Rust crate `ricemath-expmath` on crates.io. Version 0.1.1 of the crate followed on the same day.

- Continued fractions: `cf_terms`, `convergents`, `cf_value`. Rational approximations: `best_rational`, `rational_within`. Quadratic irrationals and Pell: `sqrt_cf`, `pell`.
- Pade approximants: `pade`, `pade_eval`. Integer relations and lattice reduction: `pslq`, `lll_reduce`.
- Mathematical constants: `constant`, `constant_dd`, and the `Constant` enum. Constant recognition: `find_poly`, `identify_linear`.
- All 15 functions are available at the crate root, with the sealed `Float` trait and `Error`.
- `no_std`, no allocation and no unsafe code. `libm` is the only dependency.
- Tests check the results against exact integer values and high-precision values, in `f64` and `f32`.
