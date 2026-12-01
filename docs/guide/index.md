# Choose a function for experimental mathematics

Choose a Rust function for continued fractions, rational approximation, Pell
equations, Padé approximation, PSLQ integer relations, lattice reduction or
mathematical constants. Mathematical quantities in these guides are dimensionless.

## What you can compute

These pages follow the task groups and order in the [README](../../README.md#what-you-can-compute).
Each page gives a runnable example, input rules, errors and measured validation results.

- [Expand continued fractions and compute convergents](continued-fractions-and-convergents.md) — Expand the exact binary float with `cf_terms`, compute rational convergents with `convergents`, and evaluate terms with `cf_value`.
- [Find rational approximations](best-rational-approximations.md) — Use `best_rational` for a denominator bound or `rational_within` for an absolute tolerance.
- [Compute square-root periods and solve the Pell equation](square-root-periods-and-pell-equation.md) — Use `sqrt_cf` for a periodic expansion and `pell` for the fundamental positive integer solution.
- [Build and evaluate Padé approximants](pade-approximants-from-series.md) — Construct a rational function from Taylor coefficients with `pade` and evaluate it with `pade_eval`.
- [Find integer relations with PSLQ](pslq-integer-relations.md) — Search for candidate integer coefficients relating supplied floats with `pslq`.
- [Reduce small lattice bases with LLL](lll-lattice-basis-reduction.md) — Reduce integer row vectors in place with `lll_reduce`.
- [Retrieve mathematical constants and double-double pairs](mathematical-constants-double-double.md) — Select named constants as `f32`, `f64` or paired `f64` components with `constant` and `constant_dd`.
- [Recognize polynomial and linear relations](recognize-constants-with-pslq.md) — Guess a polynomial with `find_poly` or a rational combination of supplied constants with `identify_linear`.

## Which function do I need?

| Question or search words | Function and guide |
|---|---|
| How do I expand a decimal or float into a simple continued fraction, compute convergents, or recover its value? | [`cf_terms`, `convergents`, `cf_value`](continued-fractions-and-convergents.md) |
| What is the nearest fraction with a maximum denominator? What is the simplest fraction within an absolute error tolerance? | [`best_rational`, `rational_within`](best-rational-approximations.md) |
| What is the repeating period of sqrt(n)? How do I solve the Pell equation x² − n y² = 1? | [`sqrt_cf`, `pell`](square-root-periods-and-pell-equation.md) |
| How do I turn a Taylor or power series into a rational approximation, a Padé (Pade) approximant, and evaluate it? | [`pade`, `pade_eval`](pade-approximants-from-series.md) |
| Are these floating values related by small integers? Where is the Ferguson–Bailey–Arno integer relation algorithm? | [`pslq`](pslq-integer-relations.md) |
| How do I shorten an integer lattice basis with Lenstra–Lenstra–Lovász reduction or LLL? | [`lll_reduce`](lll-lattice-basis-reduction.md) |
| How do I get pi, Euler–Mascheroni gamma, Apéry zeta(3), Catalan, Khinchin or Glaisher–Kinkelin constants? Can I retain a double-double hi/lo pair? | [`constant`, `constant_dd`](mathematical-constants-double-double.md) |
| What integer polynomial might have this number as a root? Can I recognize it as a rational linear combination of known constants? | [`find_poly`, `identify_linear`](recognize-constants-with-pslq.md) |

For a fraction of a single number, start with rational approximation. For a
rational function of a variable, start with Padé approximation. For relations among
floats use PSLQ; for a supplied integer lattice basis use LLL.

## Check limits and validation

The [public function index](../../README.md#find-a-function) lists all root
functions. The [specifications](../../spec/), [validation report](../validation-report.json)
and [plan](../../PLAN.md) define implemented ranges and measured results.
PSLQ and recognition give candidates, not proofs. Double-double constants require
keeping both components; ordinary `f64` addition discards the extra precision.
