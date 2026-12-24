with AUnit.Test_Fixtures;

package API_Cases is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Version (Test : in out Fixture);
   procedure Errors (Test : in out Fixture);
   procedure Constants (Test : in out Fixture);
   procedure Results (Test : in out Fixture);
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
with Fixture_Cases;
with Contfrac_Cases;
with Lll_Cases;
with Pade_Cases;
with Pslq_Cases;
with Identify_Cases;
with Constant_Cases;
with Quadratic_Cases;
with Rational_Cases;
with Doc_Cases;

procedure Check_API is
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   package QC is new AUnit.Test_Caller (Quadratic_Cases.Fixture);
   package DocC is new AUnit.Test_Caller (Doc_Cases.Fixture);
   package Caller is new AUnit.Test_Caller (API_Cases.Fixture);
   package FC is new AUnit.Test_Caller (Fixture_Cases.Fixture);
   package Single_CF is new Contfrac_Cases (Float);
   package Double_CF is new Contfrac_Cases (Long_Float);
   package Single_Pade is new Pade_Cases (Float);
   package Double_Pade is new Pade_Cases (Long_Float);
   package Single_Pslq is new Pslq_Cases (Float);
   package Double_Pslq is new Pslq_Cases (Long_Float);
   package Single_Rat is new Rational_Cases (Float);
   package Double_Rat is new Rational_Cases (Long_Float);
   package Single_Id is new Identify_Cases (Float);
   package Double_Id is new Identify_Cases (Long_Float);
   package IS_C is new AUnit.Test_Caller (Single_Id.Fixture);
   package ID_C is new AUnit.Test_Caller (Double_Id.Fixture);
   package KC is new AUnit.Test_Caller (Constant_Cases.Fixture);
   package RS is new AUnit.Test_Caller (Single_Rat.Fixture);
   package RD is new AUnit.Test_Caller (Double_Rat.Fixture);
   package QS is new AUnit.Test_Caller (Single_Pslq.Fixture);
   package QD is new AUnit.Test_Caller (Double_Pslq.Fixture);
   package PS is new AUnit.Test_Caller (Single_Pade.Fixture);
   package PD is new AUnit.Test_Caller (Double_Pade.Fixture);
   package LC is new AUnit.Test_Caller (Lll_Cases.Fixture);
   package SC is new AUnit.Test_Caller (Single_CF.Fixture);
   package DC is new AUnit.Test_Caller (Double_CF.Fixture);
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Caller.Create ("version", API_Cases.Version'Access));
      Result.Add_Test (Caller.Create ("errors", API_Cases.Errors'Access));
      Result.Add_Test
        (Caller.Create ("constants", API_Cases.Constants'Access));
      Result.Add_Test (Caller.Create ("results", API_Cases.Results'Access));
      Result.Add_Test (FC.Create ("rows", Fixture_Cases.Row_Counts'Access));
      Result.Add_Test (FC.Create ("bad_row", Fixture_Cases.Bad_Row'Access));
      Result.Add_Test
        (FC.Create ("replay_rules", Fixture_Cases.Replay_Rules'Access));
      Result.Add_Test
        (FC.Create ("helpers_double", Fixture_Cases.Helpers_Double'Access));
      Result.Add_Test (SC.Create ("contfrac single", Single_CF.Replay'Access));
      Result.Add_Test (DC.Create ("contfrac double", Double_CF.Replay'Access));
      Result.Add_Test
        (LC.Create ("lll f64 replay", Lll_Cases.Replay_Double'Access));
      Result.Add_Test
        (LC.Create ("lll f32 replay", Lll_Cases.Replay_Single'Access));
      Result.Add_Test
        (LC.Create ("lll reduced", Lll_Cases.Reduced_And_Det'Access));
      Result.Add_Test
        (LC.Create ("lll identity", Lll_Cases.Identity_Idempotent'Access));
      Result.Add_Test (LC.Create ("lll errors", Lll_Cases.Errors'Access));
      Result.Add_Test (LC.Create ("lll forms", Lll_Cases.Forms'Access));
      Result.Add_Test
        (LC.Create ("matrix replay", Lll_Cases.Matrix_Replay'Access));
      Result.Add_Test
        (LC.Create ("matrix validation", Lll_Cases.Validation'Access));
      Result.Add_Test
        (LC.Create
           ("matrix determinants", Lll_Cases.Square_Properties'Access));
      Result.Add_Test
        (LC.Create
           ("Hermite properties", Lll_Cases.Hermite_Properties'Access));
      Result.Add_Test
        (LC.Create ("matrix boundaries", Lll_Cases.Boundaries'Access));
      Result.Add_Test
        (PS.Create ("pade f32 replay", Single_Pade.Replay'Access));
      Result.Add_Test
        (PD.Create ("pade f64 replay", Double_Pade.Replay'Access));
      Result.Add_Test
        (QS.Create ("pslq f32 replay", Single_Pslq.Replay'Access));
      Result.Add_Test
        (QD.Create ("pslq f64 replay", Double_Pslq.Replay'Access));
      Result.Add_Test
        (IS_C.Create ("identify f32 replay", Single_Id.Replay'Access));
      Result.Add_Test
        (ID_C.Create ("identify f64 replay", Double_Id.Replay'Access));
      Result.Add_Test
        (KC.Create ("constant_dd replay", Constant_Cases.Replay'Access));
      Result.Add_Test
        (QC.Create ("quadratic replay", Quadratic_Cases.Replay'Access));
      Result.Add_Test
        (QC.Create
           ("quadratic extended replay",
            Quadratic_Cases.Extended_Replay'Access));
      Result.Add_Test
        (QC.Create
           ("quadratic extended errors",
            Quadratic_Cases.Extended_Errors'Access));
      Result.Add_Test
        (QC.Create
           ("quadratic properties", Quadratic_Cases.Properties'Access));
      Result.Add_Test
        (QC.Create
           ("quadratic boundaries", Quadratic_Cases.Boundaries'Access));
      Result.Add_Test
        (RS.Create ("rational f32 replay", Single_Rat.Replay'Access));
      Result.Add_Test
        (RD.Create ("rational f64 replay", Double_Rat.Replay'Access));
      Result.Add_Test
        (RS.Create ("rational f32 ported", Single_Rat.Ported'Access));
      Result.Add_Test
        (RD.Create ("rational f64 ported", Double_Rat.Ported'Access));
      Result.Add_Test
        (RD.Create ("farey replay", Double_Rat.Farey_Replay'Access));
      Result.Add_Test (DocC.Create ("doc example", Doc_Cases.Example'Access));
      Result.Add_Test
        (DocC.Create ("doc changed line", Doc_Cases.Changed_Line'Access));
      Result.Add_Test
        (DocC.Create ("doc functions", Doc_Cases.Functions'Access));
      Result.Add_Test (DocC.Create ("alire fields", Doc_Cases.Alire'Access));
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
