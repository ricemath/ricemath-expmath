# Assistant descriptions

`functions.json` describes the 27 base functions exported by `pyrmathexpmath`.
The `_f32` forms are listed with their base function. Constants and Rust-only batch
functions are absent because the Python package does not export them.

Facts and dimensionless units come from `docs/pages/functions.md`, `docs/python.md`,
`spec/` and `docs/bibliography/`. Source keys retain the bibliography's status:
`ferguson1999` is listed there as unread; a key does not imply that a paper was read.
The generalized Pell representatives have the partial derivation noted in the bibliography.

Examples follow the Python API: `result` is the returned value, including `null` for
`None`. `written` records mathematical output buffers after the call. Scratch buffers
have no promised content. Checks copy arguments before calling, then verify both results
and written buffers. Quantity records are compact to keep the two catalog copies small.

Regenerate both copies after building the C library:
`PYTHONPATH=python python3 tools/check_assistant.py pyrmathexpmath --write`.
Run the same command without `--write` to check examples and the 32 search questions,
or with `--self-test` to verify that missing entries, wrong results and missed searches fail.
`tools/gate.d/40-assistant.sh` also builds and installs a wheel and runs the Node acceptance
tests, including an isolated `importlib.resources.files("pyrmathexpmath")` check.
