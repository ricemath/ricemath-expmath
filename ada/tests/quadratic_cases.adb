with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Expmath.Quadratic;

package body Quadratic_Cases is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Expmath;
   use Ricemath_Expmath.Quadratic;
   package Rd renames Fixture_Reader;
   type Wide is range 0 .. 2**127 - 1;
   procedure Row (Item : Rd.Row);
   procedure Row (Item : Rd.Row) is
      Args      : constant Rd.Row := Rd.Split (Rd.Field (Item, 3), ',');
      N         : constant Unsigned_64 :=
        Unsigned_64'Value (Rd.Field (Args, 1));
      Index     : constant Natural := Natural'Value (Rd.Field (Item, 4));
      Expected  : constant String := Rd.Field (Item, 5);
      Got, Root : Unsigned_64;
      Period    : Natural;
      R         : Pair_Result;
   begin
      if Rd.Field (Item, 1) = "sqrt_cf" then
         declare
            Terms : Unsigned_Array (1 .. Natural'Value (Rd.Field (Args, 2))) :=
              [others => 17];
         begin
            Sqrt_Cf (N, Terms, Root, Period);
            Got :=
              (if Index = 0
               then Root
               elsif Index = 1
               then Unsigned_64 (Period)
               else Terms (Index - 1));
            Assert
              ((for all J in Terms'Range =>
                  (if Unsigned_64 (J) > Period then Terms (J) = 17)),
               "unused slots");
         end;
      else
         R := Pell (N);
         if R.Status = Failure then
            Assert
              ((if R.Kind = No_Value
                then Expected = "NoValue"
                else Expected = "InvalidInput:" & R.Fault.Name),
               Rd.Field (Item, 2));
            return;
         end if;
         Got := (if Index = 0 then R.Value.X else R.Value.Y);
      end if;
      Assert
        (Expected = "-"
         and then Ada.Strings.Fixed.Trim (Got'Image, Ada.Strings.Both)
                  = Rd.Field (Item, 6),
         Rd.Field (Item, 2));
   end Row;
   --  Given both precision files, when replayed, then all integer rows match.
   procedure Replay (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Data         : Rd.Table;
      Message      : Unbounded_String;
      Rows, Errors : Natural;
   begin
      for Single in Boolean loop
         Rd.Read
           ("tests/fixtures/cases" & (if Single then "_f32.tsv" else ".tsv"),
            Data,
            Message);
         Assert (Length (Message) = 0, To_String (Message));
         Rows := 0;
         Errors := 0;
         for Item of Data.Rows loop
            if Rd.Field (Item, 1) in "sqrt_cf" | "pell" then
               Row (Item);
               Rows := Rows + 1;
               if Rd.Field (Item, 5) /= "-" then
                  Errors := Errors + 1;
               end if;
            end if;
         end loop;
         Assert (Rows = 221 and Errors = 7, "all quadratic base rows");
      end loop;
   end Replay;
   --  Given nonsquares, when expanded, then residual and period laws hold.
   procedure Properties (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Terms         : Unsigned_Array (4 .. 303);
      Short         : Unsigned_Array (2 .. 4);
      Empty         : Unsigned_Array (1 .. 0);
      Root, Other   : Unsigned_64;
      Period, Count : Unsigned_64;
      R             : Pair_Result;
   begin
      for N in Unsigned_64 range 2 .. 300 loop
         Terms := [others => 0];
         Sqrt_Cf (N, Terms, Root, Period);
         if Period > 0 then
            Assert
              (Terms (Terms'First + Natural (Period) - 1) = 2 * Root,
               "last term");
            for J in 0 .. Natural (Period) - 2 loop
               Assert
                 (Terms (Terms'First + J)
                  = Terms (Terms'First + Natural (Period) - 2 - J),
                  "palindrome");
            end loop;
            R := Pell (N);
            if R.Status = Success then
               Assert
                 (Wide (R.Value.X)**2 - Wide (N) * Wide (R.Value.Y)**2 = 1,
                  "Pell residual");
            end if;
         end if;
      end loop;
      Sqrt_Cf (151, Terms, Root, Period);
      Sqrt_Cf (151, Short, Other, Count);
      Assert
        (Root = Other
         and Count = Period
         and Period > Unsigned_64 (Short'Length),
         "short period");
      for J in 0 .. Short'Length - 1 loop
         Assert (Short (Short'First + J) = Terms (Terms'First + J), "prefix");
      end loop;
      Sqrt_Cf (151, Empty, Other, Count);
      Assert (Other = Root and Count = Period, "empty period");
   end Properties;
   --  Given exact boundaries, when evaluated, then u64 values stay exact.
   procedure Boundaries (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Terms   : Unsigned_Array (1 .. 3);
      Root    : Unsigned_64;
      Period  : Natural;
      R       : Pair_Result;
      Family  : constant Unsigned_Array := [1, 10, 1000, 2**31];
      Squares : constant Unsigned_Array := [0, 1, 4, 2**32 - 1];
   begin
      for A of Family loop
         Terms := [others => 0];
         Sqrt_Cf (A * A + 1, Terms, Root, Period);
         R := Pell (A * A + 1);
         Assert
           (Root = A and Period = 1 and Terms = [2 * A, 0, 0],
            "one term family");
         Assert
           (R.Status = Success and then R.Value = (2 * A * A + 1, 2 * A),
            "family Pell");
      end loop;
      for A of Squares loop
         Terms := [others => 17];
         Sqrt_Cf (A * A, Terms, Root, Period);
         R := Pell (A * A);
         Assert (Root = A and Period = 0 and Terms = [17, 17, 17], "square");
         Assert
           (R.Status = Failure
            and then R.Kind = Invalid_Input
            and then R.Fault.Name = "n"
            and then R.Fault.Reason = "must not be a perfect square",
            "square error");
      end loop;
      R := Pell (661);
      Assert
        (R.Status = Failure
         and then R.Kind = No_Value
         and then R.Fault.Reason = "x is outside u64",
         "overflow");
      Terms := [others => 0];
      Sqrt_Cf (Unsigned_64'Last, Terms, Root, Period);
      R := Pell (Unsigned_64'Last);
      Assert
        (Root = 2**32 - 1 and Period = 2 and Terms = [1, 2 * Root, 0],
         "largest input");
      Assert
        (R.Status = Success and then R.Value = (2**32, 1), "largest Pell");
   end Boundaries;
end Quadratic_Cases;
