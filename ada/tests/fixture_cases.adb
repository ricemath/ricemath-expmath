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

   Rows_F64 : constant := 1_235;
   Rows_F32 : constant := 1_103;

   procedure Check_File (Path : String; Rows : Natural);

   procedure Check_File (Path : String; Rows : Natural) is
      Data  : Rd.Table;
      Error : Unbounded_String;
   begin
      Rd.Read (Path, Data, Error);
      Assert (Length (Error) = 0, To_String (Error));
      Assert (Natural (Data.Rows.Length) = Rows, Path & " row count");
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
        ("# note"
         & LF
         & "a"
         & Tab
         & "b"
         & LF
         & "1"
         & Tab
         & "2"
         & LF
         & "3"
         & LF,
         Data,
         Error);
      Assert
        (To_String (Error) = "fixture line 4: got 1 fields, want 2",
         "line named: " & To_String (Error));
   end Bad_Row;

   --  Given a row, when compared, then the tolerance of the row decides.
   procedure Replay_Rules (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Data  : Rd.Table;
      Error : Unbounded_String;
      Eps   : constant Long_Float := 2.0**(-52);
   begin
      Rd.Parse
        ("a"
         & Tab
         & "b"
         & Tab
         & "c"
         & Tab
         & "d"
         & Tab
         & "e"
         & Tab
         & "o"
         & Tab
         & "s"
         & Tab
         & "k"
         & Tab
         & "x"
         & LF
         & "f"
         & Tab
         & "c"
         & Tab
         & "-"
         & Tab
         & "0"
         & Tab
         & "-"
         & Tab
         & "2.0"
         & Tab
         & "1.0"
         & Tab
         & "16"
         & Tab
         & "-"
         & LF,
         Data,
         Error);
      Assert
        (Rp.Check_Value ((False, 2.0 + 8.0 * Eps), Data.Rows (1), Eps),
         "inside tolerance");
      Assert
        (not Rp.Check_Value ((False, 2.0 + 64.0 * Eps), Data.Rows (1), Eps),
         "outside tolerance");
   end Replay_Rules;

   --  Given test values, when helpers run, then identities hold.
   procedure Helpers_Double (Test : in out Fixture) is
      pragma Unreferenced (Test);
      V    : Long_Float;
      P, Q : Boolean;
   begin
      Assert (abs (FD.Exp (FD.Ln (3.5)) - 3.5) < 1.0E-14, "exp ln");
      Assert (FD.Is_Nan (FD.Ln (-1.0)), "ln negative is NaN");
      Assert (FD.Floor (-1.5) = -2.0 and then FD.Round (2.5) = 3.0, "floor");
      Rd.Parse_Float ("-inf", V, P, Q);
      Assert (Q and then V < 0.0 and then not FD.Is_Finite (V), "-inf");
   end Helpers_Double;
end Fixture_Cases;
