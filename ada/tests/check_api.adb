with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;
with AUnit.Test_Fixtures;

package API_Cases is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Version (Test : in out Fixture);
   procedure Errors (Test : in out Fixture);
   procedure Constants (Test : in out Fixture);
   procedure Results (Test : in out Fixture);
   procedure Reader (Test : in out Fixture);
   procedure Replay_Rules (Test : in out Fixture);
   procedure Replay (Test : in out Fixture);

   --  Shared test support for the Ada fixture replay tests.
   package Tables
     with SPARK_Mode => Off
   is
      --  Fixture numbers use IEEE floating-point values.
      package Strings is new
        Ada.Containers.Indefinite_Vectors (Positive, String);
      type Row is record
         Fields : Strings.Vector;
         Line   : Positive;
      end record;
      package Rows is new Ada.Containers.Indefinite_Vectors (Positive, Row);
      type Table is record
         Columns : Strings.Vector;
         Data    : Rows.Vector;
      end record;
      type Output (Is_Integer : Boolean := False) is record
         case Is_Integer is
            when True =>
               Integer_Value : Long_Long_Long_Integer;

            when False =>
               Float_Value : Long_Float;
         end case;
      end record;
      package Outputs is new Ada.Containers.Vectors (Natural, Output);
      type Report is record
         Count, Error_Count, X_Count, Failures : Natural := 0;
      end record;
      generic
         with
           procedure Evaluate
             (Item   : Row;
              Values : out Outputs.Vector;
              Fault  : out Ada.Strings.Unbounded.Unbounded_String);
      function Run
        (Item : Table; Name : String; Epsilon : Long_Float) return Report;
      Bad_Fixture : exception;
      function Parse (Text : String) return Table;
      function Read (Path : String) return Table;
      function Column (Item : Table; Name : String) return Natural;
      function Number (Text : String) return Long_Float;
      function Same_Bits (Left, Right : Long_Float) return Boolean;
      function Matches
        (Value, Oracle, Scale, K, Epsilon : Long_Float; X : String := "-")
         return Boolean;
   end Tables;
end API_Cases;

with Ada.Text_IO;
with Ada.Characters.Handling;
with Ada.Exceptions;
with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions;
with Ricemath_Expmath;

package body API_Cases is
   package R renames Ricemath_Expmath;
   package F renames Ricemath_Expmath.Single;
   package D renames Ricemath_Expmath.Double;
   use type R.Constant_Kind;
   use AUnit.Assertions;
   procedure Equal (Actual, Expected : Long_Float; Message : String);

   procedure Equal (Actual, Expected : Long_Float; Message : String) is
   begin
      Assert (Actual = Expected, Message);
   end Equal;

   package body Tables is
      function Bits is new
        Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
      function From_Bits is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
      use type Interfaces.Unsigned_64;
      use type Ada.Containers.Count_Type;

      function Same_Bits (Left, Right : Long_Float) return Boolean is
      begin
         return Bits (Left) = Bits (Right);
      end Same_Bits;

      function Number (Text : String) return Long_Float is
         Lower : constant String := Ada.Characters.Handling.To_Lower (Text);
      begin
         if Lower = "nan" or else Text = "-" then
            return From_Bits (16#7ff8_0000_0000_0000#);
         elsif Lower = "inf" or else Lower = "+inf" then
            return From_Bits (16#7ff0_0000_0000_0000#);
         elsif Lower = "-inf" then
            return From_Bits (16#fff0_0000_0000_0000#);
         end if;
         return Long_Float'Value (Text);
      exception
         when Constraint_Error =>
            raise Bad_Fixture with "bad number: " & Text;
      end Number;

      function Split (Text : String) return Strings.Vector;
      procedure Add_Line
        (Item   : in out Table;
         Text   : String;
         Line   : Positive;
         Header : in out Boolean);

      function Split (Text : String) return Strings.Vector is
         Result : Strings.Vector;
         First  : Positive := Text'First;
      begin
         for I in Text'Range loop
            if Text (I) = ASCII.HT then
               Result.Append (Text (First .. I - 1));
               First := I + 1;
            end if;
         end loop;
         Result.Append (Text (First .. Text'Last));
         return Result;
      end Split;

      procedure Add_Line
        (Item   : in out Table;
         Text   : String;
         Line   : Positive;
         Header : in out Boolean)
      is
         Fields : Strings.Vector;
      begin
         if Text'Length > 0 and then Text (Text'First) = '#' then
            return;
         end if;
         Fields := Split (Text);
         if not Header then
            Item.Columns := Fields;
            Header := True;
         elsif Fields.Length /= Item.Columns.Length then
            raise Bad_Fixture
              with "fixture line" & Line'Image & ": wrong field count";
         else
            Item.Data.Append (Row'(Fields, Line));
         end if;
      end Add_Line;

      function Parse (Text : String) return Table is
         Result : Table;
         Header : Boolean := False;
         First  : Positive := Text'First;
         Line   : Positive := 1;
         Last   : Natural;
      begin
         for I in Text'Range loop
            if Text (I) = ASCII.LF then
               Last := I - 1;
               if Last >= First and then Text (Last) = ASCII.CR then
                  Last := Last - 1;
               end if;
               Add_Line (Result, Text (First .. Last), Line, Header);
               First := I + 1;
               Line := Line + 1;
            end if;
         end loop;
         if First <= Text'Last then
            Last := Text'Last;
            if Text (Last) = ASCII.CR then
               Last := Last - 1;
            end if;
            Add_Line (Result, Text (First .. Last), Line, Header);
         end if;
         if not Header then
            raise Bad_Fixture with "fixture has no header";
         end if;
         return Result;
      end Parse;

      function Read (Path : String) return Table is
         File   : Ada.Text_IO.File_Type;
         Result : Table;
         Header : Boolean := False;
         Line   : Positive := 1;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            Add_Line (Result, Ada.Text_IO.Get_Line (File), Line, Header);
            Line := Line + 1;
         end loop;
         Ada.Text_IO.Close (File);
         if not Header then
            raise Bad_Fixture with Path & ": no header";
         end if;
         return Result;
      exception
         when others =>
            if Ada.Text_IO.Is_Open (File) then
               Ada.Text_IO.Close (File);
            end if;
            raise;
      end Read;

      function Column (Item : Table; Name : String) return Natural is
      begin
         for I in Item.Columns.First_Index .. Item.Columns.Last_Index loop
            if Item.Columns (I) = Name then
               return I;
            end if;
         end loop;
         return 0;
      end Column;

      function Integer_Text (Text : String) return Boolean;
      function Check
        (Item : Row; Values : Outputs.Vector; Epsilon : Long_Float)
         return Boolean;

      function Integer_Text (Text : String) return Boolean is
         First : Positive := Text'First;
      begin
         if Text'Length = 0 then
            return False;
         end if;
         if Text (First) = '-' then
            First := First + 1;
         end if;
         return
           First <= Text'Last
           and then (for all I in First .. Text'Last =>
                       Text (I) in '0' .. '9');
      end Integer_Text;

      function Check
        (Item : Row; Values : Outputs.Vector; Epsilon : Long_Float)
         return Boolean
      is
         Index  : constant Natural := Natural'Value (Item.Fields (4));
         Oracle : constant String := Item.Fields (6);
      begin
         if Index >= Natural (Values.Length) then
            return False;
         end if;
         declare
            Got : constant Output := Values (Index);
         begin
            if Integer_Text (Oracle) then
               return
                 Got.Is_Integer
                 and then Got.Integer_Value
                          = Long_Long_Long_Integer'Value (Oracle);
            end if;
            return
              not Got.Is_Integer
              and then Matches
                         (Got.Float_Value,
                          Number (Oracle),
                          Number (Item.Fields (7)),
                          Number (Item.Fields (8)),
                          Epsilon,
                          Item.Fields (9));
         end;
      exception
         when Constraint_Error | Bad_Fixture =>
            raise Bad_Fixture
              with "fixture line" & Item.Line'Image & ": invalid value";
      end Check;

      function Run
        (Item : Table; Name : String; Epsilon : Long_Float) return Report
      is
         use Ada.Strings.Unbounded;
         Result : Report;
         Values : Outputs.Vector;
         Fault  : Unbounded_String;
         Last   : Unbounded_String;
         Header : constant Strings.Vector :=
           Split
             ("function"
              & ASCII.HT
              & "case"
              & ASCII.HT
              & "args"
              & ASCII.HT
              & "index"
              & ASCII.HT
              & "error"
              & ASCII.HT
              & "o"
              & ASCII.HT
              & "scale"
              & ASCII.HT
              & "k"
              & ASCII.HT
              & "x");
         use type Strings.Vector;
      begin
         if Item.Columns /= Header then
            raise Bad_Fixture with "invalid fixture columns";
         end if;
         for R of Item.Data loop
            if R.Fields (1) = Name then
               Result.Count := Result.Count + 1;
               if Result.Count = 1 or else R.Fields (2) /= To_String (Last)
               then
                  Evaluate (R, Values, Fault);
                  Last := To_Unbounded_String (R.Fields (2));
               end if;
               if R.Fields (5) /= "-" then
                  Result.Error_Count := Result.Error_Count + 1;
                  if R.Fields (5) /= To_String (Fault) then
                     Result.Failures := Result.Failures + 1;
                  end if;
               else
                  if R.Fields (9) /= "-" then
                     Result.X_Count := Result.X_Count + 1;
                  end if;
                  if Length (Fault) /= 0 or else not Check (R, Values, Epsilon)
                  then
                     Result.Failures := Result.Failures + 1;
                  end if;
               end if;
            end if;
         end loop;
         if Result.Count = 0 then
            raise Bad_Fixture with "no rows of " & Name;
         end if;
         return Result;
      end Run;

      function Matches
        (Value, Oracle, Scale, K, Epsilon : Long_Float; X : String := "-")
         return Boolean
      is
         Bound : constant Long_Float := K * (Epsilon * Scale);
         Exact : constant Boolean := Bits (Scale) = 0;
         Pass  : constant Boolean :=
           (if Exact
            then Same_Bits (Value, Oracle)
            else abs (Value - Oracle) <= Bound);
      begin
         if X = "-" then
            return Pass;
         end if;
         return
           Pass
           and then abs (Value - Number (X))
                    <= Bound + abs (Number (X) - Oracle);
      end Matches;
   end Tables;

   --  Given the fixture files, when read, then counts match the Go tests.
   procedure Reader (Test : in out Fixture) is
      pragma Unreferenced (Test);
      D : constant Tables.Table := Tables.Read ("tests/fixtures/cases.tsv");
      F : constant Tables.Table :=
        Tables.Read ("tests/fixtures/cases_f32.tsv");
   begin
      Assert (Natural (D.Data.Length) = 1235, "Go f64 row count");
      Assert (Natural (F.Data.Length) = 1103, "Go f32 row count");
      Assert (Tables.Column (D, "function") = 1, "named column");
      Assert (Tables.Column (D, "x") = 9, "last column");
      Assert (Tables.Column (F, "absent") = 0, "missing column");
      declare
         T : constant Tables.Table :=
           Tables.Parse
             ("# comment"
              & ASCII.LF
              & "a"
              & ASCII.HT
              & "b"
              & ASCII.CR
              & ASCII.LF
              & "# comment"
              & ASCII.LF
              & "1"
              & ASCII.HT
              & ASCII.LF);
      begin
         Assert (Natural (T.Data.Length) = 1, "comments and CRLF");
         Assert (T.Data (1).Fields (2) = "", "trailing empty field");
         Assert (T.Data (1).Line = 4, "physical line number");
      end;
      begin
         declare
            T : constant Tables.Table :=
              Tables.Parse
                ("# comment"
                 & ASCII.LF
                 & "a"
                 & ASCII.HT
                 & "b"
                 & ASCII.LF
                 & "1");
         begin
            Assert (T.Data.Is_Empty, "bad width accepted");
         end;
         Assert (False, "bad row accepted");
      exception
         when E : Tables.Bad_Fixture =>
            Assert
              (Ada.Exceptions.Exception_Message (E)
               = "fixture line 3: wrong field count",
               "bad row line");
      end;
   end Reader;

   --  Given exact and bounded rows, when checked, then wrong values fail.
   procedure Replay_Rules (Test : in out Fixture) is
      pragma Unreferenced (Test);
   begin
      Assert (Tables.Matches (1.0, 1.0, 0.0, 0.0, D.Epsilon), "exact");
      Assert (not Tables.Matches (2.0, 1.0, 0.0, 0.0, D.Epsilon), "wrong");
      Assert
        (Tables.Matches (1.0 + D.Epsilon, 1.0, 1.0, 1.0, D.Epsilon),
         "bound includes equality");
      Assert
        (not Tables.Matches (1.0 + 2.0 * D.Epsilon, 1.0, 1.0, 1.0, D.Epsilon),
         "over bound");
      Assert
        (not Tables.Matches (-0.0, 0.0, 0.0, 0.0, D.Epsilon),
         "signed zero exact row");
      Assert
        (not Tables.Matches (Tables.Number ("nan"), 1.0, 1.0, 1.0, D.Epsilon),
         "NaN");
      Assert
        (Tables.Same_Bits (Tables.Number ("inf"), Tables.Number ("+inf")),
         "positive infinity");
      Assert
        (not Tables.Same_Bits (Tables.Number ("inf"), Tables.Number ("-inf")),
         "negative infinity");
      Assert (Tables.Same_Bits (Tables.Number ("1.25"), 1.25), "number");
      Assert (Tables.Matches (1.0, 1.0, 1.0, 1.0, D.Epsilon, "1.0"), "X");
      Assert
        (Tables.Matches (1.0 + D.Epsilon, 1.0, 1.0, 1.0, D.Epsilon, "0.5"),
         "X includes the oracle difference");
      begin
         declare
            Value : constant Long_Float := Tables.Number ("bad");
         begin
            Assert (Tables.Same_Bits (Value, 0.0), "invalid number");
         end;
         Assert (False, "bad number accepted");
      exception
         when Tables.Bad_Fixture =>
            null;
      end;
   end Replay_Rules;

   --  Given fixture rows, when replayed, then type and error checks apply.
   procedure Replay (Test : in out Fixture) is
      pragma Unreferenced (Test);
      use Ada.Strings.Unbounded;
      Good   : Boolean := True;
      Calls  : Natural := 0;
      procedure Evaluate
        (Item   : Tables.Row;
         Values : out Tables.Outputs.Vector;
         Fault  : out Unbounded_String);
      procedure Evaluate
        (Item   : Tables.Row;
         Values : out Tables.Outputs.Vector;
         Fault  : out Unbounded_String) is
      begin
         Calls := Calls + 1;
         Fault :=
           To_Unbounded_String
             ((if Good and then Item.Fields (5) /= "-"
               then Item.Fields (5)
               else ""));
         Values.Clear;
         if Good then
            Values.Append (Tables.Output'(True, 1));
         else
            Values.Append (Tables.Output'(False, 1.0));
         end if;
      end Evaluate;
      function Run is new Tables.Run (Evaluate);
      --  This synthetic table tests structure, not oracle values.
      Header : constant String :=
        "function"
        & ASCII.HT
        & "case"
        & ASCII.HT
        & "args"
        & ASCII.HT
        & "index"
        & ASCII.HT
        & "error"
        & ASCII.HT
        & "o"
        & ASCII.HT
        & "scale"
        & ASCII.HT
        & "k"
        & ASCII.HT
        & "x"
        & ASCII.LF;
      Data   : constant Tables.Table :=
        Tables.Parse
          (Header
           & "f"
           & ASCII.HT
           & "one"
           & ASCII.HT
           & "-"
           & ASCII.HT
           & "0"
           & ASCII.HT
           & "-"
           & ASCII.HT
           & "1"
           & ASCII.HT
           & "0"
           & ASCII.HT
           & "0"
           & ASCII.HT
           & "-"
           & ASCII.LF
           & "f"
           & ASCII.HT
           & "one"
           & ASCII.HT
           & "-"
           & ASCII.HT
           & "0"
           & ASCII.HT
           & "-"
           & ASCII.HT
           & "1"
           & ASCII.HT
           & "0"
           & ASCII.HT
           & "0"
           & ASCII.HT
           & "-"
           & ASCII.LF
           & "f"
           & ASCII.HT
           & "error"
           & ASCII.HT
           & "-"
           & ASCII.HT
           & "0"
           & ASCII.HT
           & "InvalidInput:x"
           & ASCII.HT
           & "-"
           & ASCII.HT
           & "0"
           & ASCII.HT
           & "0"
           & ASCII.HT
           & "-");
      Result : Tables.Report := Run (Data, "f", D.Epsilon);
   begin
      Assert (Result.Count = 3 and Result.Error_Count = 1, "row counts");
      Assert (Result.Failures = 0 and Calls = 2, "cached evaluation");
      Good := False;
      Result := Run (Data, "f", Long_Float (F.Epsilon));
      Assert (Result.Failures = 3, "wrong integer type and missing error");
      begin
         Result := Run (Data, "absent", D.Epsilon);
         Assert (False, "empty replay passed");
      exception
         when Tables.Bad_Fixture =>
            null;
      end;
   end Replay;

   --  Given Cargo.toml, when Version is read, then it matches the crate.
   procedure Version (Test : in out Fixture) is
      pragma Unreferenced (Test);
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         if Ada.Text_IO.Get_Line (File) = "version = """ & R.Version & """"
         then
            Ada.Text_IO.Close (File);
            return;
         end if;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (False, "Cargo version is present");
   end Version;

   --  Given errors, when Display runs, then Rust text is returned.
   procedure Errors (Test : in out Fixture) is
      pragma Unreferenced (Test);
   begin
      Assert
        (R.Display (R.Invalid ("x", "must be finite"))
         = "invalid input x: must be finite",
         "Float invalid input");
      Assert
        (R.Display (R.Unavailable ("r")) = "no value: r", "Float no value");
      Assert
        (R.Display (R.Invalid ("", "")) = "invalid input : ", "empty input");
      Assert (R.Display (R.Unavailable ("")) = "no value: ", "empty reason");
   end Errors;

   --  Given both real types, when constants are read, then values match.
   procedure Constants (Test : in out Fixture) is
      pragma Unreferenced (Test);
   begin
      Equal (Long_Float (F.Zero), 0.0, "Float zero");
      Equal (Long_Float (F.One), 1.0, "Float one");
      Equal (Long_Float (F.Two), 2.0, "Float two");
      Equal (D.Zero, 0.0, "Long_Float zero");
      Equal (D.One, 1.0, "Long_Float one");
      Equal (D.Two, 2.0, "Long_Float two");
      Equal (Long_Float (F.Half), 0.5, "Float half");
      Equal (D.Half, 0.5, "Long_Float half");
      Equal (Long_Float (F.Epsilon), 2.0**(-23), "f32 epsilon");
      Equal (D.Epsilon, 2.0**(-52), "f64 epsilon");
      Equal (Long_Float (F.Mantissa_Digits), 24.0, "f32 mantissa");
      Equal (Long_Float (D.Mantissa_Digits), 53.0, "f64 mantissa");
      Equal (Long_Float (F.Min_Positive), 2.0**(-126), "f32 normal");
      Equal (D.Min_Positive, 2.0**(-1022), "f64 normal");
      Equal
        (Long_Float (F.Max_Value),
         (2.0 - 2.0**(-23)) * 2.0**127,
         "f32 maximum");
      Equal (D.Max_Value, (2.0 - 2.0**(-52)) * 2.0**1023, "f64 maximum");
      Assert (R.All_Constants'Length = 12, "constant count");
      for C in R.Constant_Kind loop
         Assert (R.All_Constants (C) = C, "Float constant order");
      end loop;

   end Constants;

   --  Given result variants, when read, then only their payload is used.
   procedure Results (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Single  : constant F.Scalar_Result :=
        (R.Success, R.No_Value, 0, 0, F.Half);
      Double  : constant D.Scalar_Result :=
        (R.Success, R.No_Value, 0, 0, D.Half);
      Bad     : constant F.Scalar_Result :=
        (R.Failure, R.Invalid_Input, 1, 1, R.Invalid ("x", "r"));
      Missing : constant D.Scalar_Result :=
        (R.Failure, R.No_Value, 0, 1, R.Unavailable ("r"));
   begin
      Equal (Long_Float (Single.Value), 0.5, "Float result");
      Equal (Double.Value, 0.5, "Long_Float result");
      Assert (R.Display (Bad.Fault) = "invalid input x: r", "error result");
      Assert (R.Display (Missing.Fault) = "no value: r", "no value result");
   end Results;
end API_Cases;

with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;

with API_Cases;

procedure Check_API is
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   package Caller is new AUnit.Test_Caller (API_Cases.Fixture);
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Caller.Create ("version", API_Cases.Version'Access));
      Result.Add_Test (Caller.Create ("errors", API_Cases.Errors'Access));
      Result.Add_Test
        (Caller.Create ("constants", API_Cases.Constants'Access));
      Result.Add_Test (Caller.Create ("results", API_Cases.Results'Access));
      Result.Add_Test (Caller.Create ("reader", API_Cases.Reader'Access));
      Result.Add_Test
        (Caller.Create ("replay rules", API_Cases.Replay_Rules'Access));
      Result.Add_Test (Caller.Create ("replay", API_Cases.Replay'Access));
      return Result;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Check_API;
