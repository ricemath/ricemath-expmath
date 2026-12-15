--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

generic
   type Real is digits <>;
package Ricemath_Expmath.Pade_Approximants with
    SPARK_Mode => Off  --  Floating-point elimination and series arithmetic.
is
   type Real_Array is array (Natural range <>) of Real;
   package Scalar_Results is new Results (Real);
   subtype Scalar_Result is Scalar_Results.Result;
   subtype Name_Size is Natural range 0 .. 32;
   subtype Reason_Size is Natural range 0 .. 128;
   type Outcome
     (Status        : Status_Kind := Success;
      Kind          : Error_Kind := No_Value;
      Name_Length   : Name_Size := 0;
      Reason_Length : Reason_Size := 0)
   is new Scalar_Result (Status, Kind, Name_Length, Reason_Length);
   --  All values are dimensionless, coefficients use increasing powers.
   --  P_L/Q_M: Q(0)=1, Q*c-P=O(x^(L+M+1)); L=Num'Length-1, M=Den'Length-1.
   --  Invalid_Input: empty num/den, short/nonfinite used c, short work.
   --  No_Value: singular/nonfinite output. Extra c/work are ignored.
   procedure Pade
     (C              : Real_Array;
      Num, Den, Work : in out Real_Array;
      Result         : out Outcome);
   --  P(x)/Q(x) by Horner. Invalid_Input: empty/nonfinite num/den, nonfinite x.
   --  No_Value: zero/undefined denominator or nonfinite quotient.
   function Pade_Eval (Num, Den : Real_Array; X : Real) return Scalar_Result;
   --  Series checks: out length 1..32, enough finite used f, then domain.
   --  No_Value: nonfinite output (may be partial). Extra f is ignored.
   --  g=1/f: g_0=1/f_0; g_i=-sum(f_k*g_(i-k))/f_0; domain f_0/=0.
   procedure Series_Reciprocal
     (F : Real_Array; Output : in out Real_Array; Result : out Outcome);
   --  g=exp(f): g_0=exp(f_0); g_i=sum((k*f_k)*g_(i-k))/i; any finite f_0.
   procedure Series_Exp
     (F : Real_Array; Output : in out Real_Array; Result : out Outcome);
   --  g=log(f): g_0=log(f_0); g_i=(f_i-sum((k*g_k)*f_(i-k))/i)/f_0.
   --  Domain f_0>0; the sum uses k=1..i-1 (other series use k=1..i).
   procedure Series_Log
     (F : Real_Array; Output : in out Real_Array; Result : out Outcome);
end Ricemath_Expmath.Pade_Approximants;
