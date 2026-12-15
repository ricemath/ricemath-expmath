with AUnit.Test_Fixtures;

generic
   type Real is digits <>;
package Pslq_Cases with SPARK_Mode => Off is
   --  Floating-point fixture and residual checks.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Replay (Test : in out Fixture);
end Pslq_Cases;
