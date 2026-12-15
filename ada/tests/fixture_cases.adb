with Ada.Characters.Latin_1;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Expmath.Floats;

package body Fixture_Cases is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   package Rd renames Fixture_Reader;
   package Rp renames Fixture_Replay;
   package FD is new Ricemath_Expmath.Floats (Long_Float);
   Tab : constant Character := Ada.Characters.Latin_1.HT;
   LF  : constant Character := Ada.Characters.Latin_1.LF;

   --  Rows of data in each file, the same as the Go reader gives.
   Rows_F64 : constant := 1_235;
   Rows_F32 : constant := 1_103;

   procedure Check_File (Path : String; Rows : Natural);
   procedure Check_File (Path : String; Rows : Natural) is
      Data  : Rd.Table;
      Error : Unbounded_String;
   begin
      Rd.Read (Path, Data, Error);
      Assert (Length (Error) = 0, To_String (Error));
      Assert (Natural (Data.Columns.Length) = 9, "nine columns");
      Assert (Natural (Data.Rows.Length) = Rows, Path & " row count");
      Assert (Rd.Field (Data.Columns, 1) = "function", "first column");
   end Check_File;

   --  Given each fixture file, when read, then the Go row count results.
   procedure Row_Counts (Test : in out Fixture) is
      pragma Unreferenced (Test);
   begin
      Check_File ("tests/fixtures/cases.tsv", Rows_F64);
      Check_File ("tests/fixtures/cases_f32.tsv", Rows_F32);
   end Row_Counts;

   --  Given a row with a wrong width, when parsed, then the line is named.
   procedure Bad_Row (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Data  : Rd.Table;
      Error : Unbounded_String;
   begin
      Rd.Parse
        ("# note" & LF & "a" & Tab & "b" & LF & "1" & Tab & "2" & LF
         & "3" & LF,
         Data,
         Error);
      Assert
        (To_String (Error) = "fixture line 4: got 1 fields, want 2",
         "line named: " & To_String (Error));
      Rd.Parse ("# only comment" & LF, Data, Error);
      Assert (To_String (Error) = "fixture has no header", "no header");
   end Bad_Row;

   --  Given number texts, when parsed, then dash, NaN and infinity work.
   procedure Numbers (Test : in out Fixture) is
      pragma Unreferenced (Test);
      V              : Long_Float;
      Present, Valid : Boolean;
   begin
      Rd.Parse_Float ("-", V, Present, Valid);
      Assert (not Present and Valid, "dash is missing");
      Rd.Parse_Float ("NaN", V, Present, Valid);
      Assert (Present and Valid and FD.Is_Nan (V), "nan");
      Rd.Parse_Float ("-inf", V, Present, Valid);
      Assert (Valid and then V < 0.0 and then not FD.Is_Finite (V), "-inf");
      Rd.Parse_Float ("27", V, Present, Valid);
      Assert (Valid and then V = 27.0, "integer text");
      Rd.Parse_Float ("1.5e3", V, Present, Valid);
      Assert (Valid and then V = 1500.0, "exponent");
      Rd.Parse_Float ("abc", V, Present, Valid);
      Assert (not Valid, "bad number");
   end Numbers;

   --  Given rows, when compared, then the tolerance of the row decides.
   procedure Replay_Rules (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Data    : Rd.Table;
      Error   : Unbounded_String;
      Eps     : constant Long_Float := 2.0**(-52);
      Text    : constant String :=
        "function" & Tab & "case" & Tab & "args" & Tab & "index" & Tab
        & "error" & Tab & "o" & Tab & "scale" & Tab & "k" & Tab & "x" & LF
        & "f" & Tab & "c" & Tab & "-" & Tab & "0" & Tab & "-" & Tab & "7"
        & Tab & "0" & Tab & "0" & Tab & "-" & LF
        & "f" & Tab & "c" & Tab & "-" & Tab & "0" & Tab & "-" & Tab & "2.0"
        & Tab & "1.0" & Tab & "16" & Tab & "-" & LF;
   begin
      Rd.Parse (Text, Data, Error);
      Assert (Rp.Count (Data, "f") = 2, "count");
      Assert
        (Rp.Check_Value ((True, 7), Data.Rows (1), Eps),
         "integer equal");
      Assert
        (not Rp.Check_Value ((True, 8), Data.Rows (1), Eps),
         "integer differs");
      Assert
        (Rp.Check_Value
           ((False, 2.0 + 8.0 * Eps), Data.Rows (2), Eps),
         "inside tolerance");
      Assert
        (not Rp.Check_Value
               ((False, 2.0 + 64.0 * Eps), Data.Rows (2), Eps),
         "outside tolerance");
   end Replay_Rules;

   --  Given test values, when helpers run, then identities hold.
   procedure Helpers_Double (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Tol : constant Long_Float := 64.0 * Long_Float'Model_Epsilon;
      N   : Long_Long_Integer;
      Ok  : Boolean;
      function Close (A, B : Long_Float) return Boolean
      is (abs (A - B) <= Tol * (1.0 + abs (B)));
   begin
      Assert (Close (FD.Exp (FD.Ln (3.5)), 3.5), "exp ln");
      Assert (Close (FD.Sqrt (2.0) * FD.Sqrt (2.0), 2.0), "sqrt");
      Assert (FD.Is_Nan (FD.Ln (-1.0)), "ln negative is NaN");
      Assert (not FD.Is_Finite (FD.Ln (0.0)), "ln zero");
      Assert (FD.Floor (-1.5) = -2.0 and then FD.Round (2.5) = 3.0, "floor");
      Assert (FD.Copy_Sign (2.0, -0.0) = -2.0, "copysign");
      FD.Round_To_I64 (-2.5, N, Ok);
      Assert (Ok and then N = -3, "round to i64");
      FD.Round_To_I64 (1.0E30, N, Ok);
      Assert (not Ok, "i64 out of range");
   end Helpers_Double;
end Fixture_Cases;
