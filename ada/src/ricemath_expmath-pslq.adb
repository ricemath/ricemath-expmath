with Ricemath_Expmath.Floats;

package body Ricemath_Expmath.Pslq
  with SPARK_Mode => Off  --  Float normalization, reduction and rotation.
is
   package F is new Ricemath_Expmath.Floats (Real);
   subtype I64 is Long_Long_Integer;
   type Wide is range -(2**127) .. 2**127 - 1;
   type Matrix is array (0 .. 7, 0 .. 6) of Real;
   type Integers is array (0 .. 7, 0 .. 7) of I64;
   type State is record
      N     : Natural;
      Y     : Real_Array (0 .. 7) := [others => 0.0];
      H     : Matrix := [others => [others => 0.0]];
      B     : Integers := [others => [others => 0]];
      Fault : Outcome := (Success, No_Value, 0, 0, 0);
   end record;
   Tol : constant Real :=
     (if Real'Machine_Mantissa > 24 then 2.0**(-39) else 2.0**(-17));
   function Bad (E : Error) return Outcome
   is (Failure, E.Kind, E.Name_Length, E.Reason_Length, E);
   function Missing (Reason : String) return Outcome
   is (Bad (Unavailable (Reason)));
   function Column (S : State) return Natural;
   procedure Reduce (S : in out State; I, J : Natural);
   procedure Initialize (S : in out State; X : Real_Array);
   procedure Diagonal
     (S : State; Weighted : Boolean; R : out Natural; Largest : out Real);
   procedure Step (S : in out State);
   function Relation
     (S         : State;
      Max_Coeff : I64;
      Rel       : in out Integer_Array;
      Result    : out Outcome) return Boolean;
   function Column (S : State) return Natural is
      M        : Natural := 8;
      Smallest : Real := Real'Last;
   begin
      for J in 0 .. S.N - 1 loop
         if abs S.Y (J) < Smallest then
            M := J;
            Smallest := abs S.Y (J);
         end if;
      end loop;
      return (if Smallest <= Tol then M else 8);
   end Column;
   procedure Reduce (S : in out State; I, J : Natural) is
      Q  : I64;
      Qf : Real;
      V  : Wide;
   begin
      if S.Fault.Status = Failure or else Column (S) /= 8 then
         return;
      end if;
      if abs S.H (J, J) <= Tol then
         S.Fault :=
           Missing ("reduction diagonal is below precision tolerance");
         return;
      end if;
      Qf := F.Round (S.H (I, J) / S.H (J, J));
      if not F.Is_Finite (Qf) or else Qf < -2.0**63 or else Qf >= 2.0**63 then
         S.Fault := Missing ("reduction quotient is outside i64");
         return;
      end if;
      Q := I64 (Qf);
      if Q = 0 then
         return;
      end if;
      Qf := Real (Q);
      S.Y (J) := S.Y (J) + Qf * S.Y (I);
      for K in 0 .. J loop
         S.H (I, K) := S.H (I, K) - Qf * S.H (J, K);
      end loop;
      for R in 0 .. S.N - 1 loop
         V := Wide (Q) * Wide (S.B (R, I));
         if V in Wide (I64'First) .. Wide (I64'Last) then
            V := V + Wide (S.B (R, J));
         end if;
         if V not in Wide (I64'First) .. Wide (I64'Last) then
            S.Fault := Missing ("an integer result is outside i64");
            return;
         end if;
         S.B (R, J) := I64 (V);
      end loop;
   end Reduce;
   procedure Initialize (S : in out State; X : Real_Array) is
      T        : Real_Array (0 .. S.N - 1);
      Acc, Top : Real := 0.0;
   begin
      for K in reverse T'Range loop
         Acc := Acc + X (X'First + K) * X (X'First + K);
         T (K) := F.Sqrt (Acc);
      end loop;
      Top := T (0);
      if not F.Is_Finite (Top) or else Top <= 0.0 then
         S.Fault := Missing ("input norm is not finite and positive");
         return;
      end if;
      for K in T'Range loop
         S.Y (K) := X (X'First + K) / Top;
         T (K) := T (K) / Top;
      end loop;
      for I in T'Range loop
         for J in 0 .. S.N - 2 loop
            if I = J then
               S.H (I, J) := T (J + 1) / T (J);
            elsif I > J then
               S.H (I, J) := -((S.Y (I) * S.Y (J)) / (T (J) * T (J + 1)));
            end if;
         end loop;
         S.B (I, I) := 1;
      end loop;
      for I in 1 .. S.N - 1 loop
         for J in reverse 0 .. I - 1 loop
            Reduce (S, I, J);
         end loop;
      end loop;
   end Initialize;
   procedure Diagonal
     (S : State; Weighted : Boolean; R : out Natural; Largest : out Real)
   is
      C64   : constant Long_Float := 1.154_700_538_379_251_5;
      Gamma : constant Real := Real (C64);
      G     : Real := (if Weighted then Gamma else 1.0);
      V     : Real;
   begin
      R := 0;
      Largest := -1.0;
      for J in 0 .. S.N - 2 loop
         V := G * abs S.H (J, J);
         if V > Largest then
            R := J;
            Largest := V;
         end if;
         if Weighted then
            G := G * Gamma;
         end if;
      end loop;
   end Diagonal;
   procedure Step (S : in out State) is
      R                           : Natural;
      V, A, B, T0, T1, T2, T3, T4 : Real;
      IV                          : I64;
   begin
      Diagonal (S, True, R, V);
      V := S.Y (R);
      S.Y (R) := S.Y (R + 1);
      S.Y (R + 1) := V;
      for J in 0 .. 6 loop
         V := S.H (R, J);
         S.H (R, J) := S.H (R + 1, J);
         S.H (R + 1, J) := V;
      end loop;
      for I in 0 .. S.N - 1 loop
         IV := S.B (I, R);
         S.B (I, R) := S.B (I, R + 1);
         S.B (I, R + 1) := IV;
      end loop;
      if R < S.N - 2 then
         A := S.H (R, R);
         B := S.H (R, R + 1);
         T0 := F.Sqrt (A * A + B * B);
         T1 := A / T0;
         T2 := B / T0;
         for I in R .. S.N - 1 loop
            T3 := S.H (I, R);
            T4 := S.H (I, R + 1);
            S.H (I, R) := T1 * T3 + T2 * T4;
            S.H (I, R + 1) := T1 * T4 - T2 * T3;
         end loop;
      end if;
      for I in R + 1 .. S.N - 1 loop
         for J in reverse 0 .. Natural'Min (I, R + 2) - 1 loop
            Reduce (S, I, J);
         end loop;
      end loop;
   end Step;
   function Relation
     (S         : State;
      Max_Coeff : I64;
      Rel       : in out Integer_Array;
      Result    : out Outcome) return Boolean
   is
      M    : constant Natural := Column (S);
      Sign : I64 := 0;
      V    : I64;
   begin
      Result := (Success, No_Value, 0, 0, 0);
      if M = 8 then
         return False;
      end if;
      for I in 0 .. S.N - 1 loop
         V := S.B (I, M);
         if V < -Max_Coeff or else V > Max_Coeff then
            Result := Missing ("relation exceeds max_coeff");
            return True;
         end if;
         if Sign = 0 and then V /= 0 then
            Sign := (if V < 0 then -1 else 1);
         end if;
      end loop;
      for I in 0 .. S.N - 1 loop
         Rel (Rel'First + I) := S.B (I, M) * Sign;
      end loop;
      return True;
   end Relation;
   procedure Pslq
     (X         : Real_Array;
      Max_Coeff : I64;
      Max_Iter  : Iterations;
      Rel       : in out Integer_Array;
      Result    : out Outcome)
   is
      S           : State := (N => X'Length, others => <>);
      R           : Natural;
      Hmax, Bound : Real;
   begin
      if X'Length not in 2 .. 8 then
         Result := Bad (Invalid ("x", "must have 2 to 8 entries"));
         return;
      end if;
      for V of X loop
         if not F.Is_Finite (V) then
            Result := Bad (Invalid ("x", "must be finite"));
            return;
         end if;
      end loop;
      if Rel'Length /= X'Length then
         Result := Bad (Invalid ("rel", "must have one entry per input"));
      elsif Max_Coeff < 1 then
         Result := Bad (Invalid ("max_coeff", "must be at least 1"));
      else
         for I in X'Range loop
            if X (I) = 0.0 then
               Rel := [others => 0];
               Rel (Rel'First + I - X'First) := 1;
               Result := (Success, No_Value, 0, 0, 0);
               return;
            end if;
         end loop;
         Initialize (S, X);
         Result := S.Fault;
         if Result.Status = Failure then
            return;
         end if;
         Bound := Real (Max_Coeff) * F.Sqrt (Real (S.N));
         if Max_Iter > 0 and then Relation (S, Max_Coeff, Rel, Result) then
            return;
         end if;
         for It in 1 .. Max_Iter loop
            Step (S);
            Result := S.Fault;
            if Result.Status = Failure then
               return;
            end if;
            if Relation (S, Max_Coeff, Rel, Result) then
               if Result.Status = Success then
                  Result.Value := It;
               end if;
               return;
            end if;
            Diagonal (S, False, R, Hmax);
            if not (Hmax > 0.0) or else 1.0 / Hmax > Bound then
               Result := Missing ("no relation within the norm bound");
               return;
            end if;
         end loop;
         Result := Missing ("iteration limit reached");
      end if;
   end Pslq;
end Ricemath_Expmath.Pslq;
