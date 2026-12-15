--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

generic
   type Real is digits <>;
package Ricemath_Expmath.Pslq with
    SPARK_Mode => Off  --  Float normalization, reduction and rotation.
is
   type Real_Array is array (Natural range <>) of Real;
   type Integer_Array is array (Natural range <>) of Long_Long_Integer;
   type Iterations is range 0 .. 2**32 - 1;
   package Count_Results is new Results (Iterations);
   subtype Name_Size is Natural range 0 .. 32;
   subtype Reason_Size is Natural range 0 .. 128;
   type Outcome
     (Status        : Status_Kind := Success;
      Kind          : Error_Kind := No_Value;
      Name_Length   : Name_Size := 0;
      Reason_Length : Reason_Size := 0)
   is new Count_Results.Result (Status, Kind, Name_Length, Reason_Length);
   --  Dimensionless relation sum (Rel(i)*X(i)) ~= 0, first nonzero positive.
   --  PSLQ with gamma = sqrt(4/3); tolerance 2^-39 or 2^-17 (f32).
   --  Invalid_Input: x (2..8 finite), rel (same size), max_coeff (>=1).
   --  No_Value: norm, reduction or integer overflow, bounds, iteration limit.
   --  Value counts iterations. A zero input gives its unit vector at once.
   procedure Pslq
     (X         : Real_Array;
      Max_Coeff : Long_Long_Integer;
      Max_Iter  : Iterations;
      Rel       : in out Integer_Array;
      Result    : out Outcome);
end Ricemath_Expmath.Pslq;
