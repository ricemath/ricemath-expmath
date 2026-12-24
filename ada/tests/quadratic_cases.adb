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
      Period    : Unsigned_64;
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
               then Period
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
      Period  : Unsigned_64;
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
   function Img (Item : Long_Long_Integer) return String
   is (Ada.Strings.Fixed.Trim (Item'Image, Ada.Strings.Both));
   function Img (Item : Unsigned_64) return String
   is (Ada.Strings.Fixed.Trim (Item'Image, Ada.Strings.Both));
   --  Check one row of tests/data/quadratic_cf.tsv or pell_general.tsv.
   procedure Data_Row (Item : Rd.Row; Errors : in out Natural);
   procedure Data_Row (Item : Rd.Row; Errors : in out Natural) is
      Fn       : constant String := Rd.Field (Item, 1);
      Args     : constant Rd.Row := Rd.Split (Rd.Field (Item, 3), ',');
      Index    : constant Natural := Natural'Value (Rd.Field (Item, 4));
      Err      : constant String := Rd.Field (Item, 5);
      Expected : constant String := Rd.Field (Item, 6);
      Failed   : Boolean := False;
      Kind     : Error_Kind := No_Value;
      Name     : Unbounded_String;
      Got      : Unbounded_String;
      procedure Take (R : Pair_Result);
      procedure Take (R : Pair_Result) is
      begin
         if R.Status = Failure then
            Failed := True;
            Kind := R.Kind;
            if Kind = Invalid_Input then
               Name := To_Unbounded_String (R.Fault.Name);
            end if;
         else
            Got :=
              To_Unbounded_String
                (Img (if Index = 0 then R.Value.X else R.Value.Y));
         end if;
      end Take;
   begin
      if Fn = "quadratic_cf" then
         declare
            Slots : constant Natural := Natural'Value (Rd.Field (Args, 4));
            Terms : Signed_Array (1 .. Slots) :=
              [others => Long_Long_Integer'First];
            R     : Lengths_Result;
         begin
            Quadratic_Cf
              (Long_Long_Integer'Value (Rd.Field (Args, 1)),
               Long_Long_Integer'Value (Rd.Field (Args, 2)),
               Unsigned_64'Value (Rd.Field (Args, 3)),
               Terms,
               R);
            if R.Status = Failure then
               Failed := True;
               Kind := R.Kind;
               Name :=
                 To_Unbounded_String
                   (if Kind = Invalid_Input then R.Fault.Name else "");
            else
               Assert
                 ((for all J in Terms'Range =>
                     (if Unsigned_64 (J) > R.Value.Preperiod + R.Value.Period
                      then Terms (J) = Long_Long_Integer'First)),
                  "unused slots");
               Got :=
                 To_Unbounded_String
                   (if Index = 0
                    then Img (R.Value.Preperiod)
                    elsif Index = 1
                    then Img (R.Value.Period)
                    else Img (Terms (Index - 1)));
            end if;
         end;
      elsif Fn = "pell_negative" then
         Take (Pell_Negative (Unsigned_64'Value (Rd.Field (Args, 1))));
      elsif Fn = "pell_nth" then
         Take
           (Pell_Nth
              (Unsigned_64'Value (Rd.Field (Args, 1)),
               Unsigned_64'Value (Rd.Field (Args, 2))));
      elsif Fn = "pell_general_next" then
         Take
           (Pell_General_Next
              (Unsigned_64'Value (Rd.Field (Args, 1)),
               Unsigned_64'Value (Rd.Field (Args, 2)),
               Unsigned_64'Value (Rd.Field (Args, 3))));
      else
         declare
            Slots : constant Natural := Natural'Value (Rd.Field (Args, 3));
            Out_P : Pair_Array (1 .. Slots) :=
              [others => (Unsigned_64'Last, Unsigned_64'Last)];
            R     : Count_Result;
         begin
            Pell_General
              (Unsigned_64'Value (Rd.Field (Args, 1)),
               Long_Long_Integer'Value (Rd.Field (Args, 2)),
               Out_P,
               R);
            if R.Status = Failure then
               Failed := True;
               Kind := R.Kind;
               Name :=
                 To_Unbounded_String
                   (if Kind = Invalid_Input then R.Fault.Name else "");
            else
               Assert
                 ((for all J in Out_P'Range =>
                     (if Unsigned_64 (J) > R.Value
                      then Out_P (J) = (Unsigned_64'Last, Unsigned_64'Last))),
                  "unused slots");
               Got :=
                 To_Unbounded_String
                   (if Index = 0
                    then Img (R.Value)
                    elsif Index mod 2 = 1
                    then Img (Out_P ((Index + 1) / 2).X)
                    else Img (Out_P (Index / 2).Y));
            end if;
         end;
      end if;
      if Failed then
         Assert
           ((if Kind = No_Value
             then Err = "no_value"
             else Err = "invalid:" & To_String (Name)),
            Fn & " " & Rd.Field (Item, 2) & " error");
         Errors := Errors + 1;
      else
         Assert
           (Err = "-" and then To_String (Got) = Expected,
            Fn & " " & Rd.Field (Item, 2));
      end if;
   end Data_Row;
   --  Given the reference files, when replayed, then each new function matches.
   procedure Extended_Replay (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Data    : Rd.Table;
      Message : Unbounded_String;
      Errors  : Natural;
      Rows    : Natural;
   begin
      for Which in 1 .. 2 loop
         Rd.Read
           ("tests/data/"
            & (if Which = 1 then "quadratic_cf" else "pell_general")
            & ".tsv",
            Data,
            Message);
         Assert (Length (Message) = 0, To_String (Message));
         Errors := 0;
         Rows := 0;
         for Item of Data.Rows loop
            Data_Row (Item, Errors);
            Rows := Rows + 1;
         end loop;
         Assert (Rows > 150 and Errors >= 10, "rows and errors");
      end loop;
   end Extended_Replay;
   --  Given invalid input, when called, then the named argument is reported.
   procedure Extended_Errors (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Terms : Signed_Array (1 .. 2) := [others => 0];
      Pairs : Pair_Array (1 .. 0);
      L     : Lengths_Result;
      C     : Count_Result;
      R     : Pair_Result;
   begin
      Quadratic_Cf (0, 1, 4, Terms, L);
      Assert (L.Status = Failure and then L.Fault.Name = "d", "square d");
      Quadratic_Cf (0, 1, 2, Terms, L);
      Assert
        (L.Status = Success and then L.Value = (1, 1) and then Terms = [1, 2],
         "sqrt 2");
      Pell_General (13, -3, Pairs, C);
      Assert (C.Status = Success and then C.Value = 2, "count only");
      Pell_General (13, 4, Pairs, C);
      Assert (C.Status = Failure and then C.Fault.Name = "c", "bad c");
      R := Pell_Nth (2, 2);
      Assert (R.Status = Success and then R.Value = (17, 12), "pell_nth 2 2");
      R := Pell_Negative (3);
      Assert (R.Status = Failure and then R.Kind = No_Value, "even period");
      R := Pell_General_Next (2, 1, 0);
      Assert (R.Status = Failure and then R.Fault.Name = "y", "zero y");
   end Extended_Errors;
end Quadratic_Cases;
