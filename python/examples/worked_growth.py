"""Estimate a growth step with a Padé fraction."""

import pyrmathexpmath as rm

numerator, denominator = [0.0] * 2, [0.0] * 2
work = [0.0] * 2
rm.pade([1.0, 1.0, 0.5], numerator, denominator, work)
value = rm.pade_eval(numerator, denominator, 0.5)
print(f"{value:.10f}")
