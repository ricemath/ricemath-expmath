with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Expmath.Floats
  with SPARK_Mode => Off  --  Float arithmetic and IEEE special values.
is
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Big : constant Real := Real'Last;

   --  A call that is not inlined stops compile-time folding of IEEE results.
   function Opaque (X : Real) return Real;
   pragma No_Inline (Opaque);

   function Opaque (X : Real) return Real is
   begin
      return X;
   end Opaque;

   function Infinity return Real
   is (Opaque (Real'Last) + Opaque (Real'Last));

   function Nan return Real
   is (Opaque (Infinity) - Opaque (Infinity));

   function Is_Nan (X : Real) return Boolean
   is (not (X = X));

   function Is_Finite (X : Real) return Boolean
   is (X = X and then X >= -Big and then X <= Big);

   function Floor (X : Real) return Real
   is (if Is_Finite (X) then Real'Floor (X) else X);

   function Round (X : Real) return Real
   is (if Is_Finite (X) then Real'Rounding (X) else X);

   function Sqrt (X : Real) return Real
   is (if Is_Nan (X) or else X < 0.0
       then Nan
       elsif X > Big
       then X
       else Fn.Sqrt (X));

   function Exp (X : Real) return Real is
   begin
      if Is_Nan (X) then
         return X;
      elsif X > 800.0 then
         return Infinity;
      elsif X < -800.0 then
         return 0.0;
      end if;
      return Fn.Exp (X);
   exception
      when Constraint_Error =>
         return (if X > 0.0 then Infinity else 0.0);
   end Exp;

   function Ln (X : Real) return Real
   is (if Is_Nan (X) or else X < 0.0
       then Nan
       elsif X = 0.0
       then -Infinity
       elsif X > Big
       then X
       else Fn.Log (X));

end Ricemath_Expmath.Floats;
