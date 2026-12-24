with AUnit.Test_Fixtures;
package Quadratic_Cases is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Replay (Test : in out Fixture);
   procedure Extended_Replay (Test : in out Fixture);
   procedure Extended_Errors (Test : in out Fixture);
   procedure Properties (Test : in out Fixture);
   procedure Boundaries (Test : in out Fixture);
end Quadratic_Cases;
