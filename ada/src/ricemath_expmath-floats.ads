--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

--  Float helpers of the Rust Float trait (core set). Math functions come from
--  Ada.Numerics.Generic_Elementary_Functions. The rest follows in a later row.
generic
   type Real is digits <>;
package Ricemath_Expmath.Floats
  with SPARK_Mode => Off  --  Float arithmetic and IEEE special values.
is
   function Nan return Real;
   function Infinity return Real;
   function Is_Nan (X : Real) return Boolean;
   function Is_Finite (X : Real) return Boolean;
   function From_I64 (V : Long_Long_Integer) return Real;
   --  Round half away from zero, then convert; Ok is False when out of range.
   procedure Round_To_I64
     (X : Real; Value : out Long_Long_Integer; Ok : out Boolean);
   function Floor (X : Real) return Real;
   function Abs_Of (X : Real) return Real;
   function Min (X, Y : Real) return Real;
   function Max (X, Y : Real) return Real;
   function Copy_Sign (X, Sign : Real) return Real;
   function Round (X : Real) return Real;
   function Sqrt (X : Real) return Real;
   function Exp (X : Real) return Real;
   function Ln (X : Real) return Real;
end Ricemath_Expmath.Floats;
