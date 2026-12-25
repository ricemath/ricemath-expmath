with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Expmath.Identify;

package body Identify_Cases is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Expmath;
   package I is new Ricemath_Expmath.Identify (Real);
   package Rd renames Fixture_Reader;
   package Rp renames Fixture_Replay;
   procedure Row (Item : Rd.Row; Linear : Boolean);
   procedure Check (R : I.Outcome; Rel : I.Integer_Array; Item : Rd.Row);
   procedure Check (R : I.Outcome; Rel : I.Integer_Array; Item : Rd.Row) is
      Expected : constant String := Rd.Field (Item, 5);
   begin
      if R.Status = Success then
         Assert
           (Expected = "-"
            and then Rp.Check_Value
                       ((True,
                         Rel (Rel'First + Natural'Value (Rd.Field (Item, 4)))),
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
   end Check;
   procedure Row (Item : Rd.Row; Linear : Boolean) is
      Args  : constant Rd.Row := Rd.Split (Rd.Field (Item, 3), ',');
      Count : constant Natural := Natural'Value (Rd.Field (Args, 3));
      Width : constant Natural := (if Linear then Count else Count + 1);
      Rel   : I.Integer_Array (1 .. Width) := [others => 9];
      Basis : constant I.Real_Array :=
        [for J in 5 .. Natural (Args.Length) =>
           Real (Rp.Number (Rd.Field (Args, J)))];
      X     : constant Real := Real (Rp.Number (Rd.Field (Args, 4)));
      R     : I.Outcome;
      Bound : constant Long_Long_Integer :=
        Long_Long_Integer'Value (Rd.Field (Args, 1));
      Limit : constant I.Iterations := I.Iterations'Value (Rd.Field (Args, 2));
   begin
      if Linear then
         I.Identify_Linear (X, Basis, Bound, Limit, Rel, R);
      else
         I.Find_Poly (X, Bound, Limit, Rel, R);
      end if;
      Check (R, Rel, Item);
   end Row;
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
         if Rd.Field (Item, 1) = "find_poly" then
            Row (Item, False);
            Count := Count + 1;
         elsif Rd.Field (Item, 1) = "identify_linear" then
            Row (Item, True);
            Count := Count + 1;
         end if;
      end loop;
      Assert
        (Count = (if Real'Machine_Mantissa = 24 then 38 else 51),
         "all find_poly and identify_linear fixture rows");
   end Replay;
end Identify_Cases;
