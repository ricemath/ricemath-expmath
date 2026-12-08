# Milestone EXPMATH-MS-RELEASE-fa7bc5d4: Release: the next version

- EXPMATH-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB | npm package @ricemath/expmath: ship the .wasm, load() with no argument, npm publish job (trusted publishing) | 59826abcf09567175c23f55dfe7eae9717c3454c
- EXPMATH-PYTHON-PYO3-PYRMATHEXPMATH | Python pyrmathexpmath by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - EXPMATH-PYTHON-PYO3-PYRMATHEXPMATH-1 | pyrmathexpmath pyo3 (a): Cargo package python/pyo3 and the exception classes | 44d0c688a08bee2709f78bcc009d401babddede7
    - EXPMATH-PYTHON-WHEEL-PYRMATHEXPMATH | Python wheel pyrmathexpmath: the Rust C library inside a platform wheel, import package pyrmathexpmath, gate step, wheel workflow | ea9796578175dc63a6550dc038bf37547a141cc7
  - EXPMATH-PYTHON-PYO3-PYRMATHEXPMATH-2 | pyrmathexpmath pyo3 (b): every public function of the ctypes package, by source module | c3de82ec00a12a4423b8663aa4e26309b2a6b688
  - EXPMATH-PYTHON-PYO3-PYRMATHEXPMATH-3 | pyrmathexpmath pyo3 (c): import switch, replay, maturin wheel, CI workflow and docs | b061dca847ce86d6825863c42944b9c587ac1a91
