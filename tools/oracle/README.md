# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (the oracle environment of the
ricemath projects; no package is installed for this repository). The gate does not run them; it checks
their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only Python text of the oracle: route O (exact integers and fractions, mpmath at 60 digits), route S (an independent calculation for each function), route X (numpy, scipy, the standard library) and the float model of each stated method (numpy float32 or float64 scalars, one rounding per operation). |
| `gen_fixtures.py` | The cases, the input error rows and the tolerance factors. Writes `cases.tsv`, `cases_f32.tsv` and `MANIFEST`, and prints the table of constants of the stub doc of `src/constants.rs`. It stops when routes O and S differ, when a float model misses route O, or when an LLL decision is near a tie. |

Run from the repository root (about 3 seconds):

```
nice -n 10 <python with mpmath, numpy, scipy> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate fails until
the generator is run again. Function rows do not run it and do not edit this directory.
