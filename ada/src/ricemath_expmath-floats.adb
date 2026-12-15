with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Expmath.Floats
  with SPARK_Mode => Off  --  Float arithmetic and IEEE special values.
is
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Big   : constant Real := Real'Last;
   Limit : constant Real := 2.0**62;

   --  A call that is not inlined stops compile-time folding of IEEE results.
   function Opaque (X : Real) return Real;
   pragma No_Inline (Opaque);

   function Opaque (X : Real) return Real is
   begin
      return X;
   end Opaque;

   function Infinity return Real
   is (Opaque (Real'Last) + Opaque (Real'Last));

   function Nan return Real is (Opaque (Infinity) - Opaque (Infinity));

   function Is_Nan (X : Real) return Boolean is (not (X = X));

   function Is_Finite (X : Real) return Boolean
   is (X = X and then X >= -Big and then X <= Big);

   function From_I64 (V : Long_Long_Integer) return Real is (Real (V));

   function Floor (X : Real) return Real
   is (if Is_Finite (X) then Real'Floor (X) else X);

   function Abs_Of (X : Real) return Real is (if X < 0.0 then -X else X);

   function Round (X : Real) return Real
   is (if Is_Finite (X) then Real'Rounding (X) else X);

   procedure Round_To_I64
     (X : Real; Value : out Long_Long_Integer; Ok : out Boolean)
   is
      R : constant Real := Round (X);
   begin
      Value := 0;
      Ok := Is_Finite (R) and then R >= -2.0 * Limit and then R < 2.0 * Limit;
      if Ok then
         Value := Long_Long_Integer (R);
      end if;
   end Round_To_I64;

   function Min (X, Y : Real) return Real is (if X < Y then X else Y);
   function Max (X, Y : Real) return Real is (if X > Y then X else Y);

   function Copy_Sign (X, Sign : Real) return Real
   is (Real'Copy_Sign (X, Sign));

   function Sqrt (X : Real) return Real
   is (if Is_Nan (X) or else X < 0.0
       then Nan
       elsif X > Big
       then X
       else Fn.Sqrt (X));

   function Cbrt (X : Real) return Real is
      A : constant Real := Abs_Of (X);
      R : Real;
   begin
      if not Is_Finite (X) or else X = 0.0 then
         return X;
      end if;
      R := Fn."**" (A, 1.0 / 3.0);
      --  One Newton step removes the error of the power.
      R := R - (R * R * R - A) / (3.0 * R * R);
      return Copy_Sign (R, X);
   end Cbrt;

   function Hypot (X, Y : Real) return Real is
      A  : constant Real := Abs_Of (X);
      B  : constant Real := Abs_Of (Y);
      Hi : constant Real := Max (A, B);
      Lo : constant Real := Min (A, B);
   begin
      if A > Big or else B > Big then
         return Infinity;
      elsif Is_Nan (X) or else Is_Nan (Y) then
         return Nan;
      elsif Hi = 0.0 then
         return 0.0;
      end if;
      return Hi * Fn.Sqrt (1.0 + (Lo / Hi) * (Lo / Hi));
   end Hypot;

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

   function Exp_M1 (X : Real) return Real is
      Term : Real := X;
      Sum  : Real := X;
   begin
      if Is_Nan (X) or else X = 0.0 then
         return X;
      elsif Abs_Of (X) >= 0.5 then
         declare
            U : constant Real := Exp (X);
         begin
            return (if U > Big then U else U - 1.0);
         end;
      end if;
      --  Series for small X avoids the cancellation of Exp (X) - 1.
      for N in 2 .. 40 loop
         Term := Term * X / Real (N);
         Sum := Sum + Term;
      end loop;
      return Sum;
   end Exp_M1;

   function Ln (X : Real) return Real
   is (if Is_Nan (X) or else X < 0.0
       then Nan
       elsif X = 0.0
       then -Infinity
       elsif X > Big
       then X
       else Fn.Log (X));

   function Ln_1P (X : Real) return Real is
      U : constant Real := 1.0 + X;
   begin
      if Is_Nan (X) or else X < -1.0 then
         return Nan;
      elsif U = 1.0 then
         return X;
      elsif U > Big then
         return U;
      end if;
      --  Correct the rounding of 1 + X.
      return Ln (U) * X / (U - 1.0);
   end Ln_1P;

   function Sin (X : Real) return Real
   is (if Is_Finite (X) then Fn.Sin (X) else Nan);
   function Cos (X : Real) return Real
   is (if Is_Finite (X) then Fn.Cos (X) else Nan);
   function Tan (X : Real) return Real
   is (if Is_Finite (X) then Fn.Tan (X) else Nan);

   function Asin (X : Real) return Real
   is (if Is_Nan (X) or else Abs_Of (X) > 1.0 then Nan else Fn.Arcsin (X));
   function Acos (X : Real) return Real
   is (if Is_Nan (X) or else Abs_Of (X) > 1.0 then Nan else Fn.Arccos (X));

   function Atan (X : Real) return Real is
   begin
      if Is_Nan (X) then
         return X;
      elsif X > Big then
         return Fn.Arctan (1.0, 0.0);
      elsif X < -Big then
         return -Fn.Arctan (1.0, 0.0);
      end if;
      return Fn.Arctan (X);
   end Atan;

   function Atan2 (Y, X : Real) return Real is
   begin
      if Is_Nan (X) or else Is_Nan (Y) then
         return Nan;
      elsif X = 0.0 and then Y = 0.0 then
         return
           (if Copy_Sign (1.0, X) < 0.0
            then Copy_Sign (Fn.Arctan (1.0, 0.0) * 2.0, Y)
            else Copy_Sign (0.0, Y));
      end if;
      return Fn.Arctan (Y, X);
   end Atan2;

   function Sinh (X : Real) return Real
   is (if Is_Nan (X) or else X = 0.0
       then X
       elsif Abs_Of (X) > 800.0
       then Copy_Sign (Infinity, X)
       else Fn.Sinh (X));
   function Cosh (X : Real) return Real
   is (if Is_Nan (X)
       then X
       elsif Abs_Of (X) > 800.0
       then Infinity
       else Fn.Cosh (X));
   function Tanh (X : Real) return Real
   is (if Is_Nan (X) or else X = 0.0
       then X
       elsif Abs_Of (X) > 40.0
       then Copy_Sign (1.0, X)
       else Fn.Tanh (X));
   function Asinh (X : Real) return Real
   is (if Is_Nan (X) or else X = 0.0 or else Abs_Of (X) > Big
       then X
       else Fn.Arcsinh (X));
   function Atanh (X : Real) return Real
   is (if Is_Nan (X) or else Abs_Of (X) > 1.0
       then Nan
       elsif X = 0.0
       then X
       elsif Abs_Of (X) = 1.0
       then Copy_Sign (Infinity, X)
       else Fn.Arctanh (X));
end Ricemath_Expmath.Floats;
