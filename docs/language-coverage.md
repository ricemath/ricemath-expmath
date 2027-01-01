# Language coverage

Each language folder of this library should have each function of the C header. Some functions are not
in every language yet, and some cannot be. The list `tools/language_gaps.txt` has the functions that a
language does not have yet; it only becomes shorter. A function that a language cannot have is in the
table below with the technical reason. The check is `tools/check_language_functions.py`.

| language | function | reason |
| --- | --- | --- |
<<<<<<< HEAD
| wasm | cf_terms_ratio | the forms of this language come with its own task |
| wasm | cf_terms_i64 | the forms of this language come with its own task |
| wasm | find_poly_ratio | the forms of this language come with its own task |
| wasm | find_poly_i64 | the forms of this language come with its own task |
| wasm | best_rational_ratio | the forms of this language come with its own task |
| wasm | best_rational_i64 | the forms of this language come with its own task |
| wasm | rational_within_ratio | the forms of this language come with its own task |
| wasm | rational_within_i64 | the forms of this language come with its own task |
| wasm | constant_dd_f32 | the forms of this language come with its own task |
| go | cf_terms_ratio | the forms of this language come with its own task |
| go | cf_terms_i64 | the forms of this language come with its own task |
| go | find_poly_ratio | the forms of this language come with its own task |
| go | find_poly_i64 | the forms of this language come with its own task |
| go | best_rational_ratio | the forms of this language come with its own task |
| go | best_rational_i64 | the forms of this language come with its own task |
| go | rational_within_ratio | the forms of this language come with its own task |
| go | rational_within_i64 | the forms of this language come with its own task |
| go | constant_dd_f32 | the forms of this language come with its own task |
| ada | cf_terms_ratio | the forms of this language come with its own task |
| ada | cf_terms_i64 | the forms of this language come with its own task |
| ada | find_poly_ratio | the forms of this language come with its own task |
| ada | find_poly_i64 | the forms of this language come with its own task |
| ada | best_rational_ratio | the forms of this language come with its own task |
| ada | best_rational_i64 | the forms of this language come with its own task |
| ada | rational_within_ratio | the forms of this language come with its own task |
| ada | rational_within_i64 | the forms of this language come with its own task |
| ada | constant_dd_f32 | the forms of this language come with its own task |
| r | cf_terms_ratio | the forms of this language come with its own task |
| r | cf_terms_i64 | the forms of this language come with its own task |
| r | find_poly_ratio | the forms of this language come with its own task |
| r | find_poly_i64 | the forms of this language come with its own task |
| r | best_rational_ratio | the forms of this language come with its own task |
| r | best_rational_i64 | the forms of this language come with its own task |
| r | rational_within_ratio | the forms of this language come with its own task |
| r | rational_within_i64 | the forms of this language come with its own task |
| r | constant_dd_f32 | the forms of this language come with its own task |
| java | cf_terms_ratio | the forms of this language come with its own task |
| java | cf_terms_i64 | the forms of this language come with its own task |
| java | find_poly_ratio | the forms of this language come with its own task |
| java | find_poly_i64 | the forms of this language come with its own task |
| java | best_rational_ratio | the forms of this language come with its own task |
| java | best_rational_i64 | the forms of this language come with its own task |
| java | rational_within_ratio | the forms of this language come with its own task |
| java | rational_within_i64 | the forms of this language come with its own task |
| java | constant_dd_f32 | the forms of this language come with its own task |
| csharp | cf_terms_ratio | the forms of this language come with its own task |
| csharp | cf_terms_i64 | the forms of this language come with its own task |
| csharp | find_poly_ratio | the forms of this language come with its own task |
| csharp | find_poly_i64 | the forms of this language come with its own task |
| csharp | best_rational_ratio | the forms of this language come with its own task |
| csharp | best_rational_i64 | the forms of this language come with its own task |
| csharp | rational_within_ratio | the forms of this language come with its own task |
| csharp | rational_within_i64 | the forms of this language come with its own task |
| csharp | constant_dd_f32 | the forms of this language come with its own task |
| fortran | cf_terms_ratio | the forms of this language come with its own task |
| fortran | cf_terms_i64 | the forms of this language come with its own task |
| fortran | find_poly_ratio | the forms of this language come with its own task |
| fortran | find_poly_i64 | the forms of this language come with its own task |
| fortran | best_rational_ratio | the forms of this language come with its own task |
| fortran | best_rational_i64 | the forms of this language come with its own task |
| fortran | rational_within_ratio | the forms of this language come with its own task |
| fortran | rational_within_i64 | the forms of this language come with its own task |
| fortran | constant_dd_f32 | the forms of this language come with its own task |
| cobol | cf_terms_ratio | the forms of this language come with its own task |
| cobol | cf_terms_i64 | the forms of this language come with its own task |
| cobol | find_poly_ratio | the forms of this language come with its own task |
| cobol | find_poly_i64 | the forms of this language come with its own task |
| cobol | best_rational_ratio | the forms of this language come with its own task |
| cobol | best_rational_i64 | the forms of this language come with its own task |
| cobol | rational_within_ratio | the forms of this language come with its own task |
| cobol | rational_within_i64 | the forms of this language come with its own task |
| cobol | constant_dd_f32 | the forms of this language come with its own task |
| perl | cf_terms_ratio | the forms of this language come with its own task |
| perl | cf_terms_i64 | the forms of this language come with its own task |
| perl | find_poly_ratio | the forms of this language come with its own task |
| perl | find_poly_i64 | the forms of this language come with its own task |
| perl | best_rational_ratio | the forms of this language come with its own task |
| perl | best_rational_i64 | the forms of this language come with its own task |
| perl | rational_within_ratio | the forms of this language come with its own task |
| perl | rational_within_i64 | the forms of this language come with its own task |
| perl | constant_dd_f32 | the forms of this language come with its own task |
| matlab | cf_terms_ratio | the forms of this language come with its own task |
| matlab | cf_terms_i64 | the forms of this language come with its own task |
| matlab | find_poly_ratio | the forms of this language come with its own task |
| matlab | find_poly_i64 | the forms of this language come with its own task |
| matlab | best_rational_ratio | the forms of this language come with its own task |
| matlab | best_rational_i64 | the forms of this language come with its own task |
| matlab | rational_within_ratio | the forms of this language come with its own task |
| matlab | rational_within_i64 | the forms of this language come with its own task |
| matlab | constant_dd_f32 | the forms of this language come with its own task |
| excel | cf_terms_ratio | the forms of this language come with its own task |
| excel | cf_terms_i64 | the forms of this language come with its own task |
| excel | find_poly_ratio | the forms of this language come with its own task |
| excel | find_poly_i64 | the forms of this language come with its own task |
| excel | best_rational_ratio | the forms of this language come with its own task |
| excel | best_rational_i64 | the forms of this language come with its own task |
| excel | rational_within_ratio | the forms of this language come with its own task |
| excel | rational_within_i64 | the forms of this language come with its own task |
| excel | constant_dd_f32 | the forms of this language come with its own task |
| excel-xll | cf_terms_ratio | the forms of this language come with its own task |
| excel-xll | cf_terms_i64 | the forms of this language come with its own task |
| excel-xll | find_poly_ratio | the forms of this language come with its own task |
| excel-xll | find_poly_i64 | the forms of this language come with its own task |
| excel-xll | best_rational_ratio | the forms of this language come with its own task |
| excel-xll | best_rational_i64 | the forms of this language come with its own task |
| excel-xll | rational_within_ratio | the forms of this language come with its own task |
| excel-xll | rational_within_i64 | the forms of this language come with its own task |
| excel-xll | constant_dd_f32 | the forms of this language come with its own task |
=======
| excel | constant | The Office.js add-in has no enum argument interface and its wasm engine exports no constants; see docs/excel.md. |
| excel | constant_dd | The Office.js add-in has no enum argument interface and its wasm engine exports no constant pairs; see docs/excel.md. |
| excel-xll | constant | The XLL registers the same worksheet functions as Office.js and has no constant enum argument interface; see docs/excel-xll.md. |
| excel-xll | constant_dd | The XLL registers the same worksheet functions as Office.js and has no constant enum argument interface for pairs; see docs/excel-xll.md. |
>>>>>>> 4fa773d64ddbed142ad30ecf34dfd38ce80caa5f
