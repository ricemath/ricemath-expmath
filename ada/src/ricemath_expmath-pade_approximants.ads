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
   --  Dimensionless P_L/Q_M: Q(0)=1, Q*c-P=O(x^(L+M+1)).
   --  Increasing powers; L=Num'Length-1, M=Den'Length-1.
   --  Invalid_Input: empty num, empty den, short/nonfinite used c, short work.
   --  Extra c/work are ignored. No_Value: singular or nonfinite output.
   procedure Pade
     (C              : Real_Array;
      Num, Den, Work : in out Real_Array;
      Result         : out Outcome);
   --  Dimensionless P(x)/Q(x), by Horner in decreasing index order.
   --  Invalid_Input: empty/nonfinite num, empty/nonfinite den, nonfinite x.
   --  No_Value: zero/undefined denominator or nonfinite quotient.
   function Pade_Eval (Num, Den : Real_Array; X : Real) return Scalar_Result;
   --  Dimensionless g=1/f: g_0=1/f_0; g_i=-sum(f_k*g_(i-k))/f_0.
   --  Invalid_Input: out length outside 1..32, short/nonfinite used f,
   --  then zero f_0.
   --  No_Value: nonfinite output; output may be partial. Extra f is ignored.
   procedure Series_Reciprocal
     (F : Real_Array; Output : in out Real_Array; Result : out Outcome);
   --  Dimensionless g=exp(f): g_0=exp(f_0); g_i=sum((k*f_k)*g_(i-k))/i.
   --  Invalid_Input: out length outside 1..32, short/nonfinite used f.
   --  No_Value: nonfinite output; output may be partial. Extra f is ignored.
   procedure Series_Exp
     (F : Real_Array; Output : in out Real_Array; Result : out Outcome);
   --  Dimensionless g=log(f): g_0=log(f_0);
   --  g_i=(f_i-sum((k*g_k)*f_(i-k))/i)/f_0, k=1..i-1.
   --  Invalid_Input: out length outside 1..32, short/nonfinite used f, f_0<=0.
   --  No_Value: nonfinite output; output may be partial. Extra f is ignored.
   procedure Series_Log
     (F : Real_Array; Output : in out Real_Array; Result : out Outcome);
end Ricemath_Expmath.Pade_Approximants;
