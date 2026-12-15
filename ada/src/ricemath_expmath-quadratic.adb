--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

package body Ricemath_Expmath.Quadratic
  with SPARK_Mode => On
is
   pragma Unsuppress (Overflow_Check);
   type Wide is mod 2**128;
   function Failed (Fault : Error) return Pair_Result
   with
     Pre =>
       Fault.Name_Length <= Name_Size'Last
       and Fault.Reason_Length <= Reason_Size'Last;
   function Failed (Fault : Error) return Pair_Result
   is (Failure, Fault.Kind, Fault.Name_Length, Fault.Reason_Length, Fault);
   function Isqrt (N : Unsigned_64) return Unsigned_64;
   procedure Step (N, Root : Wide; M, D, A : in out Wide);
   function Convergent
     (N : Unsigned_64; Count : Unsigned_64) return Pair_Result;
   function Isqrt (N : Unsigned_64) return Unsigned_64 is
      Low  : Wide := 0;
      High : Wide := 2**32;
      Mid  : Wide;
   begin
      while High - Low > 1 loop
         Mid := (Low + High) / 2;
         if Mid * Mid <= Wide (N) then
            Low := Mid;
         else
            High := Mid;
         end if;
      end loop;
      return Unsigned_64 (Low);
   end Isqrt;
   --  Exact complete-quotient recurrence; all intermediates fit in 128 bits.
   procedure Step (N, Root : Wide; M, D, A : in out Wide) is
   begin
      M := D * A - M;
      --  Nonsquare complete quotients have D > 0. Guard unreachable
      --  zero states so this internal integer operation is total.
      if D /= 0 then
         D := (N - M * M) / D;
      end if;
      if D /= 0 then
         A := (Root + M) / D;
      end if;
   end Step;
   procedure Sqrt_Cf
     (N      : Unsigned_64;
      Terms  : in out Unsigned_Array;
      Root   : out Unsigned_64;
      Period : out Unsigned_64)
   is
      M : Wide := 0;
      D : Wide := 1;
      A : Wide;
   begin
      Root := Isqrt (N);
      Period := 0;
      if Root * Root = N then
         return;
      end if;
      A := Wide (Root);
      loop
         Step (Wide (N), Wide (Root), M, D, A);
         if Period < Unsigned_64 (Terms'Length) then
            Terms (Terms'First + Natural (Period)) := Unsigned_64 (A);
         end if;
         Period := Period + 1;
         exit when A = 2 * Wide (Root);
      end loop;
   end Sqrt_Cf;
   function Convergent
     (N : Unsigned_64; Count : Unsigned_64) return Pair_Result
   is
      Root      : constant Wide := Wide (Isqrt (N));
      M, P2, Q1 : Wide := 0;
      D, Q2, P1 : Wide := 1;
      A         : Wide := Root;
      P, Q      : Wide;
   begin
      for J in 1 .. Count loop
         --  A <= 2*Root < 2^33 and prior convergents fit u64.
         --  Thus these products cannot overflow u128 (or signed 128 bits).
         P := A * P1 + P2;
         Q := A * Q1 + Q2;
         if P > Wide (Unsigned_64'Last) then
            return Failed (Unavailable ("x is outside u64"));
         elsif Q > Wide (Unsigned_64'Last) then
            return Failed (Unavailable ("y is outside u64"));
         end if;
         P2 := P1;
         Q2 := Q1;
         P1 := P;
         Q1 := Q;
         Step (Wide (N), Root, M, D, A);
      end loop;
      return (Success, No_Value, 0, 0, (Unsigned_64 (P1), Unsigned_64 (Q1)));
   end Convergent;
   function Pell (N : Unsigned_64) return Pair_Result is
      Root   : Unsigned_64 := Isqrt (N);
      Period : Unsigned_64;
      Empty  : Unsigned_Array (1 .. 0);
   begin
      if Root * Root = N then
         return Failed (Invalid ("n", "must not be a perfect square"));
      end if;
      Sqrt_Cf (N, Empty, Root, Period);
      return Convergent (N, (if Period mod 2 = 0 then Period else 2 * Period));
   end Pell;
end Ricemath_Expmath.Quadratic;
