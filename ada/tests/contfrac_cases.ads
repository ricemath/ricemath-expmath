with AUnit.Test_Fixtures;

package Contfrac_Cases
  with SPARK_Mode => Off  --  Floating-point property and fixture tests.
is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Replay (Test : in out Fixture);
   procedure Properties (Test : in out Fixture);
end Contfrac_Cases;
