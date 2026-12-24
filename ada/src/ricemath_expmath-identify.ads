--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

with Ricemath_Expmath.Pslq;

generic
   type Real is digits <>;
package Ricemath_Expmath.Identify with
    SPARK_Mode => Off  --  Float powers and the PSLQ search.
is
   package P is new Ricemath_Expmath.Pslq (Real);
   subtype Real_Array is P.Real_Array;
   subtype Integer_Array is P.Integer_Array;
   subtype Iterations is P.Iterations;
   subtype Outcome is P.Outcome;
   --  Dimensionless integers c_0 .. c_d with sum (c_i * x**i) ~= 0, where
   --  d = Coeffs'Length - 1; the last nonzero coefficient is positive.
   --  The result is a candidate from float precision, not a proof.
   --  Invalid_Input in this order: x (not finite), coeffs (2 to 8 entries),
   --  max_coeff (< 1), x (a power overflows). PSLQ No_Value errors pass.
   procedure Find_Poly
     (X         : Real;
      Max_Coeff : Long_Long_Integer;
      Max_Iter  : Iterations;
      Coeffs    : in out Integer_Array;
      Result    : out Outcome);
   --  Dimensionless integers with c_0 * x + sum (c_i * basis (i)) ~= 0 and
   --  c_0 > 0: a candidate from float precision, not a proof.
   --  Invalid_Input in this order: x (not finite), basis (1 to 7 finite
   --  entries), coeffs (one per term), max_coeff (< 1).
   --  No_Value: PSLQ errors, or a relation that does not involve x.
   procedure Identify_Linear
     (X         : Real;
      Basis     : Real_Array;
      Max_Coeff : Long_Long_Integer;
      Max_Iter  : Iterations;
      Coeffs    : in out Integer_Array;
      Result    : out Outcome);
end Ricemath_Expmath.Identify;
