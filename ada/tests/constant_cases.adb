with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Expmath.Constants;

package body Constant_Cases is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Expmath;
   package Rd renames Fixture_Reader;
   package Rp renames Fixture_Replay;
   procedure Replay (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Data    : Rd.Table;
      Message : Unbounded_String;
      Count   : Natural := 0;
   begin
      for File of [1 => To_Unbounded_String ("tests/fixtures/cases.tsv"),
                   2 => To_Unbounded_String ("tests/fixtures/cases_f32.tsv")]
      loop
         Rd.Read (To_String (File), Data, Message);
         Assert (Length (Message) = 0, To_String (Message));
         for Item of Data.Rows loop
            if Rd.Field (Item, 1) = "constant_dd" then
               declare
                  Kind : constant Constant_Kind :=
                    Constant_Kind'Val (Natural'Value (Rd.Field (Item, 3)));
                  Pair : constant Constants.Pair := Constants.Constant_DD (Kind);
                  Got  : constant Long_Float :=
                    (if Rd.Field (Item, 4) = "0" then Pair.Hi else Pair.Lo);
               begin
                  Assert
                    (Rp.Check_Value ((False, Got), Item, Long_Float'Epsilon),
                     Rd.Field (Item, 2) & " " & Rd.Field (Item, 4));
                  Count := Count + 1;
               end;
            end if;
         end loop;
      end loop;
      Assert (Count = 48, "all constant_dd fixture rows");
   end Replay;
end Constant_Cases;
