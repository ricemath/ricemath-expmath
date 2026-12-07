Previously uncaught: 1; killed by this row: 0; equivalent: 1.

Tests are in `tests/mutants_6_identify.rs`. They pin the sign rule of `find_poly`
with exact mathematics. Production code is unchanged.

| Location | Mutation | Result and checkable reason |
| --- | --- | --- |
| `identify.rs:84:28`, `positive_last` | `<` to `<=` | Equivalent: the closure only sees the value that `.find(\|c\| *c != 0)` returned, so `c` is never 0 and `c < 0` and `c <= 0` give the same result. |
