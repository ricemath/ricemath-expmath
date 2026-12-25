# Methods of `constants`

Each section states what the function calculates, the steps that the code does, and the range. It is written from the code.

## constant

**What it calculates.** The `f32` or `f64` value nearest to a named constant.

**Steps in the code.**

1. Read the row of the constant from the internal table (`hi`, `lo`, `f32` columns).
2. When the type has 24 significand bits take the `f32` column; else take `hi`.
3. Convert with `Float::from_f64` (exact in both cases).

**Valid range and errors.** No input can fail. The table was printed by `tools/oracle/gen_fixtures.py` from mpmath at 60 digits.

**Source.** No source was read for this method. The steps above come from the code.

## constant_dd

**What it calculates.** A double-double pair `(hi, lo)`: `hi` is the nearest `f64`, `lo` the nearest `f64` to `constant - hi`.

**Steps in the code.**

1. Read the row of the constant from the internal table.
2. Return `(hi, lo)`.

**Valid range and errors.** No input can fail. For every constant `|lo| <= |hi| * f64::EPSILON / 2`.

**Source.** No source was read for this method. The steps above come from the code.
