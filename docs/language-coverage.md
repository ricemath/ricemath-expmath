# Language coverage

Each language folder of this library should have each function of the C header. Some functions are not
in every language yet, and some cannot be. The list `tools/language_gaps.txt` has the functions that a
language does not have yet; it only becomes shorter. A function that a language cannot have is in the
table below with the technical reason. The check is `tools/check_language_functions.py`.

| language | function | reason |
| --- | --- | --- |
| excel | constant | The Office.js add-in has no enum argument interface and its wasm engine exports no constants; see docs/excel.md. |
| excel | constant_dd | The Office.js add-in has no enum argument interface and its wasm engine exports no constant pairs; see docs/excel.md. |
| excel-xll | constant | The XLL registers the same worksheet functions as Office.js and has no constant enum argument interface; see docs/excel-xll.md. |
| excel-xll | constant_dd | The XLL registers the same worksheet functions as Office.js and has no constant enum argument interface for pairs; see docs/excel-xll.md. |
