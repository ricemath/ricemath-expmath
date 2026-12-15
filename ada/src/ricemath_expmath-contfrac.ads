--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--  Simple continued fractions. All inputs and outputs are dimensionless.

generic
   type Real is digits <>;
package Ricemath_Expmath.Contfrac with
    SPARK_Mode => Off  --  Float conversion and exact dyadic reconstruction.
is
   subtype Integer_64 is Long_Long_Integer;
   type Integer_Array is array (Natural range <>) of Integer_64;
   subtype Name_Size is Natural range 0 .. 32;
   subtype Reason_Size is Natural range 0 .. 128;
   type Outcome
     (Status        : Status_Kind := Success;
      Kind          : Error_Kind := No_Value;
      Name_Length   : Name_Size := 0;
      Reason_Length : Reason_Size := 0)
   is record
      case Status is
         when Success =>
            null;

         when Failure =>
            Fault : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
   package Scalar_Results is new Results (Real);
   subtype Scalar_Result is Scalar_Results.Result;
   --  x = [a0; a1, ...] by exact binary Euclid; writes Count entries.
   --  Complete means the exact end. Checks: finite x, nonempty terms, range.
   --  Invalid_Input: x or terms. No_Value: nonzero |x| outside [2^-62,2^62)
   --  or i64 overflow; earlier entries remain written.
   procedure Cf_Terms
     (X        : Real;
      Terms    : in out Integer_Array;
      Count    : out Natural;
      Complete : out Boolean;
      Result   : out Outcome);
   --  p_k = a_k*p_(k-1)+p_(k-2), likewise q; seeds (0,1),(1,0).
   --  Invalid_Input: empty/bad terms, then p length, then q length.
   --  No_Value: i64 multiply/add overflow; earlier entries remain written.
   procedure Convergents
     (Terms  : Integer_Array;
      P, Q   : in out Integer_Array;
      Result : out Outcome);
   --  Exact dyadics first; else backward v = a_k + 1/v. Invalid_Input:
   --  empty terms or a later term below 1. No_Value: nonfinite value.
   function Cf_Value (Terms : Integer_Array) return Scalar_Result;
end Ricemath_Expmath.Contfrac;
