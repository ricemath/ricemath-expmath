with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Expmath.Pslq;

package body Pslq_Cases is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Expmath;
   package P is new Ricemath_Expmath.Pslq (Real);
   package Rd renames Fixture_Reader;
   package Rp renames Fixture_Replay;
   use type P.Integer_Array;
   procedure Row (Item : Rd.Row);
   procedure Row (Item : Rd.Row) is
      Args     : constant Rd.Row := Rd.Split (Rd.Field (Item, 3), ',');
      X        : constant P.Real_Array :=
        [for J in 3 .. Natural (Args.Length) =>
           Real (Rp.Number (Rd.Field (Args, J)))];
      Width    : constant Natural :=
        X'Length - (if Rd.Field (Item, 2) = "short_rel" then 1 else 0);
      Rel      : P.Integer_Array (1 .. Width) := [others => 9];
      R        : P.Outcome;
      Expected : constant String := Rd.Field (Item, 5);
   begin
      P.Pslq
        (X,
         Long_Long_Integer'Value (Rd.Field (Args, 1)),
         P.Iterations'Value (Rd.Field (Args, 2)),
         Rel,
         R);
      if R.Status = Success then
         Assert
           (Expected = "-"
            and then Rp.Check_Value
                       ((True, Rel (1 + Natural'Value (Rd.Field (Item, 4)))),
                        Item,
                        Long_Float (Real'Model_Epsilon)),
            Rd.Field (Item, 2));
      else
         Assert
           ((if R.Kind = No_Value
             then Expected = "NoValue"
             else Expected = "InvalidInput:" & R.Fault.Name),
            Rd.Field (Item, 2));
      end if;
   end Row;
   --  Given each precision's fixtures, when replayed, then all rows match.
   procedure Replay (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Data    : Rd.Table;
      Message : Unbounded_String;
      Count   : Natural := 0;
   begin
      Rd.Read
        ("tests/fixtures/cases"
         & (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv"),
         Data,
         Message);
      Assert (Length (Message) = 0, To_String (Message));
      for Item of Data.Rows loop
         if Rd.Field (Item, 1) = "pslq" then
            Row (Item);
            Count := Count + 1;
         end if;
      end loop;
      Assert
        (Count = (if Real'Machine_Mantissa = 24 then 29 else 41),
         "all PSLQ fixture rows");
   end Replay;
end Pslq_Cases;
