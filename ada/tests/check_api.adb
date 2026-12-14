with Ada.Command_Line;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with AUnit.Test_Suites;
with Ricemath_Expmath;
with Ricemath_Expmath_Float;
with Ricemath_Expmath_Long_Float;

procedure Check_API is
   package R renames Ricemath_Expmath;
   use type R.Constant_Kind;
   package F renames Ricemath_Expmath_Float;
   package D renames Ricemath_Expmath_Long_Float;
   use AUnit.Assertions;
   package Cases is
      type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
      procedure Version (Test : in out Fixture);
      procedure Errors (Test : in out Fixture);
      procedure Constants (Test : in out Fixture);
   end Cases;
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   package body Cases is
      procedure Equal (Actual, Expected : Long_Float; Message : String);

      procedure Equal (Actual, Expected : Long_Float; Message : String) is
      begin
         Assert (Actual = Expected, Message);
      end Equal;

      --  Given Cargo.toml, when Version is read, then it matches the crate.
      procedure Version (Test : in out Fixture) is
         pragma Unreferenced (Test);
         File  : Ada.Text_IO.File_Type;
         Found : Boolean := False;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Ada.Strings.Fixed.Index (Line, "version = ") = 1 then
                  Assert
                    (Line = "version = """ & R.Version & """",
                     "Float version");
                  Found := True;
                  exit;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Found, "Cargo version is present");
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
           (R.Display (R.Invalid ("x", "must be finite"))
            = "invalid input x: must be finite",
            "Long_Float invalid input");
         Assert
           (R.Display (R.Unavailable ("r")) = "no value: r", "Float no value");
         Assert
           (R.Display (R.Unavailable ("r")) = "no value: r",
            "Long_Float no value");
         Assert
           (R.Display (R.Invalid ("", "")) = "invalid input : ",
            "empty input");
         Assert
           (R.Display (R.Unavailable ("")) = "no value: ", "empty reason");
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
         Assert (R.All_Constants'Length = 12, "Float constant count");
         Assert (R.All_Constants'Length = 12, "Long_Float constant count");
         for C in R.Constant_Kind loop
            Assert (R.All_Constants (C) = C, "Float constant order");
         end loop;
         for C in R.Constant_Kind loop
            Assert (R.All_Constants (C) = C, "Long_Float constant order");
         end loop;
      end Constants;

   end Cases;

   package Caller is new AUnit.Test_Caller (Cases.Fixture);
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Caller.Create ("version", Cases.Version'Access));
      Result.Add_Test (Caller.Create ("errors", Cases.Errors'Access));
      Result.Add_Test (Caller.Create ("constants", Cases.Constants'Access));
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
