--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

--  Float helpers of the Rust Float trait. Math functions come from
--  Ada.Numerics.Generic_Elementary_Functions. A domain error gives NaN or an
--  infinity, as the Rust functions do.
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
   function Cbrt (X : Real) return Real;
   function Hypot (X, Y : Real) return Real;
   function Exp (X : Real) return Real;
   function Exp_M1 (X : Real) return Real;
   function Ln (X : Real) return Real;
   function Ln_1P (X : Real) return Real;
   function Sin (X : Real) return Real;
   function Cos (X : Real) return Real;
   function Tan (X : Real) return Real;
   function Asin (X : Real) return Real;
   function Acos (X : Real) return Real;
   function Atan (X : Real) return Real;
   function Atan2 (Y, X : Real) return Real;
   function Sinh (X : Real) return Real;
   function Cosh (X : Real) return Real;
   function Tanh (X : Real) return Real;
   function Asinh (X : Real) return Real;
   function Atanh (X : Real) return Real;
end Ricemath_Expmath.Floats;
