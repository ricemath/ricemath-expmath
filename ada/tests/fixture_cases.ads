with AUnit.Test_Fixtures;

package Fixture_Cases is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Row_Counts (Test : in out Fixture);
   procedure Bad_Row (Test : in out Fixture);
   procedure Numbers (Test : in out Fixture);
   procedure Replay_Rules (Test : in out Fixture);
   procedure Helpers_Double (Test : in out Fixture);
   procedure Helpers_Single (Test : in out Fixture);
end Fixture_Cases;
