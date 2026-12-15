--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

package body Ricemath_Expmath.Quadratic
  with SPARK_Mode => On
is
   pragma Unsuppress (Overflow_Check);
   type Wide is mod 2**128;
   function Failed (Reason : String; Name : String := "") return Pair_Result
   with
     Pre =>
       Name'Length <= Name_Size'Last and Reason'Length <= Reason_Size'Last;
   function Failed (Reason : String; Name : String := "") return Pair_Result
   is (if Name = ""
       then
         (Failure,
          No_Value,
          0,
          Reason'Length,
          (No_Value, 0, Reason'Length, Reason))
       else
         (Failure,
          Invalid_Input,
          Name'Length,
          Reason'Length,
          (Invalid_Input, Name'Length, Reason'Length, Reason, Name)));
   function Isqrt (N : Unsigned_64) return Unsigned_64
   with Post => Isqrt'Result < 2**32;
   procedure Step (N, Root : Wide; M, D, A : in out Wide);
   function Convergent
     (N, Sqrt_N : Unsigned_64; Count : Unsigned_64) return Pair_Result;
   function Isqrt (N : Unsigned_64) return Unsigned_64 is
      Low  : Long_Long_Integer := 0;
      High : Long_Long_Integer := 2**32;
      Mid  : Long_Long_Integer;
   begin
      while High - Low > 1 loop
         pragma Loop_Invariant (0 <= Low and Low < High and High <= 2**32);
         pragma Loop_Variant (Decreases => High - Low);
         Mid := (Low + High) / 2;
         if Wide (Mid) * Wide (Mid) <= Wide (N) then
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
      --  Quadratic periods fit u64; a finite loop also exposes termination.
      for Index in Unsigned_64 range 0 .. Unsigned_64'Last - 1 loop
         Step (Wide (N), Wide (Root), M, D, A);
         if Index < Unsigned_64 (Terms'Length) then
            Terms (Terms'First + Natural (Index)) := Unsigned_64 (A mod 2**64);
         end if;
         Period := Index + 1;
         exit when A = 2 * Wide (Root);
      end loop;
   end Sqrt_Cf;
   function Convergent
     (N, Sqrt_N : Unsigned_64; Count : Unsigned_64) return Pair_Result
   is
      Root      : constant Wide := Wide (Sqrt_N);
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
            return Failed ("x is outside u64");
         elsif Q > Wide (Unsigned_64'Last) then
            return Failed ("y is outside u64");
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
      Empty  : Unsigned_Array (1 .. 0) := [others => 0];
   begin
      if Root * Root = N then
         return Failed ("must not be a perfect square", "n");
      end if;
      Sqrt_Cf (N, Empty, Root, Period);
      pragma Assert (Empty = Unsigned_Array'(1 .. 0 => 0));
      return
        Convergent
          (N, Root, (if Period mod 2 = 0 then Period else 2 * Period));
   end Pell;
end Ricemath_Expmath.Quadratic;
