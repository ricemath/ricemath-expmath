--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--  Rational approximations. All values are dimensionless.

generic
   type Real is digits <>;
package Ricemath_Expmath.Rational with
    SPARK_Mode => Off  --  Float input and exact 128-bit integer arithmetic.
is
   subtype Integer_64 is Long_Long_Integer;
   subtype Unsigned_32 is Long_Long_Integer range 0 .. 2**32 - 1;
   type Fraction is record
      Numerator   : Integer_64;
      Denominator : Unsigned_32;
   end record;
   type Farey_Pair is record
      Left, Right : Fraction;
   end record;
   package Fraction_Results is new Results (Fraction);
   subtype Fraction_Result is Fraction_Results.Result;
   package Pair_Results is new Results (Farey_Pair);
   subtype Pair_Result is Pair_Results.Result;

   --  Neighbors of reduced p/q among fractions with denominator <= n.
   --  Invalid_Input: q (zero), p (not reduced or |p| > 2^31), n (< q or
   --  > 2^31), in this order. No_Value: result outside i64 or u32.
   function Farey_Neighbors
     (P : Integer_64; Q, N : Unsigned_32) return Pair_Result;

   --  Simplest fraction strictly between p1/q1 < p2/q2; an integer inside
   --  wins, the one nearest zero. Invalid_Input: q1, q2 (zero), p1
   --  (|p1| > 2^31), p2 (|p2| > 2^31 or interval not ordered), in order.
   function Simplest_Between
     (P1 : Integer_64; Q1 : Unsigned_32; P2 : Integer_64; Q2 : Unsigned_32)
      return Fraction_Result;

   --  Nearest p/q to the exact value of x with 1 <= q <= max_den. A tie goes
   --  to the smaller q, then the smaller p. Invalid_Input: x (nonfinite),
   --  max_den (outside 1 .. 2^31). No_Value: nonzero |x| outside
   --  [2^-30, 2^30).
   function Best_Rational
     (X : Real; Max_Den : Long_Long_Integer) return Fraction_Result;

   --  Smallest-denominator p/q in [x - tol, x + tol], exact. For q = 1 the
   --  integer nearest x, a tie to the smaller. Invalid_Input: x (nonfinite),
   --  tol (nonfinite or outside [2^-30, 2^30]). No_Value: |x| range as above.
   function Rational_Within (X, Tol : Real) return Fraction_Result;
end Ricemath_Expmath.Rational;
