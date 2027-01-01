Start: inspect blood/expmath state, port expm1/expo2/hyperbolics following log2 port.
Read libm sources; writing 9 math_*.blood files, then check/table/tests.
Ports written+committed (math_expm1..tanhf). Now: hyperbolic.rs table rows, expo2 kernel row, check.blood dispatch, tests, PROVENANCE.
Blood replay bit-exact on 128978 rows. Next: native tests, PROVENANCE, lint.
Done: all written, tests pass (35 blood tests, replay 128978 rows). Final.
