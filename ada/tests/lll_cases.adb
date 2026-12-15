with Ada.Strings.Unbounded;
with Interfaces;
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
           (True, (if Idx = 0 then I64 (R.Value) else B (B'First + Idx - 1)));
      end if;
      Assert
        ((if R.Status = Success
          then
            Rd.Field (Item, 5) = "-" and then Rp.Check_Value (Got, Item, 0.0)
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
           B (F)
           * (B (F + 4) * B (F + 8) - B (F + 5) * B (F + 7))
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

   function Parse_Ints (Text : String) return Ints;
   function Parse_Ints (Text : String) return Ints is
      Fields : constant Rd.Row := Rd.Split (Text, ',');
   begin
      if Text = "-" or else Text = "" then
         return [];
      end if;
      return
        [for J in 1 .. Natural (Fields.Length) =>
           I64'Value (Rd.Field (Fields, J))];
   end Parse_Ints;

   --  Given a successful kernel row, then residuals, row permutation,
   --  translations and a constructed solution agree (tests/kernel.rs).
   procedure Kernel_Properties (A : Ints; Cols, D : Natural; K : Ints);
   procedure Kernel_Properties (A : Ints; Cols, D : Natural; K : Ints) is
      Rows  : constant Natural := A'Length / Cols;
      Rev   : Ints (A'Range);
      Other : Ints (K'Range) := [others => 99];
      B     : Ints (0 .. Rows - 1) := [others => 0];
      X     : Ints (0 .. Cols + 1) := [others => 99];
      R     : L.Outcome;
      Sum   : I64;
   begin
      for I in 0 .. Rows - 1 loop
         for J in 0 .. Cols - 1 loop
            Rev (Rev'First + I * Cols + J) :=
              A (A'First + (Rows - I - 1) * Cols + J);
            B (I) := B (I) + A (A'First + I * Cols + J) * (I64 (J) - 2);
         end loop;
         for V in 0 .. D - 1 loop
            Sum := 0;
            for J in 0 .. Cols - 1 loop
               Sum :=
                 Sum + A (A'First + I * Cols + J) * K (K'First + V * Cols + J);
            end loop;
            Assert (Sum = 0, "kernel residual");
         end loop;
      end loop;
      Assert
        ((for all I in D * Cols .. K'Length - 1 => K (K'First + I) = 0),
         "kernel tail");
      L.Integer_Kernel (Rev, Cols, Other, R);
      Assert
        (R.Status = Success and then R.Value = D and then Other = K,
         "kernel row permutation");
      if (for some V of B => abs V > 2**20) then
         return;
      end if;
      L.Solve_Integer (A, Cols, B, X, R);
      Assert (R.Status = Success, "constructed solution");
      Assert (X (Cols) = 0 and X (Cols + 1) = 0, "solution tail");
      for V in 0 .. D loop
         for I in 0 .. Rows - 1 loop
            Sum := 0;
            for J in 0 .. Cols - 1 loop
               Sum :=
                 Sum
                 + A (A'First + I * Cols + J)
                   * (X (J)
                      + (if V = D then 0 else K (K'First + V * Cols + J)));
            end loop;
            Assert (Sum = B (I), "solution and kernel translations");
         end loop;
      end loop;
   end Kernel_Properties;

   --  Replay the five-column exact-integer files used by the Rust tests.
   procedure Exact_Row (Item : Rd.Row);
   procedure Exact_Row (Item : Rd.Row) is
      Name       : constant String := Rd.Field (Item, 1);
      Label_Text : constant String := Name & " " & Rd.Field (Item, 2);
      Args       : constant Ints := Parse_Ints (Rd.Field (Item, 3));
      Expected   : constant Ints := Parse_Ints (Rd.Field (Item, 5));
      --  Ada counts use Natural. An oversized Rust usize is represented
      --  by the largest Ada count, which follows the same shape error path.
      Cols       : constant Natural :=
        Natural (I64'Min (Args (1), I64 (Natural'Last)));
      System     : constant Boolean :=
        Name = "integer_kernel" or Name = "solve_integer";
      Start      : constant Natural := (if System then 4 else 2);
      Last       : constant Natural :=
        (if System
         then Natural'Min (3 + Natural (Args (2)) * Cols, Args'Last)
         else Args'Last);
      A          : Ints := Args (Start .. Last);
      Rows       : constant Natural :=
        (if Cols = 0 then 0 else A'Length / Cols);
      Len        : constant Natural :=
        (if System
         then Natural (Args (3))
         else
           Natural'Min (Rows, Cols)
           - (if Rd.Field (Item, 2) = "diag_short" then 1 else 0));
      Out_Data   : Ints (1 .. Len) := [others => 99];
      R          : L.Outcome;
      Offset     : constant Natural :=
        (if Name = "solve_integer" then 0 else 1);
   begin
      if Name = "hermite_normal_form" then
         L.Hermite_Normal_Form (A, Cols, R);
      elsif Name = "smith_normal_form" then
         L.Smith_Normal_Form (A, Cols, Out_Data, R);
      elsif Name = "integer_kernel" then
         L.Integer_Kernel (A, Cols, Out_Data, R);
      else
         L.Solve_Integer (A, Cols, Args (Last + 1 .. Args'Last), Out_Data, R);
      end if;
      if R.Status = Failure then
         Assert
           ((if R.Kind = No_Value
             then "no_value"
             else "invalid:" & R.Fault.Name)
            = Rd.Field (Item, 4),
            Label_Text);
         return;
      end if;
      Assert (Rd.Field (Item, 4) = "-", Label_Text & " expected error");
      if Offset = 1 then
         Assert (I64 (R.Value) = Expected (1), Label_Text & " count");
      end if;
      Assert
        ((if Name = "hermite_normal_form" then A else Out_Data)
         = Expected (Expected'First + Offset .. Expected'Last),
         Label_Text);
      if Name = "integer_kernel" then
         Kernel_Properties (A, Cols, R.Value, Out_Data);
      end if;
   end Exact_Row;

   procedure Exact_Replay (Path : String; Minimum : Natural);
   procedure Exact_Replay (Path : String; Minimum : Natural) is
      Data    : Rd.Table;
      Message : Unbounded_String;
   begin
      Rd.Read (Path, Data, Message);
      Assert (Length (Message) = 0, To_String (Message));
      Assert (Natural (Data.Rows.Length) >= Minimum, "exact row count");
      for Item of Data.Rows loop
         Exact_Row (Item);
      end loop;
   end Exact_Replay;

   procedure Matrix_Replay (Test : in out Fixture) is
      pragma Unreferenced (Test);
   begin
      Exact_Replay ("tests/data/normal_forms.tsv", 80);
      Exact_Replay ("tests/data/kernel.tsv", 50);
   end Matrix_Replay;

   --  Given extreme inputs, when validated, then input errors precede
   --  output checks and no arithmetic exception changes the error kind.
   procedure Validation (Test : in out Fixture) is
      pragma Unreferenced (Test);
      A        : Ints := [I64'First];
      Out_Data : Ints (1 .. 1) := [99];
      R        : L.Outcome;
   begin
      L.Lll_Reduce (A, 1, R);
      Assert (Kind_Text (R) = "InvalidInput:basis", "minimum i64 basis");
      L.Hermite_Normal_Form (A, 1, R);
      Assert (Kind_Text (R) = "InvalidInput:a", "minimum i64 matrix");
      L.Smith_Normal_Form (A, 1, Out_Data, R);
      Assert (Kind_Text (R) = "InvalidInput:a", "minimum i64 Smith input");
      L.Integer_Kernel (A, 1, Out_Data, R);
      Assert (Kind_Text (R) = "InvalidInput:a", "minimum i64 kernel input");
      L.Solve_Integer ([1], 1, A, Out_Data, R);
      Assert (Kind_Text (R) = "InvalidInput:b", "minimum i64 rhs");
      Assert (Out_Data = [99], "invalid inputs preserve output");
   end Validation;

   --  Fraction-free elimination independently computes the determinant
   --  of the small matrices in tests/normal_forms.rs.
   function Determinant (A : Ints; N : Positive) return I64;
   function Determinant (A : Ints; N : Positive) return I64 is
      M     : Ints := A;
      Prev  : I64 := 1;
      Sign  : I64 := 1;
      Pivot : Natural;
      Temp  : I64;
   begin
      for I in 0 .. N - 2 loop
         if M (M'First + I * N + I) = 0 then
            Pivot := N;
            for J in reverse I + 1 .. N - 1 loop
               if M (M'First + J * N + I) /= 0 then
                  Pivot := J;
               end if;
            end loop;
            if Pivot = N then
               return 0;
            end if;
            for J in 0 .. N - 1 loop
               Temp := M (M'First + I * N + J);
               M (M'First + I * N + J) := M (M'First + Pivot * N + J);
               M (M'First + Pivot * N + J) := Temp;
            end loop;
            Sign := -Sign;
         end if;
         for R in I + 1 .. N - 1 loop
            for C in I + 1 .. N - 1 loop
               M (M'First + R * N + C) :=
                 (M (M'First + R * N + C)
                  * M (M'First + I * N + I)
                  - M (M'First + R * N + I) * M (M'First + I * N + C))
                 / Prev;
            end loop;
         end loop;
         Prev := M (M'First + I * N + I);
      end loop;
      return abs (Sign * M (M'Last));
   end Determinant;

   procedure Fill (A : out Ints; State : in out Interfaces.Unsigned_64);
   procedure Fill (A : out Ints; State : in out Interfaces.Unsigned_64) is
      use type Interfaces.Unsigned_64;
   begin
      for V of A loop
         State :=
           State * 6_364_136_223_846_793_005 + 1_442_695_040_888_963_407;
         V := I64 ((State / 2**33) mod 13) - 6;
      end loop;
   end Fill;

   procedure Square_Properties (Test : in out Fixture) is
      pragma Unreferenced (Test);
      State                     : Interfaces.Unsigned_64 := 7;
      Seen                      : Natural := 0;
      R                         : L.Outcome;
      Product_H, Product_D, Det : I64;
   begin
      for N in 2 .. 5 loop
         for Trial in 1 .. 12 loop
            declare
               A, H : Ints (0 .. N * N - 1);
               D    : Ints (0 .. N - 1) := [others => 0];
            begin
               Fill (A, State);
               Det := Determinant (A, N);
               if Det /= 0 then
                  Seen := Seen + 1;
                  H := A;
                  L.Hermite_Normal_Form (H, N, R);
                  Assert (R.Status = Success and then R.Value = N, "H rank");
                  L.Smith_Normal_Form (A, N, D, R);
                  Assert (R.Status = Success and then R.Value = N, "S rank");
                  Product_H := 1;
                  Product_D := 1;
                  for I in 0 .. N - 1 loop
                     Assert (H (I * N + I) > 0 and D (I) > 0, "positive");
                     Product_H := Product_H * H (I * N + I);
                     Product_D := Product_D * D (I);
                     if I > 0 then
                        Assert (D (I) mod D (I - 1) = 0, "divisibility");
                     end if;
                  end loop;
                  Assert (Product_H = Det and Product_D = Det, "determinants");
               end if;
            end;
         end loop;
      end loop;
      Assert (Seen >= 20, "nonsingular cases");
   end Square_Properties;

   procedure Hermite_Properties (Test : in out Fixture) is
      pragma Unreferenced (Test);
      State : Interfaces.Unsigned_64 := 99;
      type Shape is record
         Rows, Cols : Positive;
      end record;
      type Shapes is array (Positive range <>) of Shape;
      Cases : constant Shapes := [(3, 3), (4, 3), (2, 5), (5, 4)];
      R     : L.Outcome;
      Rank  : Natural;
   begin
      for S of Cases loop
         for Trial in 1 .. 10 loop
            declare
               H, H2, P : Ints (0 .. S.Rows * S.Cols - 1);
            begin
               Fill (H, State);
               for I in 0 .. S.Rows - 1 loop
                  for J in 0 .. S.Cols - 1 loop
                     P (I * S.Cols + J) :=
                       H (((2 * S.Rows - I - 2) mod S.Rows) * S.Cols + J);
                  end loop;
               end loop;
               L.Hermite_Normal_Form (H, S.Cols, R);
               Assert (R.Status = Success, "first Hermite form");
               Rank := R.Value;
               H2 := H;
               L.Hermite_Normal_Form (H2, S.Cols, R);
               Assert
                 (R.Status = Success and then R.Value = Rank and then H2 = H,
                  "Hermite idempotence");
               L.Hermite_Normal_Form (P, S.Cols, R);
               Assert
                 (R.Status = Success and then R.Value = Rank and then P = H,
                  "Hermite row permutation");
            end;
         end loop;
      end loop;
   end Hermite_Properties;

   --  Sign and shape regressions from the Rust mutation tests.
   procedure Boundaries (Test : in out Fixture) is
      pragma Unreferenced (Test);
      R     : L.Outcome;
      A     : Ints := [-2, 1, 0, 1];
      Z     : Ints := [0, -5, 0, 0];
      K     : Ints (0 .. 48) := [others => 99];
      Short : Ints (0 .. 7) := [others => 99];
      D     : Ints := [0];
   begin
      L.Hermite_Normal_Form (A, 2, R);
      Assert
        (R.Status = Success and then R.Value = 2 and then A = [2, 0, 0, 1],
         "negative pivot");
      L.Hermite_Normal_Form (Z, 2, R);
      Assert
        (R.Status = Success and then R.Value = 1 and then Z = [0, 5, 0, 0],
         "zero column");
      Z := [others => 0];
      L.Hermite_Normal_Form (Z, 2, R);
      Assert
        (R.Status = Success and then R.Value = 0 and then Z = [0, 0, 0, 0],
         "zero matrix");
      for V of Ints'[-1, 1, -3, 3] loop
         declare
            Scalar : Ints := [V];
         begin
            L.Hermite_Normal_Form (Scalar, 1, R);
            Assert
              (R.Status = Success
               and then R.Value = 1
               and then Scalar = [abs V],
               "single pivot sign");
         end;
      end loop;
      A (A'First) := -3;
      L.Smith_Normal_Form (A (A'First .. A'First), 1, D, R);
      Assert
        (R.Status = Success and then R.Value = 1 and then D = [3],
         "Smith negative entry");
      L.Integer_Kernel ([0, 0, 0, 0, 0, 0, 0], 7, K, R);
      Assert (R.Status = Success and then R.Value = 7, "maximum kernel");
      for I in 0 .. 6 loop
         for J in 0 .. 6 loop
            Assert
              (K (I * 7 + J) = (if I = J then 1 else 0), "identity kernel");
         end loop;
      end loop;
      L.Integer_Kernel ([0, 0, 0], 3, Short, R);
      Assert
        (Kind_Text (R) = "InvalidInput:kernel"
         and then Short = [99, 99, 99, 99, 99, 99, 99, 99],
         "short output");
      L.Integer_Kernel ([0, 0, 0, 0, 0, 0, 0, 0], 8, K, R);
      Assert (Kind_Text (R) = "InvalidInput:a", "shape bound");
   end Boundaries;

   procedure Forms (Test : in out Fixture) is
      pragma Unreferenced (Test);
      H   : Ints := [2, 4, 4, -6];
      S   : Ints := [2, 4, 4, -6];
      D   : Ints (1 .. 2) := [0, 0];
      K   : Ints (1 .. 4) := [others => 7];
      X   : Ints (1 .. 2) := [0, 0];
      Bad : Ints (1 .. 1) := [0];
      R   : L.Outcome;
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
