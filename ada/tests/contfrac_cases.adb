with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Expmath.Contfrac;
with Ricemath_Expmath.Floats;
with Ricemath_Expmath.Contfrac_Single;
with Ricemath_Expmath.Contfrac_Double;

package body Contfrac_Cases
  with SPARK_Mode => Off  --  Floating-point property and fixture tests.
is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Expmath;
   package Rd renames Fixture_Reader;
   package Rp renames Fixture_Replay;

   function Split (Text : String) return Rd.Row;
   function Split (Text : String) return Rd.Row is
      Args  : Rd.Row;
      First : Positive := Text'First;
   begin
      if Text /= "-" then
         for I in Text'Range loop
            if Text (I) = ',' then
               Args.Append (To_Unbounded_String (Text (First .. I - 1)));
               First := I + 1;
            end if;
         end loop;
         Args.Append (To_Unbounded_String (Text (First .. Text'Last)));
      end if;
      return Args;
   end Split;

   generic
      type Real is digits <>;
   package Checkers is
      procedure Replay_File (Path : String; Expected_Terms : Natural);
      procedure Properties;
   end Checkers;

   package body Checkers is
      package C is new Ricemath_Expmath.Contfrac (Real);
      package F is new Ricemath_Expmath.Floats (Real);
      use type C.Integer_Array;
      procedure Execute
        (Args   : Rd.Row;
         Fn     : Positive;
         Index  : Natural;
         Status : out C.Outcome;
         Value  : out Rp.Output);
      procedure Check_Row (Row : Rd.Row; Fn : Positive);
      procedure Dyadics;
      procedure Recurrences;
      procedure Errors;

      procedure Execute
        (Args   : Rd.Row;
         Fn     : Positive;
         Index  : Natural;
         Status : out C.Outcome;
         Value  : out Rp.Output)
      is
         N              : Natural;
         Done           : Boolean;
         L              : constant Natural := Natural (Args.Length);
         A              : C.Integer_Array (1 .. L);
         X              : Long_Float;
         Present, Valid : Boolean;
      begin
         Status := (Success, No_Value, 0, 0);
         Value := (True, 0);
         if Fn = 1 then
            Rd.Parse_Float (Rd.Field (Args, 1), X, Present, Valid);
            Assert (Present and Valid, "input float");
            declare
               T : C.Integer_Array (1 .. Natural'Value (Rd.Field (Args, 2))) :=
                 [others => 0];
            begin
               C.Cf_Terms (Real (X), T, N, Done, Status);
               if Status.Status = Success then
                  Value :=
                    (True,
                     (if Index = 0
                      then Long_Long_Integer (N)
                      elsif Index = 1
                      then Boolean'Pos (Done)
                      else T (Index - 1)));
               end if;
            end;
            return;
         end if;
         for I in A'Range loop
            A (I) := Long_Long_Integer'Value (Rd.Field (Args, I));
         end loop;
         if Fn = 2 then
            declare
               P : C.Integer_Array (1 .. Natural (A (1))) := [others => 0];
               Q : C.Integer_Array (1 .. Natural (A (2))) := [others => 0];
            begin
               C.Convergents (A (3 .. L), P, Q, Status);
               if Status.Status = Success then
                  Value :=
                    (True,
                     (if Index < P'Length
                      then P (Index + 1)
                      else Q (Index - P'Length + 1)));
               end if;
            end;
         else
            declare
               V : constant C.Scalar_Result := C.Cf_Value (A);
            begin
               if V.Status = Failure then
                  Status :=
                    (Failure, V.Kind, V.Name_Length, V.Reason_Length, V.Fault);
               else
                  Value := (False, Long_Float (V.Value));
               end if;
            end;
         end if;
      end Execute;

      procedure Check_Row (Row : Rd.Row; Fn : Positive) is
         Index  : constant Natural := Natural'Value (Rd.Field (Row, 4));
         Status : C.Outcome;
         Value  : Rp.Output;
      begin
         Execute (Split (Rd.Field (Row, 3)), Fn, Index, Status, Value);
         if Rd.Field (Row, 5) = "-" then
            Assert (Status.Status = Success, Rd.Field (Row, 2) & " status");
            Assert
              (Rp.Check_Value (Value, Row, Long_Float (Real'Model_Epsilon)),
               Rd.Field (Row, 1) & " " & Rd.Field (Row, 2) & Index'Image);
         else
            Assert (Status.Status = Failure, "expected failure");
            Assert
              ((if Status.Kind = No_Value
                then "NoValue"
                else "InvalidInput:" & Status.Fault.Name)
               = Rd.Field (Row, 5),
               "error kind and input name");
         end if;
      end Check_Row;

      procedure Replay_File (Path : String; Expected_Terms : Natural) is
         Data                 : Rd.Table;
         Message              : Unbounded_String;
         Counts, Error_Counts : array (1 .. 3) of Natural := [others => 0];
      begin
         Rd.Read (Path, Data, Message);
         Assert (Length (Message) = 0, To_String (Message));
         for Row of Data.Rows loop
            declare
               Name : constant String := Rd.Field (Row, 1);
               Fn   : constant Natural :=
                 (if Name = "cf_terms"
                  then 1
                  elsif Name = "convergents"
                  then 2
                  elsif Name = "cf_value"
                  then 3
                  else 0);
            begin
               if Fn /= 0 then
                  Counts (Fn) := Counts (Fn) + 1;
                  if Rd.Field (Row, 5) /= "-" then
                     Error_Counts (Fn) := Error_Counts (Fn) + 1;
                  end if;
                  Check_Row (Row, Fn);
               end if;
            end;
         end loop;
         Assert (Counts = [Expected_Terms, 221, 11], "every row");
         Assert (Error_Counts = [6, 7, 3], "every error row");
      end Replay_File;

      procedure Dyadics is
         T      : C.Integer_Array (1 .. 128) := [others => 0];
         N      : Natural;
         Done   : Boolean;
         Status : C.Outcome;
         procedure Check (X : Real);
         procedure Check (X : Real) is
         begin
            C.Cf_Terms (X, T, N, Done, Status);
            Assert (Status.Status = Success and Done, "full expansion");
            Assert (C.Cf_Value (T (1 .. N)).Value = X, "exact round trip");
         end Check;
      begin
         for Exponent in -62 .. 61 loop
            for Fraction in 0 .. 4 loop
               declare
                  X : constant Real :=
                    Real'Scaling
                      ((case Fraction is
                          when 0      => 1.0,
                          when 1      => 1.0 + Real'Model_Epsilon,
                          when 2      => Real (Long_Float'(4.0 / 3.0)),
                          when 3      => 2.0 - 2.0 * Real'Model_Epsilon,
                          when others => 2.0 - Real'Model_Epsilon),
                       Exponent);
               begin
                  Check (X);
                  Check (-X);
               end;
            end loop;
         end loop;
         Check (-0.0);
         C.Cf_Terms (Real (2.0**(-62)), T, N, Done, Status);
         Assert (N = 2 and Done and T (1 .. 2) = [0, 2**62], "lower edge");
      end Dyadics;

      procedure Recurrences is
         type Real_Array is array (Positive range <>) of Real;
         type Wide is range -(2**127) .. 2**127 - 1;
         T, U        : C.Integer_Array (1 .. 128) := [others => 0];
         N, M        : Natural;
         Done, Other : Boolean;
         Status      : C.Outcome;
      begin
         for X of
           Real_Array'
             ([Real (Long_Float'(3.141592653589793)),
               Real (Long_Float'(2.718281828459045)),
               Real (Long_Float'(1.4142135623730951)),
               0.1,
               -0.3,
               123_456.789,
               -2.75])
         loop
            C.Cf_Terms (X, T, N, Done, Status);
            Assert (Status.Status = Success and Done, "full expansion");
            declare
               P, Q : C.Integer_Array (1 .. N) := [others => 0];
            begin
               C.Convergents (T (1 .. N), P, Q, Status);
               Assert (Status.Status = Success, "convergents");
               Assert (Real (P (N)) / Real (Q (N)) = X, "last convergent");
               for I in 2 .. N loop
                  Assert
                    (Wide (P (I))
                     * Wide (Q (I - 1))
                     - Wide (P (I - 1)) * Wide (Q (I))
                     = (if I mod 2 = 0 then 1 else -1),
                     "determinant");
               end loop;
            end;
         end loop;
         C.Cf_Terms
           (Real (Long_Float'(3.141592653589793)), T, N, Done, Status);
         C.Cf_Terms
           (Real (Long_Float'(3.141592653589793)),
            U (1 .. 5),
            M,
            Other,
            Status);
         Assert (M = 5 and not Other and U (1 .. 5) = T (1 .. 5), "prefix");
         Assert (T (N) >= 2, "canonical last term");
         declare
            Ones     : constant C.Integer_Array (1 .. 256) := [others => 1];
            Expected : Real := 1.0;
         begin
            for I in 2 .. Ones'Length loop
               Expected := 1.0 + 1.0 / Expected;
            end loop;
            Assert (C.Cf_Value (Ones).Value = Expected, "overflow fallback");
         end;
         Assert
           (abs (C.Cf_Value ([1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2]).Value
                 - F.Sqrt (2.0))
            < 1.0E-6,
            "sqrt approximation");
      end Recurrences;

      procedure Errors is
         T      : C.Integer_Array (1 .. 3) := [others => 99];
         P      : C.Integer_Array (4 .. 6) := [others => 99];
         Q      : C.Integer_Array (7 .. 9) := [others => 99];
         N      : Natural;
         Done   : Boolean;
         Status : C.Outcome;
      begin
         C.Cf_Terms (F.Nan, T (1 .. 0), N, Done, Status);
         Assert
           (Display (Status.Fault) = "invalid input x: must be finite",
            "finite before empty");
         C.Cf_Terms (Real (2.0**62), T (1 .. 0), N, Done, Status);
         Assert (Status.Fault.Name = "terms", "empty before range");
         C.Cf_Terms (Real (2.0**62), T, N, Done, Status);
         Assert
           (Display (Status.Fault)
            = "no value: x is outside the range " & "2^-62 <= |x| < 2^62",
            "range text");
         C.Convergents ([1, 0], P, Q, Status);
         Assert (Status.Fault.Name = "terms", "terms before length");
         C.Convergents ([1], P, Q, Status);
         Assert (Status.Fault.Name = "p", "p before q");
         C.Convergents ([1, 2, Long_Long_Integer'Last], P, Q, Status);
         Assert
           (Display (Status.Fault)
            = "no value: an integer result is outside i64",
            "overflow");
         Assert (P = [1, 3, 99] and Q = [1, 2, 99], "preserve earlier writes");
         C.Convergents ([-1, Long_Long_Integer'Last - 1, 1], P, Q, Status);
         Assert
           (Status.Status = Success and P (6) = Long_Long_Integer'First + 2,
            "negative near limit");
         P := [others => 99];
         C.Convergents
           ([Long_Long_Integer'Last, 1], P (4 .. 5), Q (7 .. 8), Status);
         Assert (Status.Status = Failure and P (5) = 99, "addition overflow");
      end Errors;

      procedure Properties is
      begin
         Dyadics;
         Recurrences;
         Errors;
      end Properties;
   end Checkers;

   package Single is new Checkers (Float);
   package Double is new Checkers (Long_Float);

   --  Given both fixture files, when replayed, then all O and X rows pass.
   procedure Replay (Test : in out Fixture) is
      pragma Unreferenced (Test);
   begin
      Double.Replay_File ("tests/fixtures/cases.tsv", 273);
      Single.Replay_File ("tests/fixtures/cases_f32.tsv", 166);
   end Replay;

   --  Given dyadics and long fractions, when evaluated,
   --  then round trips, recurrences, prefixes and error order hold.
   procedure Properties (Test : in out Fixture) is
      pragma Unreferenced (Test);
      package D renames Ricemath_Expmath.Contfrac_Double;
      package S renames Ricemath_Expmath.Contfrac_Single;
      A           : S.Integer_Array (1 .. 40) := [others => 0];
      B           : D.Integer_Array (1 .. 40) := [others => 0];
      N, M        : Natural;
      Done, Other : Boolean;
      RS          : S.Outcome;
      RD          : D.Outcome;
      X32         : Float;
      pragma Volatile (X32);
   begin
      Single.Properties;
      Double.Properties;
      X32 := 0.1;
      S.Cf_Terms (X32, A, N, Done, RS);
      D.Cf_Terms (Long_Float (X32), B, M, Other, RD);
      Assert
        (RS.Status = Success
         and RD.Status = Success
         and N = M
         and Done = Other,
         "same rounded input");
      for I in 1 .. N loop
         Assert (A (I) = B (I), "f32 equals f64 expansion of same value");
      end loop;
   end Properties;
end Contfrac_Cases;
