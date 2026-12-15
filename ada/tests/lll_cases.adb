with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Expmath.Lll;

package body Lll_Cases
  with SPARK_Mode => Off
is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Expmath;
   package Rd renames Fixture_Reader;
   package Rp renames Fixture_Replay;
   package L renames Ricemath_Expmath.Lll;
   use type L.Integer_Array;
   subtype Ints is L.Integer_Array;
   subtype I64 is Long_Long_Integer;

   function Kind_Text (R : L.Outcome) return String
   is (if R.Kind = No_Value
       then "NoValue"
       else "InvalidInput:" & R.Fault.Name);

   --  One fixture row: args = dim, b_0 ...; result [swaps, basis ...].
   procedure Row (Item : Rd.Row);
   procedure Row (Item : Rd.Row) is
      Txt  : constant String := Rd.Field (Item, 3);
      Idx  : constant Natural := Natural'Value (Rd.Field (Item, 4));
      Args : constant Rd.Row := Rd.Split (Txt, ',');
      A    : constant Ints :=
        [for J in 1 .. Natural (Args.Length) =>
           I64'Value (Rd.Field (Args, J))];
      B    : Ints := A (A'First + 1 .. A'Last);
      R    : L.Outcome;
      Got  : Rp.Output := (True, 0);
   begin
      L.Lll_Reduce (B, Natural (A (A'First)), R);
      if R.Status = Success then
         Got :=
           (True,
            (if Idx = 0 then I64 (R.Value) else B (B'First + Idx - 1)));
      end if;
      Assert
        ((if R.Status = Success
          then
            Rd.Field (Item, 5) = "-"
            and then Rp.Check_Value (Got, Item, 0.0)
          else Kind_Text (R) = Rd.Field (Item, 5)),
         "lll_reduce " & Rd.Field (Item, 2) & " " & Rd.Field (Item, 4));
   end Row;

   procedure Replay (Path : String);
   procedure Replay (Path : String) is
      Data    : Rd.Table;
      Message : Unbounded_String;
      Count   : Natural := 0;
      Errors  : Natural := 0;
   begin
      Rd.Read (Path, Data, Message);
      Assert (Length (Message) = 0, To_String (Message));
      for Item of Data.Rows loop
         if Rd.Field (Item, 1) = "lll_reduce" then
            Row (Item);
            Count := Count + 1;
            if Rd.Field (Item, 5) /= "-" then
               Errors := Errors + 1;
            end if;
         end if;
      end loop;
      Assert (Count = 212 and Errors = 8, "row counts of " & Path);
   end Replay;

   procedure Replay_Double (Test : in out Fixture) is
      pragma Unreferenced (Test);
   begin
      Replay ("tests/fixtures/cases.tsv");
   end Replay_Double;

   procedure Replay_Single (Test : in out Fixture) is
      pragma Unreferenced (Test);
   begin
      Replay ("tests/fixtures/cases_f32.tsv");
   end Replay_Single;

   --  Gram-Schmidt of the Rust test: mu(i,j) and B(j), in Long_Float.
   type Vec is array (0 .. 7) of Long_Float;
   type Vecs is array (0 .. 7) of Vec;

   procedure Gs
     (B : Ints; Dim : Natural; Mu : out Vecs; Bb : out Vec; N : Natural);
   procedure Gs
     (B : Ints; Dim : Natural; Mu : out Vecs; Bb : out Vec; N : Natural)
   is
      Vs   : Vecs := [others => [others => 0.0]];
      V    : Vec;
      Dot  : Long_Float;
      Base : Natural;
   begin
      Mu := [others => [others => 0.0]];
      Bb := [others => 0.0];
      for I in 0 .. N - 1 loop
         Base := B'First + I * Dim;
         V := [others => 0.0];
         for T in 0 .. Dim - 1 loop
            V (T) := Long_Float (B (Base + T));
         end loop;
         for J in 0 .. I - 1 loop
            Dot := 0.0;
            for T in 0 .. Dim - 1 loop
               Dot := Dot + Long_Float (B (Base + T)) * Vs (J) (T);
            end loop;
            Mu (I) (J) := Dot / Bb (J);
            for T in V'Range loop
               V (T) := V (T) - Mu (I) (J) * Vs (J) (T);
            end loop;
         end loop;
         Vs (I) := V;
         for T in V'Range loop
            Bb (I) := Bb (I) + V (T) * V (T);
         end loop;
      end loop;
   end Gs;

   function Abs_Det (B : Ints; Dim : Natural) return I64;
   function Abs_Det (B : Ints; Dim : Natural) return I64 is
      F : constant Natural := B'First;
      D : constant I64 :=
        (if Dim = 2
         then B (F) * B (F + 3) - B (F + 1) * B (F + 2)
         else
           B (F) * (B (F + 4) * B (F + 8) - B (F + 5) * B (F + 7))
           - B (F + 1) * (B (F + 3) * B (F + 8) - B (F + 5) * B (F + 6))
           + B (F + 2) * (B (F + 3) * B (F + 7) - B (F + 4) * B (F + 6)));
   begin
      return abs D;
   end Abs_Det;

   procedure Check_Reduced (B : in out Ints; Dim : Natural);
   procedure Check_Reduced (B : in out Ints; Dim : Natural) is
      D0 : constant I64 := Abs_Det (B, Dim);
      N  : constant Natural := B'Length / Dim;
      Mu : Vecs;
      Bb : Vec;
      R  : L.Outcome;
      M  : Long_Float;
   begin
      L.Lll_Reduce (B, Dim, R);
      Assert (R.Status = Success, "reduce");
      Gs (B, Dim, Mu, Bb, N);
      for K in 1 .. N - 1 loop
         for J in 0 .. K - 1 loop
            Assert (abs Mu (K) (J) <= 0.5 + 1.0E-9, "size reduced");
         end loop;
         M := Mu (K) (K - 1);
         Assert (Bb (K) >= (0.75 - M * M) * Bb (K - 1), "Lovasz");
      end loop;
      Assert (Abs_Det (B, Dim) = D0, "determinant");
   end Check_Reduced;

   procedure Reduced_And_Det (Test : in out Fixture) is
      pragma Unreferenced (Test);
      A : Ints := [1, 1, 1, -1, 0, 2, 3, 5, 7];
      B : Ints := [201, 37, 1648, 297];
   begin
      Check_Reduced (A, 3);
      Check_Reduced (B, 2);
   end Reduced_And_Det;

   procedure Identity_Idempotent (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Id   : Ints (0 .. 15) := [others => 0];
      Copy : Ints (0 .. 15);
      B    : Ints := [201, 37, 1648, 297];
      Once : Ints (1 .. 4);
      R    : L.Outcome;
   begin
      for I in 0 .. 3 loop
         Id (I * 5) := 1;
      end loop;
      Copy := Id;
      L.Lll_Reduce (Id, 4, R);
      Assert (R.Status = Success and then R.Value = 0, "identity swaps");
      Assert (Id = Copy, "identity unchanged");
      L.Lll_Reduce (B, 2, R);
      Once := B;
      L.Lll_Reduce (B, 2, R);
      Assert (R.Status = Success and then R.Value = 0, "idempotent swaps");
      Assert (B = Once, "idempotent basis");
   end Identity_Idempotent;

   procedure Errors (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Dep  : Ints := [1, 2, 2, 4];
      Two  : Ints := [1, 2];
      Big  : Ints := [2**20 + 1, 0];
      Huge : Ints := [2**20, 2**20, 1, 2**20 - 1];
      R    : L.Outcome;
   begin
      L.Lll_Reduce (Dep, 2, R);
      Assert (R.Status = Failure and then R.Kind = No_Value, "dependent");
      L.Lll_Reduce (Two, 0, R);
      Assert (Kind_Text (R) = "InvalidInput:dim", "dim");
      L.Lll_Reduce (Big, 2, R);
      Assert (Kind_Text (R) = "InvalidInput:basis", "entry");
      L.Lll_Reduce (Huge, 2, R);
      Assert (R.Status = Success, "large entries reduce");
   end Errors;

   procedure Forms (Test : in out Fixture) is
      pragma Unreferenced (Test);
      H    : Ints := [2, 4, 4, -6];
      S    : Ints := [2, 4, 4, -6];
      D    : Ints (1 .. 2) := [0, 0];
      K    : Ints (1 .. 4) := [others => 7];
      X    : Ints (1 .. 2) := [0, 0];
      Bad  : Ints (1 .. 1) := [0];
      R    : L.Outcome;
   begin
      L.Hermite_Normal_Form (H, 2, R);
      Assert (R.Status = Success and then R.Value = 2, "hnf rank");
      Assert (H = [2, 4, 0, 14], "hnf");
      L.Smith_Normal_Form (S, 2, D, R);
      Assert (R.Status = Success and then R.Value = 2, "snf rank");
      Assert (D = [2, 14], "snf");
      L.Smith_Normal_Form (S, 2, Bad, R);
      Assert (Kind_Text (R) = "InvalidInput:diag", "short diag");
      L.Hermite_Normal_Form (H, 9, R);
      Assert (Kind_Text (R) = "InvalidInput:cols", "hnf cols");
      L.Integer_Kernel ([2, 3], 2, K, R);
      Assert (R.Status = Success and then R.Value = 1, "kernel dim");
      Assert (2 * K (1) + 3 * K (2) = 0, "kernel vector");
      Assert (K (3) = 0 and K (4) = 0, "kernel tail");
      L.Solve_Integer ([2, 3], 2, [1], X, R);
      Assert (R.Status = Success, "solve");
      Assert (2 * X (1) + 3 * X (2) = 1, "solution");
      L.Solve_Integer ([2, 4], 2, [1], X, R);
      Assert (R.Kind = No_Value and R.Status = Failure, "no solution");
      L.Solve_Integer ([2, 3], 0, [1], X, R);
      Assert (Kind_Text (R) = "InvalidInput:cols", "solve cols");
   end Forms;
end Lll_Cases;
