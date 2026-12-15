with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Expmath.Contfrac;

package body Contfrac_Cases is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Expmath;
   package Rd renames Fixture_Reader;
   package Rp renames Fixture_Replay;

   generic
      type Real is digits <>;
   procedure Replay_Type (Path : String; Expected_Terms : Natural);

   procedure Replay_Type (Path : String; Expected_Terms : Natural) is
      package C is new Ricemath_Expmath.Contfrac (Real);
      Data    : Rd.Table;
      Message : Unbounded_String;
      Counts  : array (1 .. 3) of Natural := [others => 0];
      Errors  : array (1 .. 3) of Natural := [others => 0];
      Args    : Rd.Row;
      procedure Split (Text : String);
      procedure Check_Row (Row : Rd.Row; Fn : Positive);
      procedure Split (Text : String) is
         First : Positive := Text'First;
      begin
         Args.Clear;
         if Text = "-" then
            return;
         end if;
         for I in Text'Range loop
            if Text (I) = ',' then
               Args.Append (To_Unbounded_String (Text (First .. I - 1)));
               First := I + 1;
            end if;
         end loop;
         Args.Append (To_Unbounded_String (Text (First .. Text'Last)));
      end Split;
      procedure Check_Row (Row : Rd.Row; Fn : Positive) is
         Index          : constant Natural :=
           Natural'Value (Rd.Field (Row, 4));
         N              : Natural := 0;
         Done           : Boolean := False;
         Status         : C.Outcome;
         Value          : Rp.Output := (True, 0);
         L              : constant Natural := Natural (Args.Length);
         A              : C.Integer_Array (1 .. L);
         X              : Long_Float;
         Present, Valid : Boolean;
      begin
         if Fn = 1 then
            Rd.Parse_Float (Rd.Field (Args, 1), X, Present, Valid);
            Assert (Present and Valid, "input float");
            declare
               T : C.Integer_Array (1 .. Natural'Value (Rd.Field (Args, 2)));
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
         else
            for I in A'Range loop
               A (I) := Long_Long_Integer'Value (Rd.Field (Args, I));
            end loop;
            if Fn = 2 then
               declare
                  P : C.Integer_Array (1 .. Natural (A (1)));
                  Q : C.Integer_Array (1 .. Natural (A (2)));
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
                     Status := C.Failed (V.Fault);
                  else
                     Value := (False, Long_Float (V.Value));
                  end if;
               end;
            end if;
         end if;
         if Rd.Field (Row, 5) = "-" then
            Assert (Status.Status = Success, Rd.Field (Row, 2) & " status");
            Assert
              (Rp.Check_Value (Value, Row, Long_Float (Real'Model_Epsilon)),
               Rd.Field (Row, 1) & " " & Rd.Field (Row, 2) & Index'Image);
         else
            Errors (Fn) := Errors (Fn) + 1;
            Assert (Status.Status = Failure, "expected failure");
            Assert
              ((if Status.Kind = No_Value
                then "NoValue"
                else "InvalidInput:" & Status.Fault.Name)
               = Rd.Field (Row, 5),
               "error kind and input name");
         end if;
      end Check_Row;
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
               Split (Rd.Field (Row, 3));
               Counts (Fn) := Counts (Fn) + 1;
               Check_Row (Row, Fn);
            end if;
         end;
      end loop;
      Assert (Counts = [Expected_Terms, 221, 11], "replayed every row");
      Assert (Errors = [6, 7, 3], "replayed every error row");
   end Replay_Type;

   --  Given both fixture files, when replayed, then all O and X rows pass.
   procedure Replay (Test : in out Fixture) is
      pragma Unreferenced (Test);
      procedure Single is new Replay_Type (Float);
      procedure Double is new Replay_Type (Long_Float);
   begin
      Double ("tests/fixtures/cases.tsv", 273);
      Single ("tests/fixtures/cases_f32.tsv", 166);
   end Replay;

   generic
      type Real is digits <>;
   procedure Check_Properties;

   procedure Check_Properties is
      package C is new Ricemath_Expmath.Contfrac (Real);
      use type C.Integer_Array;
      type Real_Array is array (Positive range <>) of Real;
      type Wide is range -(2**127) .. 2**127 - 1;
      T, U        : C.Integer_Array (1 .. 128) := [others => 0];
      N, M        : Natural;
      Done, Other : Boolean;
      Status      : C.Outcome;
      procedure Round_Trip (X : Real);
      procedure Round_Trip (X : Real) is
      begin
         C.Cf_Terms (X, T, N, Done, Status);
         Assert (Status.Status = Success and Done, "full expansion");
         Assert (C.Cf_Value (T (1 .. N)).Value = X, "exact dyadic round trip");
      end Round_Trip;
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
               Round_Trip (X);
               Round_Trip (-X);
            end;
         end loop;
      end loop;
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
         Round_Trip (X);
         declare
            P, Q : C.Integer_Array (1 .. N);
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
      C.Cf_Terms (Real (Long_Float'(3.141592653589793)), T, N, Done, Status);
      C.Cf_Terms
        (Real (Long_Float'(3.141592653589793)), U (1 .. 5), M, Other, Status);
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
      Round_Trip (-0.0);
   end Check_Properties;

   --  Given dyadics and long fractions, when evaluated,
   --  then exact round trips and the backward recurrence hold.
   procedure Properties (Test : in out Fixture) is
      pragma Unreferenced (Test);
      procedure Single is new Check_Properties (Float);
      procedure Double is new Check_Properties (Long_Float);
   begin
      Single;
      Double;
   end Properties;
end Contfrac_Cases;
