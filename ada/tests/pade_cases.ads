with AUnit.Test_Fixtures;

generic
   type Real is digits <>;
package Pade_Cases with SPARK_Mode => Off is
   --  Floating-point fixture and property tests.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Properties (Test : in out Fixture);
   procedure Types_Agree (Test : in out Fixture);
   procedure Checks (Test : in out Fixture);
   procedure Series_Properties (Test : in out Fixture);
   procedure Replay (Test : in out Fixture);
end Pade_Cases;
