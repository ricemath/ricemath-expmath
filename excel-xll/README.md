# Excel XLL

The native Windows add-in registers the same worksheet functions as Office.js.
See [the XLL guide](../docs/excel-xll.md) for installation and worksheet arguments.

## Version

The native diagnostic export `const char *xll_version(void)` wraps
`rm_expmath_version`. It takes no arguments and returns the C library's
NUL-terminated version string. The library owns this storage; do not modify or
free it. It can be called before `xlAutoOpen`, without an Excel callback.
It is a native diagnostic rather than a worksheet formula.
The harness compares its result with the C version on repeated calls.

## Constants

The worksheet interface has no constant enum argument. It registers the same
functions as the Office.js add-in, which has no constant or constant-pair engine
export. These interface limitations for both constant forms are recorded in
[language coverage](../docs/language-coverage.md).
