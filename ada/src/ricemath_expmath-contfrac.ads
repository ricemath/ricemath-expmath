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
     (Status                     : Status_Kind := Success;
      Kind                       : Error_Kind := No_Value;
      Name_Length : Name_Size := 0;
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

   --  Convert an error value to a buffer-operation outcome. No errors.
   function Failed (Fault : Error) return Outcome;

   --  x = [a0; a1, ...], a0 = floor(x), by exact binary Euclid arithmetic.
   --  Writes Count entries, Complete is true at the exact expansion end.
   --  Checks: finite x, nonempty terms, then 0 or 2^-62 <= |x| < 2^62.
   --  Errors: Invalid_Input x or terms; No_Value for range or i64 overflow.
   --  Only entries before an overflowing term are written.
   procedure Cf_Terms
     (X        : Real;
      Terms    : in out Integer_Array;
      Count    : out Natural;
      Complete : out Boolean;
      Result   : out Outcome);

   --  p_k = a_k*p_(k-1)+p_(k-2), and likewise q; seeds (0,1),(1,0).
   --  Checks: nonempty terms, positive terms after a0, p length, q length.
   --  Errors: Invalid_Input terms, p or q; No_Value on i64 multiply or add
   --  overflow. Earlier convergents are preserved on failure.
   procedure Convergents
     (Terms  : Integer_Array;
      P, Q   : in out Integer_Array;
      Result : out Outcome);

   --  Exact representable dyadics first; otherwise backward v = a_k + 1/v.
   --  Errors: Invalid_Input terms if empty or a later term is below one;
   --  No_Value if the computed value is not finite.
   function Cf_Value (Terms : Integer_Array) return Scalar_Result;
end Ricemath_Expmath.Contfrac;
