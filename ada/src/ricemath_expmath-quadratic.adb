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

   --  The routines below use checked wide arithmetic and unbounded loops.
   subtype Int is Long_Long_Integer;
   U64_Last : constant Wide := Wide (Unsigned_64'Last);
   function Lengths_Fail (E : Error) return Lengths_Result
   with SPARK_Mode => Off;
   function Count_Fail (E : Error) return Count_Result
   with SPARK_Mode => Off;
   procedure Mul (A, B : Wide; R : out Wide; Ok : in out Boolean)
   with SPARK_Mode => Off;
   procedure Add (A, B : Wide; R : out Wide; Ok : in out Boolean)
   with SPARK_Mode => Off;
   function Floor_Div (A, B : Int) return Int
   with SPARK_Mode => Off;
   type State is record
      P, Q : Int;
   end record;
   procedure Q_Step (S : State; D, Root : Int; A : out Int; Next : out State)
   with SPARK_Mode => Off;
   function Next_State (S : State; D, Root : Int) return State
   with SPARK_Mode => Off;
   function General_N_Bad (N : Unsigned_64) return Boolean
   with SPARK_Mode => Off;
   function Lengths_Fail (E : Error) return Lengths_Result
   with SPARK_Mode => Off
   is
   begin
      return (Failure, E.Kind, E.Name_Length, E.Reason_Length, E);
   end Lengths_Fail;
   function Count_Fail (E : Error) return Count_Result
   with SPARK_Mode => Off
   is
   begin
      return (Failure, E.Kind, E.Name_Length, E.Reason_Length, E);
   end Count_Fail;
   procedure Mul (A, B : Wide; R : out Wide; Ok : in out Boolean)
   with SPARK_Mode => Off
   is
   begin
      if A /= 0 and then B > Wide'Last / A then
         Ok := False;
      end if;
      R := A * B;
   end Mul;
   procedure Add (A, B : Wide; R : out Wide; Ok : in out Boolean)
   with SPARK_Mode => Off
   is
   begin
      if B > Wide'Last - A then
         Ok := False;
      end if;
      R := A + B;
   end Add;
   function Floor_Div (A, B : Int) return Int
   with SPARK_Mode => Off
   is
      Q : Int := A / B;
   begin
      if A mod B /= 0 and then A < 0 then
         Q := Q - 1;
      end if;
      return Q;
   end Floor_Div;
   procedure Q_Step (S : State; D, Root : Int; A : out Int; Next : out State)
   with SPARK_Mode => Off
   is
      Num : constant Int := S.P + Root + (if S.Q < 0 then 1 else 0);
   begin
      A := (if S.Q > 0 then Floor_Div (Num, S.Q) else Floor_Div (-Num, -S.Q));
      Next.P := A * S.Q - S.P;
      Next.Q := (D - Next.P * Next.P) / S.Q;
   end Q_Step;
   function Next_State (S : State; D, Root : Int) return State
   with SPARK_Mode => Off
   is
      A : Int;
      N : State;
   begin
      Q_Step (S, D, Root, A, N);
      return N;
   end Next_State;
   procedure Quadratic_Cf
     (P, Q   : Long_Long_Integer;
      D      : Unsigned_64;
      Terms  : in out Signed_Array;
      Result : out Lengths_Result)
   with SPARK_Mode => Off
   is
      S     : constant Unsigned_64 := Isqrt (D);
      Start : constant State := (P, Q);
      Di    : Int;
      Ri    : Int;
      Slow  : State;
      Fast  : State;
      Pre   : Unsigned_64 := 0;
      Per   : Unsigned_64 := 1;
      Cur   : State := Start;
      A     : Int;
      Nxt   : State;
      Count : Natural := 0;
   begin
      if S * S = D or else D > 2**40 then
         Result :=
           Lengths_Fail (Invalid ("d", "must be nonsquare and at most 2^40"));
         return;
      elsif Q = 0 or else abs Q > 2**20 then
         Result :=
           Lengths_Fail
             (Invalid ("q", "must be nonzero with magnitude at most 2^20"));
         return;
      elsif abs P > 2**20 then
         Result :=
           Lengths_Fail (Invalid ("p", "must have magnitude at most 2^20"));
         return;
      end if;
      Di := Int (D);
      Ri := Int (S);
      if (Di - P * P) mod Q /= 0 then
         Result := Lengths_Fail (Invalid ("q", "must divide d - p*p"));
         return;
      end if;
      Slow := Next_State (Start, Di, Ri);
      Fast := Next_State (Slow, Di, Ri);
      while Slow /= Fast loop
         Slow := Next_State (Slow, Di, Ri);
         Fast := Next_State (Next_State (Fast, Di, Ri), Di, Ri);
      end loop;
      Slow := Start;
      while Slow /= Fast loop
         Slow := Next_State (Slow, Di, Ri);
         Fast := Next_State (Fast, Di, Ri);
         Pre := Pre + 1;
      end loop;
      Fast := Next_State (Slow, Di, Ri);
      while Slow /= Fast loop
         Fast := Next_State (Fast, Di, Ri);
         Per := Per + 1;
      end loop;
      while Unsigned_64 (Count) < Pre + Per and then Count < Terms'Length loop
         Q_Step (Cur, Di, Ri, A, Nxt);
         Terms (Terms'First + Count) := A;
         Cur := Nxt;
         Count := Count + 1;
      end loop;
      Result := (Success, No_Value, 0, 0, (Pre, Per));
   end Quadratic_Cf;
   function Pell_Negative (N : Unsigned_64) return Pair_Result
   with SPARK_Mode => Off
   is
      Root   : Unsigned_64 := Isqrt (N);
      Period : Unsigned_64;
      Empty  : Unsigned_Array (1 .. 0) := [others => 0];
   begin
      if Root * Root = N then
         return Failed ("must not be a perfect square", "n");
      end if;
      Sqrt_Cf (N, Empty, Root, Period);
      if Period mod 2 = 0 then
         return Failed ("an even period has no negative Pell solution");
      end if;
      return Convergent (N, Root, Period);
   end Pell_Negative;
   function Pell_Nth (N : Unsigned_64; K : Unsigned_64) return Pair_Result
   with SPARK_Mode => Off
   is
      Root          : constant Unsigned_64 := Isqrt (N);
      F             : constant Pair_Result := Pell (N);
      X1, Y1, X, Y  : Wide;
      NX, NY, T     : Wide;
      T1, T2, T3    : Wide;
      Ok            : Boolean;
   begin
      if Root * Root = N then
         return Failed ("must not be a perfect square", "n");
      elsif K = 0 then
         return Failed ("must be positive", "k");
      elsif F.Status = Failure then
         return F;
      end if;
      X1 := Wide (F.Value.X);
      Y1 := Wide (F.Value.Y);
      X := 1;
      Y := 0;
      for J in 1 .. K loop
         Ok := True;
         Mul (Wide (N), Y1, T, Ok);
         Mul (T, Y, T1, Ok);
         Mul (X1, X, T2, Ok);
         Add (T1, T2, NX, Ok);
         Mul (X1, Y, T1, Ok);
         Mul (Y1, X, T3, Ok);
         Add (T1, T3, NY, Ok);
         if not Ok then
            return Failed ("a Pell power is outside u128");
         elsif NX > U64_Last then
            return Failed ("x is outside u64");
         elsif NY > U64_Last then
            return Failed ("y is outside u64");
         end if;
         X := NX;
         Y := NY;
      end loop;
      return (Success, No_Value, 0, 0, (Unsigned_64 (X), Unsigned_64 (Y)));
   end Pell_Nth;
   function General_N_Bad (N : Unsigned_64) return Boolean
   with SPARK_Mode => Off
   is
   begin
      return N < 2 or else Isqrt (N) * Isqrt (N) = N;
   end General_N_Bad;
   procedure Pell_General
     (N      : Unsigned_64;
      C      : Long_Long_Integer;
      Output : in out Pair_Array;
      Result : out Count_Result)
   with SPARK_Mode => Off
   is
      Magnitude         : constant Wide :=
        (if C < 0 then Wide (-(C + 1)) + 1 else Wide (C));
      F                 : constant Pair_Result := Pell (N);
      M, D, A           : Wide := 0;
      P2, Q2, P1, Q1    : Wide;
      P, Q, PP, NQQ, T  : Wide;
      Ok                : Boolean;
      Count             : Unsigned_64 := 0;
      Root              : constant Wide := Wide (Isqrt (N));
   begin
      if General_N_Bad (N) then
         Result :=
           Count_Fail (Invalid ("n", "must be nonsquare and at least two"));
         return;
      elsif C = 0 or else Magnitude * Magnitude >= Wide (N) then
         Result := Count_Fail (Invalid ("c", "requires 0 < c*c < n"));
         return;
      elsif F.Status = Failure then
         Result := Count_Fail (F.Fault);
         return;
      end if;
      D := 1;
      A := Root;
      P2 := 0;
      Q2 := 1;
      P1 := 1;
      Q1 := 0;
      loop
         P := A * P1 + P2;
         Q := A * Q1 + Q2;
         if P > U64_Last then
            Result := Count_Fail (Unavailable ("x is outside u64"));
            return;
         elsif Q > U64_Last then
            Result := Count_Fail (Unavailable ("y is outside u64"));
            return;
         end if;
         Ok := True;
         PP := P * P;
         Mul (Q * Q, Wide (N), NQQ, Ok);
         if not Ok then
            Result := Count_Fail (Unavailable ("a residual is outside u128"));
            return;
         end if;
         T := (if PP > NQQ then PP - NQQ else NQQ - PP);
         if T = Magnitude and then (PP > NQQ) = (C > 0) then
            if Count < Unsigned_64 (Output'Length) then
               Output (Output'First + Natural (Count)) :=
                 (Unsigned_64 (P), Unsigned_64 (Q));
            end if;
            Count := Count + 1;
         end if;
         if Unsigned_64 (P) = F.Value.X and then Unsigned_64 (Q) = F.Value.Y
         then
            Result := (Success, No_Value, 0, 0, Count);
            return;
         end if;
         P2 := P1;
         Q2 := Q1;
         P1 := P;
         Q1 := Q;
         Step (Wide (N), Root, M, D, A);
      end loop;
   end Pell_General;
   function Pell_General_Next (N, X, Y : Unsigned_64) return Pair_Result
   with SPARK_Mode => Off
   is
      F                  : Pair_Result;
      X1, Y1, NX, NY, T  : Wide;
      T1, T2             : Wide;
      Ok                 : Boolean := True;
   begin
      if General_N_Bad (N) then
         return Failed ("must be nonsquare and at least two", "n");
      elsif Y = 0 then
         return Failed ("must be positive", "y");
      end if;
      F := Pell (N);
      if F.Status = Failure then
         return F;
      end if;
      X1 := Wide (F.Value.X);
      Y1 := Wide (F.Value.Y);
      Mul (Wide (N), Wide (Y), T, Ok);
      Mul (T, Y1, T1, Ok);
      Mul (Wide (X), X1, T2, Ok);
      Add (T1, T2, NX, Ok);
      Mul (Wide (X), Y1, T1, Ok);
      Mul (Wide (Y), X1, T2, Ok);
      Add (T1, T2, NY, Ok);
      if not Ok then
         return Failed ("a generalized Pell successor is outside u128");
      elsif NX > U64_Last then
         return Failed ("x is outside u64");
      elsif NY > U64_Last then
         return Failed ("y is outside u64");
      end if;
      return (Success, No_Value, 0, 0, (Unsigned_64 (NX), Unsigned_64 (NY)));
   end Pell_General_Next;
end Ricemath_Expmath.Quadratic;
