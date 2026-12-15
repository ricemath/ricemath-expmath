--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
with Ricemath_Expmath.Floats;

package body Ricemath_Expmath.Contfrac
  with SPARK_Mode => Off  --  Float conversion and exact dyadic reconstruction.
is
   pragma Unsuppress (Overflow_Check);
   type Wide is range -(2**127) .. 2**127 - 1;
   package F is new Ricemath_Expmath.Floats (Real);
   Two_62 : constant Long_Float := 2.0**62;
   Good   : constant Outcome := (Success, No_Value, 0, 0);

   function Failed (Fault : Error) return Outcome;

   function Failed (Fault : Error) return Outcome
   is (Failure, Fault.Kind, Fault.Name_Length, Fault.Reason_Length, Fault);

   function Check_Terms (Terms : Integer_Array) return Outcome;
   procedure Exact_Value
     (Terms : Integer_Array; Value : out Real; Found : out Boolean);
   procedure Binary_Fraction (X : Real; P, Q : out Wide);
   function Multiply_Add (A, B, C : Integer_64) return Integer_64;

   function Check_Terms (Terms : Integer_Array) return Outcome is
   begin
      if Terms'Length = 0 then
         return Failed (Invalid ("terms", "must hold at least one term"));
      end if;
      for I in Terms'First + 1 .. Terms'Last loop
         if Terms (I) < 1 then
            return
              Failed
                (Invalid
                   ("terms", "each term after the first must be at least 1"));
         end if;
      end loop;
      return Good;
   end Check_Terms;

   --  The caller has checked the range. Decode x = m*2^e without rounding.
   procedure Binary_Fraction (X : Real; P, Q : out Wide) is
      V : constant Long_Float := Long_Float (X);
      E : Integer := Long_Float'Exponent (V) - Long_Float'Machine_Mantissa;
   begin
      P :=
        Wide
          (Long_Float'Scaling
             (Long_Float'Fraction (V), Long_Float'Machine_Mantissa));
      Q := 1;
      if P = 0 then
         return;
      end if;
      while P rem 2 = 0 loop
         P := P / 2;
         E := E + 1;
      end loop;
      if E >= 0 then
         P := P * 2**E;
      else
         Q := 2**(-E);
      end if;
   end Binary_Fraction;

   procedure Cf_Terms
     (X        : Real;
      Terms    : in out Integer_Array;
      Count    : out Natural;
      Complete : out Boolean;
      Result   : out Outcome)
   is
      P, Q, A, R : Wide;
      V          : constant Long_Float := abs Long_Float (X);
   begin
      Count := 0;
      Complete := False;
      Result := Good;
      if not F.Is_Finite (X) then
         Result := Failed (Invalid ("x", "must be finite"));
         return;
      elsif Terms'Length = 0 then
         Result := Failed (Invalid ("terms", "must hold at least one term"));
         return;
      elsif V > 0.0 and then (V < 1.0 / Two_62 or else V >= Two_62) then
         Result :=
           Failed (Unavailable ("x is outside the range 2^-62 <= |x| < 2^62"));
         return;
      end if;
      Binary_Fraction (X, P, Q);
      for Slot of Terms loop
         A := P / Q;
         if P rem Q < 0 then
            A := A - 1;
         end if;
         if A < Wide (Integer_64'First) or else A > Wide (Integer_64'Last) then
            Result := Failed (Unavailable ("a term is outside i64"));
            return;
         end if;
         Slot := Integer_64 (A);
         Count := Count + 1;
         R := P - A * Q;
         P := Q;
         Q := R;
         if Q = 0 then
            Complete := True;
            return;
         end if;
      end loop;
   end Cf_Terms;

   --  Check the product before the sum, as in Rust.
   function Multiply_Add (A, B, C : Integer_64) return Integer_64 is
      Product : constant Integer_64 := A * B;
   begin
      return Product + C;
   end Multiply_Add;

   procedure Convergents
     (Terms : Integer_Array; P, Q : in out Integer_Array; Result : out Outcome)
   is
      P2     : Integer_64 := 0;
      Q2     : Integer_64 := 1;
      P1     : Integer_64 := 1;
      Q1     : Integer_64 := 0;
      PN, QN : Integer_64;
   begin
      Result := Check_Terms (Terms);
      if Result.Status = Failure then
         return;
      elsif P'Length /= Terms'Length then
         Result := Failed (Invalid ("p", "must have one entry for each term"));
         return;
      elsif Q'Length /= Terms'Length then
         Result := Failed (Invalid ("q", "must have one entry for each term"));
         return;
      end if;
      for I in Terms'Range loop
         PN := Multiply_Add (Terms (I), P1, P2);
         QN := Multiply_Add (Terms (I), Q1, Q2);
         P (P'First + I - Terms'First) := PN;
         Q (Q'First + I - Terms'First) := QN;
         P2 := P1;
         Q2 := Q1;
         P1 := PN;
         Q1 := QN;
      end loop;
   exception
      when Constraint_Error =>
         Result := Failed (Unavailable ("an integer result is outside i64"));
   end Convergents;

   --  Checked backward integers; only exactly representable dyadics succeed.
   procedure Exact_Value
     (Terms : Integer_Array; Value : out Real; Found : out Boolean)
   is
      P     : Wide := 1;
      Q     : Wide := 0;
      Next  : Wide;
      Shift : Integer := 0;
   begin
      Found := False;
      Value := 0.0;
      for A of reverse Terms loop
         Next := Wide (A) * P;
         Next := Next + Q;
         Q := P;
         P := Next;
      end loop;
      while Q > 1 and then Q rem 2 = 0 loop
         Q := Q / 2;
         Shift := Shift - 1;
      end loop;
      if Q /= 1 then
         return;
      end if;
      while P /= 0 and then P rem 2 = 0 loop
         P := P / 2;
         Shift := Shift + 1;
      end loop;
      if P <= -(2**Real'Machine_Mantissa) or else P >= 2**Real'Machine_Mantissa
      then
         return;
      end if;
      Value := Real'Scaling (Real (Integer_64 (P)), Shift);
      Found := True;
   exception
      when Constraint_Error =>
         null;  --  Defer integer overflow to the floating recurrence.
   end Exact_Value;

   function Cf_Value (Terms : Integer_Array) return Scalar_Result is
      Checked : constant Outcome := Check_Terms (Terms);
      V       : Real;
      Found   : Boolean;
   begin
      if Checked.Status = Failure then
         return
           (Failure,
            Checked.Kind,
            Checked.Name_Length,
            Checked.Reason_Length,
            Checked.Fault);
      end if;
      Exact_Value (Terms, V, Found);
      if not Found then
         V := Real (Terms (Terms'Last));
         for I in reverse Terms'First .. Terms'Last - 1 loop
            V := Real (Terms (I)) + 1.0 / V;
         end loop;
      end if;
      if not F.Is_Finite (V) then
         declare
            Fault : constant Error := Unavailable ("the value is not finite");
         begin
            return (Failure, Fault.Kind, 0, Fault.Reason_Length, Fault);
         end;
      end if;
      return (Success, No_Value, 0, 0, V);
   end Cf_Value;
end Ricemath_Expmath.Contfrac;
