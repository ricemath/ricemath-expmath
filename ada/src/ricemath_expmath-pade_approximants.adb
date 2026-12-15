with Ricemath_Expmath.Floats;

package body Ricemath_Expmath.Pade_Approximants
  with SPARK_Mode => Off  --  Floating-point elimination and series arithmetic.
is
   package Math is new Ricemath_Expmath.Floats (Real);
   type Method is (Reciprocal, Exponential, Logarithm);
   function Bad (Name, Reason : String) return Outcome;
   function Missing (Reason : String) return Outcome;
   function Finite (A : Real_Array) return Boolean;
   function Inputs (C, Num, Den, Work : Real_Array) return Outcome;
   procedure Eliminate
     (A : in out Real_Array; M : Natural; Result : out Outcome);
   procedure Coefficients (C, A : Real_Array; Num, Den : in out Real_Array);
   function Horner (A : Real_Array; X : Real) return Real;
   function Term (F, G : Real_Array; I : Natural; How : Method) return Real;
   procedure Series
     (F      : Real_Array;
      Output : in out Real_Array;
      How    : Method;
      Result : out Outcome);

   function Bad (Name, Reason : String) return Outcome
   is ((Failure,
        Invalid_Input,
        Name'Length,
        Reason'Length,
        Invalid (Name, Reason)));
   function Missing (Reason : String) return Outcome
   is ((Failure, No_Value, 0, Reason'Length, Unavailable (Reason)));
   function Finite (A : Real_Array) return Boolean
   is (for all V of A => Math.Is_Finite (V));

   function Inputs (C, Num, Den, Work : Real_Array) return Outcome is
      M, Count : Natural;
   begin
      if Num'Length = 0 then
         return Bad ("num", "must not be empty");
      elsif Den'Length = 0 then
         return Bad ("den", "must not be empty");
      end if;
      M := Den'Length - 1;
      if Num'Length > Natural'Last - M then
         return Bad ("c", "required length overflows");
      end if;
      Count := Num'Length + M;
      if C'Length < Count then
         return Bad ("c", "too few coefficients");
      elsif not Finite (C (C'First .. C'First + Count - 1)) then
         return Bad ("c", "must be finite");
      elsif M > Natural'Last / Den'Length then
         return Bad ("work", "required length overflows");
      elsif Work'Length < M * Den'Length then
         return Bad ("work", "too short");
      end if;
      return (Success, No_Value, 0, 0, 0.0);
   end Inputs;

   procedure Eliminate
     (A : in out Real_Array; M : Natural; Result : out Outcome)
   is
      W                        : constant Positive := M + 1;
      Pivot                    : Natural;
      Largest, V, Factor, Swap : Real;
   begin
      for Col in 0 .. Integer (M) - 1 loop
         Pivot := Col;
         Largest := 0.0;
         for R in Col .. M - 1 loop
            V := abs A (A'First + R * W + Col);
            if V > Largest then
               Largest := V;
               Pivot := R;
            end if;
         end loop;
         if not (Largest > 0.0) then
            Result := Missing ("singular system");
            return;
         end if;
         if Pivot /= Col then
            for J in 0 .. M loop
               Swap := A (A'First + Col * W + J);
               A (A'First + Col * W + J) := A (A'First + Pivot * W + J);
               A (A'First + Pivot * W + J) := Swap;
            end loop;
         end if;
         for R in Col + 1 .. M - 1 loop
            Factor := A (A'First + R * W + Col) / A (A'First + Col * W + Col);
            for J in Col .. M loop
               A (A'First + R * W + J) :=
                 A (A'First + R * W + J) - Factor * A (A'First + Col * W + J);
            end loop;
         end loop;
      end loop;
      Result := (Success, No_Value, 0, 0, 0.0);
   end Eliminate;

   procedure Coefficients (C, A : Real_Array; Num, Den : in out Real_Array) is
      M : constant Natural := Den'Length - 1;
      W : constant Positive := Den'Length;
      S : Real;
   begin
      for I in reverse 0 .. Integer (M) - 1 loop
         S := A (A'First + I * W + M);
         for J in I + 2 .. M loop
            S := S - A (A'First + I * W + J - 1) * Den (Den'First + J);
         end loop;
         Den (Den'First + I + 1) := S / A (A'First + I * W + I);
      end loop;
      Den (Den'First) := 1.0;
      for I in 0 .. Num'Length - 1 loop
         S := C (C'First + I);
         for J in 1 .. Natural'Min (I, M) loop
            S := S + C (C'First + I - J) * Den (Den'First + J);
         end loop;
         Num (Num'First + I) := S;
      end loop;
   end Coefficients;

   procedure Pade
     (C : Real_Array; Num, Den, Work : in out Real_Array; Result : out Outcome)
   is
   begin
      Result := Inputs (C, Num, Den, Work);
      if Result.Status = Failure then
         return;
      end if;
      declare
         L : constant Natural := Num'Length - 1;
         M : constant Natural := Den'Length - 1;
         W : constant Positive := Den'Length;
         A : Real_Array renames Work (Work'First .. Work'First + M * W - 1);
      begin
         for I in 0 .. Integer (M) - 1 loop
            for J in 0 .. M - 1 loop
               A (A'First + I * W + J) :=
                 (if J <= L + I then C (C'First + L + I - J) else 0.0);
            end loop;
            A (A'First + I * W + M) := -C (C'First + L + I + 1);
         end loop;
         Eliminate (A, M, Result);
         if Result.Status = Failure then
            return;
         end if;
         Coefficients (C, A, Num, Den);
      end;
      if not Finite (Num) or else not Finite (Den) then
         Result := Missing ("nonfinite output coefficient");
      end if;
   end Pade;

   function Horner (A : Real_Array; X : Real) return Real is
      S : Real := A (A'Last);
   begin
      for I in reverse A'First .. Integer (A'Last) - 1 loop
         S := S * X + A (I);
      end loop;
      return S;
   end Horner;

   function Pade_Eval (Num, Den : Real_Array; X : Real) return Scalar_Result is
      R       : Outcome;
      P, Q, V : Real;
   begin
      if Num'Length = 0 then
         R := Bad ("num", "must not be empty");
      elsif not Finite (Num) then
         R := Bad ("num", "must be finite");
      elsif Den'Length = 0 then
         R := Bad ("den", "must not be empty");
      elsif not Finite (Den) then
         R := Bad ("den", "must be finite");
      elsif not Math.Is_Finite (X) then
         R := Bad ("x", "must be finite");
      else
         P := Horner (Num, X);
         Q := Horner (Den, X);
         if not (abs Q > 0.0) then
            R := Missing ("zero or undefined denominator");
         else
            V := P / Q;
            R :=
              (if Math.Is_Finite (V)
               then (Success, No_Value, 0, 0, V)
               else Missing ("nonfinite quotient"));
         end if;
      end if;
      return Scalar_Result (R);
   end Pade_Eval;

   function Term (F, G : Real_Array; I : Natural; How : Method) return Real is
      S  : Real := 0.0;
      F0 : constant Real := F (F'First);
   begin
      if I = 0 then
         return
           (case How is
              when Reciprocal  => 1.0 / F0,
              when Exponential => Math.Exp (F0),
              when Logarithm   => Math.Ln (F0));
      end if;
      for K in 1 .. I - Boolean'Pos (How = Logarithm) loop
         case How is
            when Reciprocal  =>
               S := S + F (F'First + K) * G (G'First + I - K);

            when Exponential =>
               S := S + (Real (K) * F (F'First + K)) * G (G'First + I - K);

            when Logarithm   =>
               S := S + (Real (K) * G (G'First + K)) * F (F'First + I - K);
         end case;
      end loop;
      return
        (case How is
           when Reciprocal  => -S / F0,
           when Exponential => S / Real (I),
           when Logarithm   => (F (F'First + I) - S / Real (I)) / F0);
   end Term;

   procedure Series
     (F      : Real_Array;
      Output : in out Real_Array;
      How    : Method;
      Result : out Outcome)
   is
      V : Real;
   begin
      if Output'Length not in 1 .. 32 then
         Result := Bad ("out", "length must be in 1..=32");
      elsif F'Length < Output'Length then
         Result := Bad ("f", "too few coefficients");
      elsif not Finite (F (F'First .. F'First + Output'Length - 1)) then
         Result := Bad ("f", "must be finite");
      elsif (How = Reciprocal and then abs F (F'First) <= 0.0)
        or else (How = Logarithm and then F (F'First) <= 0.0)
      then
         Result := Bad ("f", "constant outside the series domain");
      else
         for I in 0 .. Output'Length - 1 loop
            V := Term (F, Output, I, How);
            if not Math.Is_Finite (V) then
               Result := Missing ("nonfinite series coefficient");
               return;
            end if;
            Output (Output'First + I) := V;
         end loop;
         Result := (Success, No_Value, 0, 0, 0.0);
      end if;
   end Series;

   procedure Series_Reciprocal
     (F : Real_Array; Output : in out Real_Array; Result : out Outcome) is
   begin
      Series (F, Output, Reciprocal, Result);
   end Series_Reciprocal;
   procedure Series_Exp
     (F : Real_Array; Output : in out Real_Array; Result : out Outcome) is
   begin
      Series (F, Output, Exponential, Result);
   end Series_Exp;
   procedure Series_Log
     (F : Real_Array; Output : in out Real_Array; Result : out Outcome) is
   begin
      Series (F, Output, Logarithm, Result);
   end Series_Log;
end Ricemath_Expmath.Pade_Approximants;
