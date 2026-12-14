with AUnit.Test_Fixtures;

package API_Cases is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Version (Test : in out Fixture);
   procedure Errors (Test : in out Fixture);
   procedure Constants (Test : in out Fixture);
   procedure Results (Test : in out Fixture);
end API_Cases;
