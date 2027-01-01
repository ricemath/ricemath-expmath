# Excel Office.js add-in

See [the Excel guide](../docs/excel.md) for installation, worksheet functions,
arguments and examples. The add-in calls the shared WebAssembly engine.

## Constants

The worksheet interface has no constant enum argument, and the shared engine
exports neither a scalar constant operation nor a double-double constant-pair
operation. These interface limitations are recorded in
[language coverage](../docs/language-coverage.md). Excel supplies `PI()` and
`EXP(1)` for its own scalar constants.
