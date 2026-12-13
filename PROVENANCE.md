# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S: constants, `lu_solve`, `pade`, `pslq`, high-precision floor and reciprocal), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | route X values (`polyval`) and the float model of the stated operations (float32 and float64 scalars) |
| scipy (`scipy.interpolate.pade`) | 1.18.1 | BSD-3-Clause | documentation | route X values of the Pade coefficients; source not read |
| Python standard library (`fractions`, `math`) | 3.14.4 | PSF-2.0 | documentation | exact integer and rational routes; `Fraction.limit_denominator` as route X of `best_rational` |
| Ferguson, H. R. P., Bailey, D. H. and Arno, S., Analysis of PSLQ (1999) | as published | paper (cite, no text copied) | text | PSLQ; not read for the seed (`read: none`) |
| Lenstra, A. K., Lenstra, H. W. and Lovasz, L. (1982) | as published | paper (cite, no text copied) | text | LLL; not read for the seed (`read: none`) |
| Bailey, D. H. and Borwein, J. M., papers on experimental mathematics (named by the plan row DISC-2) | as published | papers (cite, no text copied) | text | not read for the seed (`read: none`) |
| Baker, G. A. and Graves-Morris, P., Pade Approximants | as published | book (cite, no text copied) | text | not read for the seed (`read: none`) |

The oracle packages live in a separate Python environment (owner approval 2026-11-30). The seed session
CALLED mpmath, numpy and scipy for values only; it did not READ their source to write the Rust code. The
Rust code is written new from the mathematics (the Euclid algorithm on the exact binary fraction of a
float, the convergent recurrence, the backward evaluation of a continued fraction). The stub docs state the
other methods from the mathematics: the semiconvergent rule of best approximation, the `m, d, a`
recurrence of `sqrt(n)`, the linear system of Pade approximants with Gauss elimination, PSLQ with
`gamma = sqrt(4/3)`, LLL with `delta = 3/4`, double-double rounding. No upstream code is ported.

There is no independent LLL package among the routes (fpylll and fplll are GPL/LGPL and not installed):
the LLL rows are checked by an exact rational run, an f64 run and the reduction conditions. mpmath.pslq
and mpmath.pade are called as independent implementations; their source was not read.

Do not read (owner rule, see `AGENTS.md`): PARI/GP, GMP, MPFR, FLINT, `rug`, `malachite`, fplll, fpylll,
Numerical Recipes (any edition, also its code), GSL and any other GPL or LGPL code. Their existence may be
named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes or of mpmath while writing this repository. Nothing was downloaded.

Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04.

## Method citations

The specs in `spec/` record these citations with `read: none` and `locator: missing`. They name the mathematics. They do not claim that the source text was read.

| Source | Used for | Read |
|---|---|---|
| Ferguson, H. R. P., Bailey, D. H. and Arno, S., Analysis of PSLQ, an integer relation finding algorithm (1999) | PSLQ | none |
| Lenstra, A. K., Lenstra, H. W. and Lovasz, L. (1982), the LLL paper | LLL | none |
| Bailey, D. H. and Borwein, J. M., papers on experimental mathematics named by the plan | constant recognition; no specific locator recorded | none |
| Baker, G. A. and Graves-Morris, P., Pade Approximants | Pade approximants | none |
| Number theory textbooks for continued fractions and the Pell equation, and textbook definitions of the constants | continued fractions, Pell, constants; no specific titles or locators recorded | none |
| mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1, Python fractions | reference values only; the source was not read | none |
