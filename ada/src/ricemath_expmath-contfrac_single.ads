--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
with Ricemath_Expmath.Contfrac;

--  Single-precision continued fractions. Float arithmetic is not in SPARK.

package Ricemath_Expmath.Contfrac_Single is new
  Ricemath_Expmath.Contfrac (Float);
