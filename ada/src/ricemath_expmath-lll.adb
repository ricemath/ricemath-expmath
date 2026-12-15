--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
with Ada.Exceptions;

package body Ricemath_Expmath.Lll
  with SPARK_Mode => Off  --  Float Gram-Schmidt and checked wide arithmetic.
is
   pragma Unsuppress (Overflow_Check);
   pragma Unsuppress (Range_Check);
   pragma Unsuppress (Index_Check);
   pragma Unsuppress (Division_Check);

   Max_N : constant := 8;
   Limit : constant Integer_64 := 2**20;
   Tiny  : constant Long_Float := 2.0**(-40);

   type Wide is range -(2**127) .. 2**127 - 1;
   No_Value_Error : exception;
   type Vector is array (0 .. Max_N - 1) of Long_Float;
   type Matrix is array (0 .. Max_N - 1, 0 .. Max_N - 1) of Long_Float;
   type Gs is record
      Mu, V : Matrix;
      Bb    : Vector;
   end record;
   subtype Small_Array is Integer_Array (0 .. Max_N - 1);
   subtype Work_Array is Integer_Array (0 .. 63);

   Good : constant Outcome := (Success, No_Value, 0, 0, 0);

   function Failed (Fault : Error) return Outcome
   is (Failure, Fault.Kind, Fault.Name_Length, Fault.Reason_Length, Fault);

   function Done (Count : Natural) return Outcome
   is (Success, No_Value, 0, 0, Count);

   procedure Fail (Reason : String)
   with No_Return;
   procedure Fail (Reason : String) is
   begin
      raise No_Value_Error with Reason;
   end Fail;

   --  The failed outcome of an internal exception.
   function Raised (E : Ada.Exceptions.Exception_Occurrence) return Outcome
   is (Failed (Unavailable (Ada.Exceptions.Exception_Message (E))));

   function Rd (A : Integer_Array; I : Natural) return Integer_64
   is (A (A'First + I));

   procedure Wr (A : in out Integer_Array; I : Natural; V : Integer_64);
   procedure Wr (A : in out Integer_Array; I : Natural; V : Integer_64) is
   begin
      A (A'First + I) := V;
   end Wr;

   function Ix (Cols, R, C : Natural) return Natural
   is (R * Cols + C);

   function In_I64 (V : Wide) return Boolean
   is (V in Wide (Integer_64'First) .. Wide (Integer_64'Last));

   --  a*b + c with a check after each step, as the Rust helper.
   function Mul_Add (A, B, C : Integer_64) return Integer_64;
   function Mul_Add (A, B, C : Integer_64) return Integer_64 is
      P : constant Wide := Wide (A) * Wide (B);
   begin
      if not In_I64 (P) or else not In_I64 (P + Wide (C)) then
         Fail ("an integer result is outside i64");
      end if;
      return Integer_64 (P + Wide (C));
   end Mul_Add;

   function Neg (Q : Integer_64) return Integer_64;
   function Neg (Q : Integer_64) return Integer_64 is
   begin
      if Q = Integer_64'First then
         Fail ("overflow");
      end if;
      return -Q;
   end Neg;

   --  Gram-Schmidt of the first N vectors; mu(i,j) = (b_i . v_j) / B_j.
   --  Dependent vectors (B_i <= 2^-40 b_i.b_i) are No_Value.
   procedure Gram_Schmidt (B : Integer_Array; Dim, N : Natural; G : out Gs);
   procedure Gram_Schmidt (B : Integer_Array; Dim, N : Natural; G : out Gs) is
      V       : Vector;
      Dot, Bn : Long_Float;
      Own, M  : Long_Float;
      Base    : Natural;
   begin
      G :=
        (Mu => [others => [others => 0.0]],
         V  => [others => [others => 0.0]],
         Bb => [others => 0.0]);
      for I in 0 .. N - 1 loop
         Base := I * Dim;
         V := [others => 0.0];
         for T in 0 .. Dim - 1 loop
            V (T) := Long_Float (Rd (B, Base + T));
         end loop;
         for J in 0 .. I - 1 loop
            Dot := 0.0;
            for T in 0 .. Dim - 1 loop
               Dot := Dot + Long_Float (Rd (B, Base + T)) * G.V (J, T);
            end loop;
            M := Dot / G.Bb (J);
            G.Mu (I, J) := M;
            for T in V'Range loop
               V (T) := V (T) - M * G.V (J, T);
            end loop;
         end loop;
         Bn := 0.0;
         Own := 0.0;
         for T in V'Range loop
            Bn := Bn + V (T) * V (T);
         end loop;
         for T in 0 .. Dim - 1 loop
            Own := Own + Long_Float (Rd (B, Base + T))**2;
         end loop;
         if Bn /= Bn or else Bn <= Tiny * Own then
            Fail ("dependent vectors");
         end if;
         for T in V'Range loop
            G.V (I, T) := V (T);
         end loop;
         G.Bb (I) := Bn;
      end loop;
   end Gram_Schmidt;

   --  b_k = b_k - q b_j with checked arithmetic.
   procedure Sub_Row
     (B : in out Integer_Array; Dim, K, J : Natural; Q : Integer_64);
   procedure Sub_Row
     (B : in out Integer_Array; Dim, K, J : Natural; Q : Integer_64)
   is
      Nq  : constant Integer_64 := Neg (Q);
      Src : Small_Array := [others => 0];
   begin
      for T in 0 .. Dim - 1 loop
         Src (T) := Rd (B, J * Dim + T);
      end loop;
      for T in 0 .. Dim - 1 loop
         Wr (B, K * Dim + T, Mul_Add (Nq, Src (T), Rd (B, K * Dim + T)));
      end loop;
   end Sub_Row;

   procedure Swap_Rows (B : in out Integer_Array; Dim, K : Natural);
   procedure Swap_Rows (B : in out Integer_Array; Dim, K : Natural) is
      Tmp : Integer_64;
   begin
      for T in 0 .. Dim - 1 loop
         Tmp := Rd (B, (K - 1) * Dim + T);
         Wr (B, (K - 1) * Dim + T, Rd (B, K * Dim + T));
         Wr (B, K * Dim + T, Tmp);
      end loop;
   end Swap_Rows;

   --  Round half away from zero (Float::round_to_i64).
   function Round_Mu (M : Long_Float) return Integer_64;
   function Round_Mu (M : Long_Float) return Integer_64 is
   begin
      if M /= M or else M < -(2.0**63) or else M >= 2.0**63 then
         Fail ("overflow");
      end if;
      return Integer_64 (Long_Float'Rounding (M));
   end Round_Mu;

   procedure Reduce
     (Basis : in out Integer_Array; Dim, N : Natural; Swaps : out Natural);
   procedure Reduce
     (Basis : in out Integer_Array; Dim, N : Natural; Swaps : out Natural)
   is
      G : Gs;
      K : Natural := 1;
      Q : Integer_64;
      M : Long_Float;
   begin
      Swaps := 0;
      Gram_Schmidt (Basis, Dim, N, G);
      while K < N loop
         Q := Round_Mu (G.Mu (K, K - 1));
         if Q /= 0 then
            Sub_Row (Basis, Dim, K, K - 1, Q);
            Gram_Schmidt (Basis, Dim, N, G);
         end if;
         M := G.Mu (K, K - 1);
         if G.Bb (K) < (0.75 - M * M) * G.Bb (K - 1) then
            Swap_Rows (Basis, Dim, K);
            Swaps := Swaps + 1;
            Gram_Schmidt (Basis, Dim, N, G);
            K := Natural'Max (K - 1, 1);
         else
            for J in reverse 0 .. K - 2 loop
               Q := Round_Mu (G.Mu (K, J));
               if Q /= 0 then
                  Sub_Row (Basis, Dim, K, J, Q);
                  Gram_Schmidt (Basis, Dim, N, G);
               end if;
            end loop;
            K := K + 1;
         end if;
      end loop;
   end Reduce;

   procedure Lll_Reduce
     (Basis : in out Integer_Array; Dim : Natural; Result : out Outcome)
   is
      Swaps : Natural;
   begin
      if Dim not in 1 .. Max_N then
         Result := Failed (Invalid ("dim", "must be in 1..=8"));
      elsif Basis'Length mod Dim /= 0
        or else Basis'Length / Dim not in 1 .. Max_N
      then
         Result :=
           Failed (Invalid ("basis", "length must be dim times 1..=8"));
      elsif (for some X of Basis => X < -Limit or else X > Limit) then
         Result := Failed (Invalid ("basis", "entry above 2^20"));
      else
         Reduce (Basis, Dim, Basis'Length / Dim, Swaps);
         Result := Done (Swaps);
      end if;
   exception
      when E : No_Value_Error =>
         Result := Raised (E);
      when Constraint_Error =>
         Result := Failed (Unavailable ("overflow"));
   end Lll_Reduce;

   --  a[d] -= q * a[s] with checked steps.
   procedure Sub_Mul
     (A : in out Integer_Array; D, S : Natural; Q : Integer_64);
   procedure Sub_Mul (A : in out Integer_Array; D, S : Natural; Q : Integer_64)
   is
   begin
      Wr (A, D, Mul_Add (Neg (Q), Rd (A, S), Rd (A, D)));
   end Sub_Mul;

   procedure Row_Sub
     (A : in out Integer_Array; Cols, D, S : Natural; Q : Integer_64);
   procedure Row_Sub
     (A : in out Integer_Array; Cols, D, S : Natural; Q : Integer_64) is
   begin
      for C in 0 .. Cols - 1 loop
         Sub_Mul (A, Ix (Cols, D, C), Ix (Cols, S, C), Q);
      end loop;
   end Row_Sub;

   procedure Col_Sub
     (A : in out Integer_Array; Cols, D, S : Natural; Q : Integer_64);
   procedure Col_Sub
     (A : in out Integer_Array; Cols, D, S : Natural; Q : Integer_64) is
   begin
      for R in 0 .. A'Length / Cols - 1 loop
         Sub_Mul (A, Ix (Cols, R, D), Ix (Cols, R, S), Q);
      end loop;
   end Col_Sub;

   procedure Swap_At (A : in out Integer_Array; I, J : Natural);
   procedure Swap_At (A : in out Integer_Array; I, J : Natural) is
      Tmp : constant Integer_64 := Rd (A, I);
   begin
      Wr (A, I, Rd (A, J));
      Wr (A, J, Tmp);
   end Swap_At;

   procedure Swap_Row_Pair (A : in out Integer_Array; Cols, I, J : Natural);
   procedure Swap_Row_Pair (A : in out Integer_Array; Cols, I, J : Natural) is
   begin
      for C in 0 .. Cols - 1 loop
         Swap_At (A, Ix (Cols, I, C), Ix (Cols, J, C));
      end loop;
   end Swap_Row_Pair;

   procedure Swap_Col_Pair (A : in out Integer_Array; Cols, I, J : Natural);
   procedure Swap_Col_Pair (A : in out Integer_Array; Cols, I, J : Natural) is
   begin
      for R in 0 .. A'Length / Cols - 1 loop
         Swap_At (A, Ix (Cols, R, I), Ix (Cols, R, J));
      end loop;
   end Swap_Col_Pair;

   procedure Neg_Row (A : in out Integer_Array; Cols, R : Natural);
   procedure Neg_Row (A : in out Integer_Array; Cols, R : Natural) is
   begin
      for C in 0 .. Cols - 1 loop
         Wr (A, Ix (Cols, R, C), Neg (Rd (A, Ix (Cols, R, C))));
      end loop;
   end Neg_Row;

   --  Rows of a checked matrix, or an error in Result.
   procedure Check_Matrix
     (A      : Integer_Array;
      Cols   : Natural;
      Rows   : out Natural;
      Result : out Outcome);
   procedure Check_Matrix
     (A      : Integer_Array;
      Cols   : Natural;
      Rows   : out Natural;
      Result : out Outcome) is
   begin
      Rows := 0;
      Result := Good;
      if Cols not in 1 .. Max_N then
         Result := Failed (Invalid ("cols", "must be in 1..=8"));
      elsif A'Length mod Cols /= 0 or else A'Length / Cols not in 1 .. Max_N
      then
         Result := Failed (Invalid ("a", "length must be cols times 1..=8"));
      elsif (for some X of A => X < -Limit or else X > Limit) then
         Result := Failed (Invalid ("a", "entry above 2^20"));
      else
         Rows := A'Length / Cols;
      end if;
   end Check_Matrix;

   --  Row of smallest nonzero |a(r,col)|, r in From..Rows-1; Rows if none.
   function Min_In_Col
     (A : Integer_Array; Cols, Rows, From, Col : Natural) return Natural;
   function Min_In_Col
     (A : Integer_Array; Cols, Rows, From, Col : Natural) return Natural
   is
      Best : Natural := Rows;
      Bv   : Integer_64 := 0;
      V    : Integer_64;
   begin
      for R in From .. Rows - 1 loop
         V := abs Rd (A, Ix (Cols, R, Col));
         if V /= 0 and then (Best = Rows or else V < Bv) then
            Best := R;
            Bv := V;
         end if;
      end loop;
      return Best;
   end Min_In_Col;

   procedure Hnf_Core
     (A : in out Integer_Array; Cols, Rows : Natural; Rank : out Natural);
   procedure Hnf_Core
     (A : in out Integer_Array; Cols, Rows : Natural; Rank : out Natural)
   is
      Row   : Natural := 0;
      P     : Natural;
      Pv, Q : Integer_64;
      Clean : Boolean;
   begin
      for Col in 0 .. Cols - 1 loop
         exit when Row >= Rows;
         loop
            P := Min_In_Col (A, Cols, Rows, Row, Col);
            exit when P = Rows;
            Swap_Row_Pair (A, Cols, Row, P);
            Pv := Rd (A, Ix (Cols, Row, Col));
            Clean := True;
            for R in Row + 1 .. Rows - 1 loop
               Q := Rd (A, Ix (Cols, R, Col)) / Pv;
               Row_Sub (A, Cols, R, Row, Q);
               Clean := Clean and Rd (A, Ix (Cols, R, Col)) = 0;
            end loop;
            if Clean then
               if Pv < 0 then
                  Neg_Row (A, Cols, Row);
               end if;
               Pv := abs Pv;
               for R in 0 .. Row - 1 loop
                  Q := Rd (A, Ix (Cols, R, Col));
                  declare
                     Negative_Remainder : constant Boolean := Q rem Pv < 0;
                  begin
                     Q := Q / Pv;
                     if Negative_Remainder then
                        Q := Q - 1;
                     end if;
                  end;
                  Row_Sub (A, Cols, R, Row, Q);
               end loop;
               Row := Row + 1;
               exit;
            end if;
         end loop;
      end loop;
      Rank := Row;
   end Hnf_Core;

   procedure Hermite_Normal_Form
     (A : in out Integer_Array; Cols : Natural; Result : out Outcome)
   is
      Rows, Rank : Natural;
   begin
      Check_Matrix (A, Cols, Rows, Result);
      if Result.Status = Success then
         Hnf_Core (A, Cols, Rows, Rank);
         Result := Done (Rank);
      end if;
   exception
      when E : No_Value_Error =>
         Result := Raised (E);
      when Constraint_Error =>
         Result := Failed (Unavailable ("overflow"));
   end Hermite_Normal_Form;

   --  Smallest nonzero |entry| of the block t.., t..; R = Rows if none.
   procedure Min_Block
     (A : Integer_Array; Cols, T : Natural; R, C : out Natural);
   procedure Min_Block
     (A : Integer_Array; Cols, T : Natural; R, C : out Natural)
   is
      Rows : constant Natural := A'Length / Cols;
      Bv   : Integer_64 := 0;
      V    : Integer_64;
   begin
      R := Rows;
      C := 0;
      for I in T .. Rows - 1 loop
         for J in T .. Cols - 1 loop
            V := abs Rd (A, Ix (Cols, I, J));
            if V /= 0 and then (R = Rows or else V < Bv) then
               R := I;
               C := J;
               Bv := V;
            end if;
         end loop;
      end loop;
   end Min_Block;

   --  Clear row t and column t against the pivot; True when both are clean.
   function Clear_Cross
     (A : in out Integer_Array; Cols, T : Natural) return Boolean;
   function Clear_Cross
     (A : in out Integer_Array; Cols, T : Natural) return Boolean
   is
      Pv    : constant Integer_64 := Rd (A, Ix (Cols, T, T));
      Clean : Boolean := True;
   begin
      for R in T + 1 .. A'Length / Cols - 1 loop
         Row_Sub (A, Cols, R, T, Rd (A, Ix (Cols, R, T)) / Pv);
         Clean := Clean and Rd (A, Ix (Cols, R, T)) = 0;
      end loop;
      for C in T + 1 .. Cols - 1 loop
         Col_Sub (A, Cols, C, T, Rd (A, Ix (Cols, T, C)) / Pv);
         Clean := Clean and Rd (A, Ix (Cols, T, C)) = 0;
      end loop;
      return Clean;
   end Clear_Cross;

   --  A row below t with an entry not divisible by the pivot; Rows if none.
   function Bad_Row (A : Integer_Array; Cols, T : Natural) return Natural;
   function Bad_Row (A : Integer_Array; Cols, T : Natural) return Natural is
      Pv : constant Integer_64 := Rd (A, Ix (Cols, T, T));
   begin
      for R in T + 1 .. A'Length / Cols - 1 loop
         for C in T + 1 .. Cols - 1 loop
            if Rd (A, Ix (Cols, R, C)) rem Pv /= 0 then
               return R;
            end if;
         end loop;
      end loop;
      return A'Length / Cols;
   end Bad_Row;

   procedure Smith_Core
     (A    : in out Integer_Array;
      Cols : Natural;
      Diag : in out Integer_Array;
      Rank : out Natural);
   procedure Smith_Core
     (A    : in out Integer_Array;
      Cols : Natural;
      Diag : in out Integer_Array;
      Rank : out Natural)
   is
      Rows      : constant Natural := A'Length / Cols;
      M         : constant Natural := Natural'Min (Rows, Cols);
      R, C, Bad : Natural;
   begin
      Rank := 0;
      for T in 0 .. M - 1 loop
         loop
            Min_Block (A, Cols, T, R, C);
            exit when R = Rows;
            Swap_Row_Pair (A, Cols, T, R);
            Swap_Col_Pair (A, Cols, T, C);
            if Clear_Cross (A, Cols, T) then
               Bad := Bad_Row (A, Cols, T);
               if Bad = Rows then
                  Rank := Rank + 1;
                  exit;
               end if;
               Row_Sub (A, Cols, T, Bad, 1);
            end if;
         end loop;
      end loop;
      for T in 0 .. M - 1 loop
         Wr (Diag, T, abs Rd (A, Ix (Cols, T, T)));
      end loop;
   end Smith_Core;

   procedure Smith_Normal_Form
     (A      : in out Integer_Array;
      Cols   : Natural;
      Diag   : in out Integer_Array;
      Result : out Outcome)
   is
      Rows, Rank : Natural;
   begin
      Check_Matrix (A, Cols, Rows, Result);
      if Result.Status = Failure then
         return;
      elsif Diag'Length < Natural'Min (Rows, Cols) then
         Result :=
           Failed
             (Invalid ("diag", "length must be at least min(rows, cols)"));
         return;
      end if;
      Smith_Core (A, Cols, Diag, Rank);
      Result := Done (Rank);
   exception
      when E : No_Value_Error =>
         Result := Raised (E);
      when Constraint_Error =>
         Result := Failed (Unavailable ("overflow"));
   end Smith_Normal_Form;

   procedure Check_System
     (A      : Integer_Array;
      Cols   : Natural;
      Rows   : out Natural;
      Result : out Outcome);
   procedure Check_System
     (A      : Integer_Array;
      Cols   : Natural;
      Rows   : out Natural;
      Result : out Outcome) is
   begin
      Rows := 0;
      Result := Good;
      if Cols = 0 then
         Result := Failed (Invalid ("cols", "must be positive"));
         return;
      end if;
      Rows := A'Length / Cols;
      if A'Length mod Cols /= 0
        or else Rows = 0
        or else Cols >= Max_N
        or else Rows > Max_N - Cols
      then
         Result :=
           Failed (Invalid ("a", "requires rows >= 1 and rows + cols <= 8"));
      elsif (for some X of A => X < -Limit or else X > Limit) then
         Result := Failed (Invalid ("a", "entry above 2^20"));
      end if;
   end Check_System;

   --  Hermite form of [A^T | I]; the rank counts rows with a nonzero entry
   --  in the first Rows columns.
   procedure System_Form
     (A    : Integer_Array;
      Cols : Natural;
      Rows : Natural;
      M    : out Work_Array;
      Rank : out Natural);
   procedure System_Form
     (A    : Integer_Array;
      Cols : Natural;
      Rows : Natural;
      M    : out Work_Array;
      Rank : out Natural)
   is
      Width : constant Natural := Rows + Cols;
      Dummy : Natural;
   begin
      M := [others => 0];
      for I in 0 .. Cols - 1 loop
         for R in 0 .. Rows - 1 loop
            M (Ix (Width, I, R)) := Rd (A, R * Cols + I);
         end loop;
         M (Ix (Width, I, Rows + I)) := 1;
      end loop;
      Hnf_Core (M (0 .. Cols * Width - 1), Width, Cols, Dummy);
      Rank := 0;
      for I in 0 .. Cols - 1 loop
         if (for some R in 0 .. Rows - 1 => M (Ix (Width, I, R)) /= 0) then
            Rank := Rank + 1;
         end if;
      end loop;
   end System_Form;

   procedure Integer_Kernel
     (A      : Integer_Array;
      Cols   : Natural;
      Kernel : in out Integer_Array;
      Result : out Outcome)
   is
      Rows, Rank : Natural;
      M          : Work_Array;
   begin
      Check_System (A, Cols, Rows, Result);
      if Result.Status = Failure then
         return;
      elsif Kernel'Length < Cols * Cols then
         Result :=
           Failed (Invalid ("kernel", "length must be at least cols squared"));
         return;
      end if;
      System_Form (A, Cols, Rows, M, Rank);
      Kernel := [others => 0];
      for R in Rank .. Cols - 1 loop
         for C in 0 .. Cols - 1 loop
            Wr
              (Kernel,
               (R - Rank) * Cols + C,
               M (Ix (Rows + Cols, R, Rows + C)));
         end loop;
      end loop;
      Result := Done (Cols - Rank);
   exception
      when E : No_Value_Error =>
         Result := Raised (E);
      when Constraint_Error =>
         Result := Failed (Unavailable ("overflow"));
   end Integer_Kernel;

   --  z U, with z solved row by row against the Hermite pivots.
   procedure Substitute
     (M    : Work_Array;
      Cols : Natural;
      Rows : Natural;
      Rank : Natural;
      B    : Integer_Array;
      X    : in out Integer_Array);
   procedure Substitute
     (M    : Work_Array;
      Cols : Natural;
      Rows : Natural;
      Rank : Natural;
      B    : Integer_Array;
      X    : in out Integer_Array)
   is
      Width    : constant Natural := Rows + Cols;
      Z        : Small_Array := [others => 0];
      J        : Natural;
      Pivot    : Integer_64;
      Residual : Integer_64;
      Value    : Integer_64;
   begin
      for I in 0 .. Rank - 1 loop
         J := Width;
         for T in reverse 0 .. Width - 1 loop
            if M (Ix (Width, I, T)) /= 0 then
               J := T;
            end if;
         end loop;
         if J = Width then
            Fail ("pivot");
         elsif J >= Rows then
            Fail ("index");
         end if;
         Pivot := M (Ix (Width, I, J));
         Residual := Rd (B, J);
         for L in 0 .. I - 1 loop
            Residual := Residual - Mul_Add (Z (L), M (Ix (Width, L, J)), 0);
         end loop;
         if Residual rem Pivot /= 0 then
            Fail ("no integer solution");
         end if;
         Z (I) := Residual / Pivot;
      end loop;
      for T in 0 .. Width - 1 loop
         Value := 0;
         for I in 0 .. Rank - 1 loop
            Value := Mul_Add (Z (I), M (Ix (Width, I, T)), Value);
         end loop;
         if T < Rows then
            if Value /= Rd (B, T) then
               Fail ("no integer solution");
            end if;
         else
            Wr (X, T - Rows, Value);
         end if;
      end loop;
      for T in Cols .. X'Length - 1 loop
         Wr (X, T, 0);
      end loop;
   end Substitute;

   procedure Solve_Integer
     (A      : Integer_Array;
      Cols   : Natural;
      B      : Integer_Array;
      X      : in out Integer_Array;
      Result : out Outcome)
   is
      Rows, Rank : Natural;
      M          : Work_Array;
   begin
      Check_System (A, Cols, Rows, Result);
      if Result.Status = Failure then
         return;
      elsif B'Length /= Rows
        or else (for some V of B => V < -Limit or else V > Limit)
      then
         Result := Failed (Invalid ("b", "wrong length or entry above 2^20"));
         return;
      elsif X'Length < Cols then
         Result := Failed (Invalid ("x", "length must be at least cols"));
         return;
      end if;
      System_Form (A, Cols, Rows, M, Rank);
      Substitute (M, Cols, Rows, Rank, B, X);
      Result := Good;
   exception
      when E : No_Value_Error =>
         Result := Raised (E);
      when Constraint_Error =>
         Result := Failed (Unavailable ("overflow"));
   end Solve_Integer;
end Ricemath_Expmath.Lll;
