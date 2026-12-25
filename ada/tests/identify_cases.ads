with AUnit.Test_Fixtures;

generic
   type Real is digits <>;
package Identify_Cases with SPARK_Mode => Off is
   --  Floating-point fixture checks.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   --  Given the fixtures of find_poly and identify_linear, when replayed,
   --  then every row matches.
   procedure Replay (Test : in out Fixture);
end Identify_Cases;
