"""Estimate circumference from a measured diameter."""

import math

import pyrmathexpmath as rm

p, q = rm.best_rational(math.pi, 113)
print(f"{p}/{q}")
