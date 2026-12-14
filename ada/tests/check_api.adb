with Ada.Containers.Indefinite_Vectors;
with AUnit.Test_Fixtures;

package API_Cases is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Version (Test : in out Fixture);
   procedure Errors (Test : in out Fixture);
   procedure Constants (Test : in out Fixture);
   procedure Results (Test : in out Fixture);
   procedure Reader (Test : in out Fixture);
   procedure Replay_Rules (Test : in out Fixture);

   --  Shared test support for the Ada fixture replay tests.
   package Tables with SPARK_Mode => Off is
      --  Fixture numbers use IEEE floating-point values.
      package Strings is new Ada.Containers.Indefinite_Vectors
        (Positive, String);
      type Row is record
         Fields : Strings.Vector;
         Line   : Positive;
      end record;
      package Rows is new Ada.Containers.Indefinite_Vectors (Positive, Row);
      type Table is record
         Columns : Strings.Vector;
         Data    : Rows.Vector;
      end record;
      Bad_Fixture : exception;
      function Parse (Text : String) return Table;
      function Read (Path : String) return Table;
      function Column (Item : Table; Name : String) return Natural;
      function Number (Text : String) return Long_Float;
      function Same_Bits (Left, Right : Long_Float) return Boolean;
      function Matches
        (Value, Oracle, Scale, K, Epsilon : Long_Float;
         X : String := "-") return Boolean;
   end Tables;
end API_Cases;

with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Expmath;

package body API_Cases is
   package R renames Ricemath_Expmath;
   package F renames Ricemath_Expmath.Single;
   package D renames Ricemath_Expmath.Double;
   use type R.Constant_Kind;
   use AUnit.Assertions;
   procedure Equal (Actual, Expected : Long_Float; Message : String);

   procedure Equal (Actual, Expected : Long_Float; Message : String) is
   begin
      Assert (Actual = Expected, Message);
   end Equal;

   --  Given the fixture files, when read, then counts match the Go tests.
   procedure Reader (Test : in out Fixture) is
      pragma Unreferenced (Test);
      D : constant Tables.Table := Tables.Read ("tests/fixtures/cases.tsv");
      F : constant Tables.Table := Tables.Read ("tests/fixtures/cases_f32.tsv");
   begin
      Assert (Natural (D.Data.Length) = 0, "Go f64 row count");
      Assert (Natural (F.Data.Length) = 0, "Go f32 row count");
   end Reader;

   --  Given exact and bounded rows, when checked, then wrong values fail.
   procedure Replay_Rules (Test : in out Fixture) is
      pragma Unreferenced (Test);
   begin
      Assert (Tables.Matches (1.0, 1.0, 0.0, 0.0, D.Epsilon), "exact");
      Assert
        (not Tables.Matches (2.0, 1.0, 0.0, 0.0, D.Epsilon), "wrong");
   end Replay_Rules;

   --  Given Cargo.toml, when Version is read, then it matches the crate.
   procedure Version (Test : in out Fixture) is
      pragma Unreferenced (Test);
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         if Ada.Text_IO.Get_Line (File) = "version = """ & R.Version & """"
         then
            Ada.Text_IO.Close (File);
            return;
         end if;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (False, "Cargo version is present");
   end Version;

   --  Given errors, when Display runs, then Rust text is returned.
   procedure Errors (Test : in out Fixture) is
      pragma Unreferenced (Test);
   begin
      Assert
        (R.Display (R.Invalid ("x", "must be finite"))
         = "invalid input x: must be finite",
         "Float invalid input");
      Assert
        (R.Display (R.Unavailable ("r")) = "no value: r", "Float no value");
      Assert
        (R.Display (R.Invalid ("", "")) = "invalid input : ", "empty input");
      Assert (R.Display (R.Unavailable ("")) = "no value: ", "empty reason");
   end Errors;

   --  Given both real types, when constants are read, then values match.
   procedure Constants (Test : in out Fixture) is
      pragma Unreferenced (Test);
   begin
      Equal (Long_Float (F.Zero), 0.0, "Float zero");
      Equal (Long_Float (F.One), 1.0, "Float one");
      Equal (Long_Float (F.Two), 2.0, "Float two");
      Equal (D.Zero, 0.0, "Long_Float zero");
      Equal (D.One, 1.0, "Long_Float one");
      Equal (D.Two, 2.0, "Long_Float two");
      Equal (Long_Float (F.Half), 0.5, "Float half");
      Equal (D.Half, 0.5, "Long_Float half");
      Equal (Long_Float (F.Epsilon), 2.0**(-23), "f32 epsilon");
      Equal (D.Epsilon, 2.0**(-52), "f64 epsilon");
      Equal (Long_Float (F.Mantissa_Digits), 24.0, "f32 mantissa");
      Equal (Long_Float (D.Mantissa_Digits), 53.0, "f64 mantissa");
      Equal (Long_Float (F.Min_Positive), 2.0**(-126), "f32 normal");
      Equal (D.Min_Positive, 2.0**(-1022), "f64 normal");
      Equal
        (Long_Float (F.Max_Value),
         (2.0 - 2.0**(-23)) * 2.0**127,
         "f32 maximum");
      Equal (D.Max_Value, (2.0 - 2.0**(-52)) * 2.0**1023, "f64 maximum");
      Assert (R.All_Constants'Length = 12, "constant count");
      for C in R.Constant_Kind loop
         Assert (R.All_Constants (C) = C, "Float constant order");
      end loop;

   end Constants;

   --  Given result variants, when read, then only their payload is used.
   procedure Results (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Single  : constant F.Scalar_Result :=
        (R.Success, R.No_Value, 0, 0, F.Half);
      Double  : constant D.Scalar_Result :=
        (R.Success, R.No_Value, 0, 0, D.Half);
      Bad     : constant F.Scalar_Result :=
        (R.Failure, R.Invalid_Input, 1, 1, R.Invalid ("x", "r"));
      Missing : constant D.Scalar_Result :=
        (R.Failure, R.No_Value, 0, 1, R.Unavailable ("r"));
   begin
      Equal (Long_Float (Single.Value), 0.5, "Float result");
      Equal (Double.Value, 0.5, "Long_Float result");
      Assert (R.Display (Bad.Fault) = "invalid input x: r", "error result");
      Assert (R.Display (Missing.Fault) = "no value: r", "no value result");
   end Results;
end API_Cases;

with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;

with API_Cases;

procedure Check_API is
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   package Caller is new AUnit.Test_Caller (API_Cases.Fixture);
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Caller.Create ("version", API_Cases.Version'Access));
      Result.Add_Test (Caller.Create ("errors", API_Cases.Errors'Access));
      Result.Add_Test
        (Caller.Create ("constants", API_Cases.Constants'Access));
      Result.Add_Test (Caller.Create ("results", API_Cases.Results'Access));
      Result.Add_Test (Caller.Create ("reader", API_Cases.Reader'Access));
      Result.Add_Test
        (Caller.Create ("replay rules", API_Cases.Replay_Rules'Access));
      return Result;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Check_API;
