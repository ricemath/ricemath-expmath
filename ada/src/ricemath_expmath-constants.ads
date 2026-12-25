--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

package Ricemath_Expmath.Constants
  with SPARK_Mode => Off  --  Table of float values.
is
   type Pair is record
      Hi, Lo : Long_Float;
   end record;
   --  Double-double pair of a constant, dimensionless, about 106 bits:
   --  Hi is the nearest Long_Float and Lo the nearest to C - Hi. The values
   --  are the table of the Rust crate. No input can fail; there is no
   --  single-precision pair.
   function Constant_DD (C : Constant_Kind) return Pair;
end Ricemath_Expmath.Constants;
