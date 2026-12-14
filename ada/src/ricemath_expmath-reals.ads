--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

generic
   type Real is digits <>;
package Ricemath_Expmath.Reals with SPARK_Mode => Off is
   --  Floating-point rounding follows the Rust operation order.
   Zero            : constant Real := 0.0;
   One             : constant Real := 1.0;
   Two             : constant Real := 2.0;
   Half            : constant Real := 0.5;
   Epsilon         : constant Real := Real'Model_Epsilon;
   Max_Value       : constant Real := Real'Last;
   Min_Positive    : constant Real := Real (2.0**(Real'Machine_Emin - 1));
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;

   package Scalar_Results is new Results (Real);
   subtype Scalar_Result is Scalar_Results.Result;
   type Double_Double is record
      Hi, Lo : Real;
   end record;
end Ricemath_Expmath.Reals;
