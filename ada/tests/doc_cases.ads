with AUnit.Test_Fixtures;

package Doc_Cases
  with SPARK_Mode => Off
is
   --  Tests of docs/ada.md, ada/alire.toml and ada/examples/.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   --  Given docs/ada.md, when the example is read, then code and output match.
   procedure Example (Test : in out Fixture);
   --  Given one changed output line, when compared, then the line is named.
   procedure Changed_Line (Test : in out Fixture);
   --  Given the public Ada functions, when the page is read, then each has a
   --  section.
   procedure Functions (Test : in out Fixture);
   --  Given ada/alire.toml, when read, then every index field is present.
   procedure Alire (Test : in out Fixture);
end Doc_Cases;
