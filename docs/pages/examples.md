# Worked examples

These examples show how number tools can support ordinary measurements and calculations.

## Estimate a circular part from its diameter

A workshop measures a circular part with a diameter of 100 mm. The ratio of circumference to diameter has no unit, so a short fraction can help with a quick estimate.

```rust
use ricemath_expmath::best_rational;

let (p, q) = best_rational(core::f64::consts::PI, 113)?;
println!("{p}/{q}");
```

```python
"""Estimate circumference from a measured diameter."""

import math

import pyrmathexpmath as rm

p, q = rm.best_rational(math.pi, 113)
print(f"{p}/{q}")
```

```text
355/113
```

The fraction lets the person estimate circumference as diameter times 355/113.

## Check a square panel diagonal

A panel has sides of 1 m and √2 m, so its diagonal is √3 m. The integer equation gives a short whole-number approximation to that length.

```rust
use ricemath_expmath::pell;

let (x, y) = pell(3)?;
println!("x={x}, y={y}");
```

```python
"""Check a panel diagonal with a Pell solution."""

import pyrmathexpmath as rm

x, y = rm.pell(3)
print(f"x={x}, y={y}")
```

```text
x=2, y=1
```

The result satisfies 2² − 3 × 1² = 1, so 2 is a whole-number approximation to the diagonal length in metres.

## Approximate one step of growth

A dimensionless growth model uses the first three coefficients of exp(x), and the step size is 0.5. A Padé fraction gives a compact estimate.

```rust
use ricemath_expmath::{pade, pade_eval};

let coefficients = [1.0_f64, 1.0, 0.5];
let (mut numerator, mut denominator, mut work) = ([0.0; 2], [0.0; 2], [0.0; 2]);
pade(&coefficients, &mut numerator, &mut denominator, &mut work)?;
let value = pade_eval(&numerator, &denominator, 0.5)?;
println!("{value:.10}");
```

```python
"""Estimate a growth step with a Padé fraction."""

import pyrmathexpmath as rm

numerator, denominator = [0.0] * 2, [0.0] * 2
work = [0.0] * 2
rm.pade([1.0, 1.0, 0.5], numerator, denominator, work)
value = rm.pade_eval(numerator, denominator, 0.5)
print(f"{value:.10f}")
```

```text
1.6666666667
```

The result is a compact estimate of the growth factor for that step.
