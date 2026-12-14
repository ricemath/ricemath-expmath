with Ada.Command_Line;
with API_Cases;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;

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
