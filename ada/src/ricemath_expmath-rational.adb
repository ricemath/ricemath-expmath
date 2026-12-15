--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
with Ricemath_Expmath.Floats;

package body Ricemath_Expmath.Rational
  with SPARK_Mode => Off  --  Float input and exact 128-bit integer arithmetic.
is
   pragma Unsuppress (Overflow_Check);
   type Wide is range -(2**127) .. 2**127 - 1;
   package F is new Ricemath_Expmath.Floats (Real);
   Limit : constant Long_Float := 2.0**30;

   function Fail (E : Error) return Fraction_Result
   is (Failure, E.Kind, E.Name_Length, E.Reason_Length, E);
   function Pair_Fail (E : Error) return Pair_Result
   is (Failure, E.Kind, E.Name_Length, E.Reason_Length, E);
   function Floor_Div (A, B : Wide) return Wide
   is ((A - A mod B) / B)
   with Pre => B > 0;

   function Output (P, Q : Wide) return Fraction_Result;
   function Gcd (A0, B0 : Wide) return Wide;
   procedure Bezout_Left (P, Q : Wide; A, B : out Wide);
   function Simplest_Open (Lo, Ld, Hi, Hd : Wide) return Fraction_Result;
   function Simplest_Cf (Lo, Ld, Hi, Hd : Wide) return Fraction_Result;
   procedure Decompose (V : Long_Float; M : out Wide; S : out Natural);
   function Exact_X (X : Real; M : out Wide; S : out Natural) return Boolean;
   function Simplest (Lo0, Ld0, Hi0, Hd0 : Wide) return Fraction_Result;

   --  Convert an exact result to the public integer types.
   function Output (P, Q : Wide) return Fraction_Result is
   begin
      if P < Wide (Integer_64'First) or else P > Wide (Integer_64'Last) then
         return Fail (Unavailable ("numerator is outside i64"));
      elsif Q < 0 or else Q > Wide (Unsigned_32'Last) then
         return Fail (Unavailable ("denominator is outside u32"));
      end if;
      return
        (Success,
         No_Value,
         0,
         0,
         (Integer_64 (P), Unsigned_32 (Q)));
   end Output;

   function Gcd (A0, B0 : Wide) return Wide is
      A : Wide := abs A0;
      B : Wide := B0;
      T : Wide;
   begin
      while B /= 0 loop
         T := A mod B;
         A := B;
         B := T;
      end loop;
      return A;
   end Gcd;

   --  Bezout pair (a, b): p*b - q*a = 1 with 1 <= b <= q.
   procedure Bezout_Left (P, Q : Wide; A, B : out Wide) is
      Old_R : Wide := P;
      R     : Wide := Q;
      Old_S : Wide := 1;
      S     : Wide := 0;
      K, T  : Wide;
   begin
      while R /= 0 loop
         K := Floor_Div (Old_R, R);
         T := Old_R - K * R;
         Old_R := R;
         R := T;
         T := Old_S - K * S;
         Old_S := S;
         S := T;
      end loop;
      B := (Old_S * (if Old_R < 0 then -1 else 1)) mod Q;
      if B = 0 then
         B := Q;
      end if;
      A := (P * B - 1) / Q;
   end Bezout_Left;

   function Farey_Neighbors
     (P : Integer_64; Q, N : Unsigned_32) return Pair_Result
   is
      A, B, C, D, T : Wide;
   begin
      if Q = 0 then
         return Pair_Fail (Invalid ("q", "must be positive"));
      elsif abs Wide (P) > 2**31 or else Gcd (Wide (P), Wide (Q)) /= 1 then
         return
           Pair_Fail
             (Invalid
                ("p", "must be reduced and have magnitude at most 2^31"));
      elsif N < Q or else N > 2**31 then
         return Pair_Fail (Invalid ("n", "must be in q..=2^31"));
      end if;
      Bezout_Left (Wide (P), Wide (Q), A, B);
      T := (Wide (N) - B) / Wide (Q);
      declare
         L : constant Fraction_Result :=
           Output (A + T * Wide (P), B + T * Wide (Q));
      begin
         Bezout_Left (-Wide (P), Wide (Q), C, D);
         C := -C;
         T := (Wide (N) - D) / Wide (Q);
         declare
            R : constant Fraction_Result :=
              Output (C + T * Wide (P), D + T * Wide (Q));
         begin
            if L.Status = Failure then
               return Pair_Fail (L.Fault);
            elsif R.Status = Failure then
               return Pair_Fail (R.Fault);
            end if;
            return (Success, No_Value, 0, 0, (L.Value, R.Value));
         end;
      end;
   end Farey_Neighbors;

   function Simplest_Open (Lo, Ld, Hi, Hd : Wide) return Fraction_Result is
      Lf, Hf, First, Last, Upper, Lower : Wide;
   begin
      if Hd = 0 then
         return Output (Floor_Div (Lo, Ld) + 1, 1);
      end if;
      Lf := Floor_Div (Lo, Ld);
      Hf := Floor_Div (Hi, Hd);
      First := Lf + 1;
      Last := Hf - (if Hi mod Hd = 0 then 1 else 0);
      if First <= Last then
         return Output (First, 1);
      end if;
      Upper := Hi - Lf * Hd;
      Lower := Lo - Lf * Ld;
      declare
         Inner : constant Fraction_Result :=
           (if Lower = 0
            then Simplest_Open (Hd, Upper, 1, 0)
            else Simplest_Open (Hd, Upper, Ld, Lower));
      begin
         if Inner.Status = Failure then
            return Inner;
         end if;
         return
           Output
             (Lf * Wide (Inner.Value.Numerator)
              + Wide (Inner.Value.Denominator),
              Wide (Inner.Value.Numerator));
      end;
   end Simplest_Open;

   function Simplest_Cf (Lo, Ld, Hi, Hd : Wide) return Fraction_Result is
      First, Last, Item : Wide;
   begin
      if Hi <= 0 then
         declare
            Value : constant Fraction_Result := Simplest_Cf (-Hi, Hd, -Lo, Ld);
         begin
            if Value.Status = Failure then
               return Value;
            end if;
            return
              Output
                (-Wide (Value.Value.Numerator),
                 Wide (Value.Value.Denominator));
         end;
      end if;
      First := Floor_Div (Lo, Ld) + 1;
      Last := Floor_Div (Hi, Hd) - (if Hi mod Hd = 0 then 1 else 0);
      if First <= Last then
         if First <= 0 and then Last >= 0 then
            Item := 0;
         elsif Last < 0 then
            Item := Last;
         else
            Item := First;
         end if;
         return Output (Item, 1);
      end if;
      return Simplest_Open (Lo, Ld, Hi, Hd);
   end Simplest_Cf;

   function Simplest_Between
     (P1 : Integer_64; Q1 : Unsigned_32; P2 : Integer_64; Q2 : Unsigned_32)
      return Fraction_Result is
   begin
      if Q1 = 0 then
         return Fail (Invalid ("q1", "must be positive"));
      elsif Q2 = 0 then
         return Fail (Invalid ("q2", "must be positive"));
      elsif abs Wide (P1) > 2**31 then
         return Fail (Invalid ("p1", "magnitude must be at most 2^31"));
      elsif abs Wide (P2) > 2**31
        or else Wide (P1) * Wide (Q2) >= Wide (P2) * Wide (Q1)
      then
         return
           Fail
             (Invalid
                ("p2",
                 "must define a larger endpoint and magnitude at most 2^31"));
      end if;
      return Simplest_Cf (Wide (P1), Wide (Q1), Wide (P2), Wide (Q2));
   end Simplest_Between;

   --  Split a float of the checked range into sign * m / 2^s, m odd.
   procedure Decompose (V : Long_Float; M : out Wide; S : out Natural) is
      A    : constant Long_Float := abs V;
      Mant : Wide;
      E    : Integer;
   begin
      M := 0;
      S := 0;
      if A = 0.0 then
         return;
      end if;
      Mant := Wide (Long_Float'Truncation (Long_Float'Fraction (A) * 2.0**53));
      E := Long_Float'Exponent (A) - 53;
      while Mant mod 2 = 0 loop
         Mant := Mant / 2;
         E := E + 1;
      end loop;
      if E >= 0 then
         Mant := Mant * 2**E;
      else
         S := -E;
      end if;
      M := (if V < 0.0 then -Mant else Mant);
   end Decompose;

   --  Range check of x, then its exact decomposition.
   function Exact_X (X : Real; M : out Wide; S : out Natural) return Boolean
   is
      V : constant Long_Float := Long_Float (X);
   begin
      M := 0;
      S := 0;
      if abs V > 0.0 and then (abs V < 1.0 / Limit or else abs V >= Limit)
      then
         return False;
      end if;
      Decompose (V, M, S);
      return True;
   end Exact_X;

   Range_Fault : constant String :=
     "x is outside the range 2^-30 <= |x| < 2^30";

   function Best_Rational
     (X : Real; Max_Den : Long_Long_Integer) return Fraction_Result
   is
      M, D, Bound, N, R, T, Left, Right : Wide;
      P0                                : Wide := 0;
      Q0                                : Wide := 1;
      P1                                : Wide := 1;
      Q1                                : Wide := 0;
      P2, Q2, A, P, Q                   : Wide;
      S                                 : Natural;
   begin
      if not F.Is_Finite (X) then
         return Fail (Invalid ("x", "must be finite"));
      elsif Max_Den < 1 or else Max_Den > 2**31 then
         return Fail (Invalid ("max_den", "must be in 1..=2^31"));
      elsif not Exact_X (X, M, S) then
         return Fail (Unavailable (Range_Fault));
      end if;
      D := 2**S;
      Bound := Wide (Max_Den);
      if D <= Bound then
         return Output (M, D);
      end if;
      N := M;
      R := D;
      loop
         A := Floor_Div (N, R);
         P2 := A * P1 + P0;
         Q2 := A * Q1 + Q0;
         exit when Q2 > Bound;
         P0 := P1;
         Q0 := Q1;
         P1 := P2;
         Q1 := Q2;
         T := N mod R;
         N := R;
         R := T;
      end loop;
      T := (Bound - Q0) / Q1;
      P := P0 + T * P1;
      Q := Q0 + T * Q1;
      Left := abs (M * Q - P * D) * Q1;
      Right := abs (M * Q1 - P1 * D) * Q;
      if Left < Right
        or else (Left = Right and then (Q < Q1 or else (Q = Q1 and P < P1)))
      then
         return Output (P, Q);
      end if;
      return Output (P1, Q1);
   end Best_Rational;

   --  Descend by floor and reciprocal; accumulate the convergents.
   function Simplest (Lo0, Ld0, Hi0, Hd0 : Wide) return Fraction_Result is
      Lo        : Wide := Lo0;
      Ld        : Wide := Ld0;
      Hi        : Wide := Hi0;
      Hd        : Wide := Hd0;
      P0        : Wide := 0;
      Q0        : Wide := 1;
      P1        : Wide := 1;
      Q1        : Wide := 0;
      Fl, Rest, T, A : Wide;
      Done      : Boolean;
   begin
      loop
         Fl := Floor_Div (Lo, Ld);
         Rest := Lo mod Ld;
         Done := True;
         if Rest = 0 then
            A := Fl;
         elsif Fl < Floor_Div (Hi, Hd) then
            A := Fl + 1;
         else
            Done := False;
         end if;
         if Done then
            return Output (A * P1 + P0, A * Q1 + Q0);
         end if;
         T := P1;
         P1 := Fl * P1 + P0;
         P0 := T;
         T := Q1;
         Q1 := Fl * Q1 + Q0;
         Q0 := T;
         T := Hi - Fl * Hd;
         Hi := Ld;
         Lo := Hd;
         Ld := T;
         Hd := Rest;
      end loop;
   end Simplest;

   function Rational_Within (X, Tol : Real) return Fraction_Result is
      Tv                                    : constant Long_Float :=
        Long_Float (Tol);
      M, Tm, D, Center, Radius, Lo, Hi      : Wide;
      Ceil_Lo, Floor_Hi, Fl, Nearest        : Wide;
      S, Ts, Common                         : Natural;
   begin
      if not F.Is_Finite (X) then
         return Fail (Invalid ("x", "must be finite"));
      elsif not F.Is_Finite (Tol) then
         return Fail (Invalid ("tol", "must be finite"));
      elsif Tv < 1.0 / Limit or else Tv > Limit then
         return Fail (Invalid ("tol", "must be in [2^-30, 2^30]"));
      elsif not Exact_X (X, M, S) then
         return Fail (Unavailable (Range_Fault));
      end if;
      Decompose (Tv, Tm, Ts);
      Common := Natural'Max (S, Ts);
      D := 2**Common;
      Center := M * 2**(Common - S);
      Radius := Tm * 2**(Common - Ts);
      Lo := Center - Radius;
      Hi := Center + Radius;
      Ceil_Lo := -Floor_Div (-Lo, D);
      Floor_Hi := Floor_Div (Hi, D);
      if Ceil_Lo <= Floor_Hi then
         Fl := Floor_Div (Center, D);
         Nearest := Fl + (if 2 * (Center mod D) > D then 1 else 0);
         return
           Output (Wide'Min (Wide'Max (Nearest, Ceil_Lo), Floor_Hi), 1);
      end if;
      return Simplest (Lo, D, Hi, D);
   end Rational_Within;
end Ricemath_Expmath.Rational;
