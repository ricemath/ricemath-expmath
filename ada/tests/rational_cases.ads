with AUnit.Test_Fixtures;

generic
   type Real is digits <>;
package Rational_Cases with SPARK_Mode => Off is
   --  Fixture replay and ports of the Rust tests of src/rational.rs.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   --  Given the rational fixture rows, when replayed, then every row matches.
   procedure Replay (Test : in out Fixture);
   --  Given the Farey rows of tests/data, when replayed, then they match.
   procedure Farey_Replay (Test : in out Fixture);
   --  Given the Rust unit tests of the module, when ported, then they pass.
   procedure Ported (Test : in out Fixture);
end Rational_Cases;
