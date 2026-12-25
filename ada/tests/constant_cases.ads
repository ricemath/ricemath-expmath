with AUnit.Test_Fixtures;

package Constant_Cases with SPARK_Mode => Off is
   --  Floating-point fixture checks.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   --  Given the constant_dd fixtures, when replayed, then hi and lo match
   --  bit for bit.
   procedure Replay (Test : in out Fixture);
end Constant_Cases;
