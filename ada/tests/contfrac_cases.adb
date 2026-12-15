with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Expmath.Contfrac;
with Ricemath_Expmath.Contfrac_Double;
with Ricemath_Expmath.Contfrac_Single;
with Ricemath_Expmath.Floats;

package body Contfrac_Cases
  with SPARK_Mode => Off
is
   --  Floating-point property and fixture tests.
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Expmath;
   package Rd renames Fixture_Reader;
   package Rp renames Fixture_Replay;
   generic
      type Real is digits <>;
      with package C is new Ricemath_Expmath.Contfrac (Real);
   package Checks is
      procedure Run (Path : String; Expected : Natural);
   end Checks;
   package body Checks is
      package F is new Ricemath_Expmath.Floats (Real);
      use type Real;
      use type C.Integer_Array;
      procedure Row (Item : Rd.Row);
      procedure Row (Item : Rd.Row) is
         Name                 : constant String := Rd.Field (Item, 1);
         Text                 : constant String := Rd.Field (Item, 3);
         I                    : constant Natural :=
           Natural'Value (Rd.Field (Item, 4));
         Args                 : Rd.Row;
         First                : Positive := Text'First;
         Status               : C.Outcome := (Success, No_Value, 0, 0);
         Value                : Rp.Output := (True, 0);
         N                    : Natural;
         Done, Present, Valid : Boolean;
         X                    : Long_Float;
      begin
         if Text /= "-" then
            for J in Text'Range loop
               if Text (J) = ',' then
                  Args.Append (To_Unbounded_String (Text (First .. J - 1)));
                  First := J + 1;
               end if;
            end loop;
            Args.Append (To_Unbounded_String (Text (First .. Text'Last)));
         end if;
         declare
            A : C.Integer_Array (1 .. Natural (Args.Length)) := [others => 0];
         begin
            if Name = "cf_terms" then
               Rd.Parse_Float (Rd.Field (Args, 1), X, Present, Valid);
               Assert (Present and Valid, "float input");
               declare
                  T :
                    C.Integer_Array (1 .. Natural'Value (Rd.Field (Args, 2)));
               begin
                  C.Cf_Terms (Real (X), T, N, Done, Status);
                  if Status.Status = Success then
                     Value :=
                       (True,
                        (if I = 0
                         then Long_Long_Integer (N)
                         elsif I = 1
                         then Boolean'Pos (Done)
                         else T (I - 1)));
                  end if;
               end;
            else
               for J in A'Range loop
                  A (J) := Long_Long_Integer'Value (Rd.Field (Args, J));
               end loop;
               if Name = "convergents" then
                  declare
                     P : C.Integer_Array (1 .. Natural (A (1)));
                     Q : C.Integer_Array (1 .. Natural (A (2)));
                  begin
                     C.Convergents (A (3 .. A'Last), P, Q, Status);
                     if Status.Status = Success then
                        Value :=
                          (True,
                           (if I < P'Length
                            then P (I + 1)
                            else Q (I - P'Length + 1)));
                     end if;
                  end;
               else
                  declare
                     V : constant C.Scalar_Result := C.Cf_Value (A);
                  begin
                     if V.Status = Failure then
                        Status :=
                          (Failure,
                           V.Kind,
                           V.Name_Length,
                           V.Reason_Length,
                           V.Fault);
                     else
                        Value := (False, Long_Float (V.Value));
                     end if;
                  end;
               end if;
            end if;
         end;
         if Rd.Field (Item, 5) = "-" then
            Assert (Status.Status = Success, "success");
            Assert
              (Rp.Check_Value (Value, Item, Long_Float (Real'Model_Epsilon)),
               Name & Rd.Field (Item, 2));
         else
            Assert (Status.Status = Failure, "failure");
            Assert
              ((if Status.Kind = No_Value
                then "NoValue"
                else "InvalidInput:" & Status.Fault.Name)
               = Rd.Field (Item, 5),
               "error kind and name");
         end if;
      end Row;
      procedure Round_Trip (X : Real);
      procedure Round_Trip (X : Real) is
         type Wide is range -(2**127) .. 2**127 - 1;
         T, U   : C.Integer_Array (1 .. 128) := [others => 0];
         N, M   : Natural;
         Done   : Boolean;
         Status : C.Outcome;
      begin
         C.Cf_Terms (X, T, N, Done, Status);
         Assert (Status.Status = Success and Done, "complete");
         Assert (C.Cf_Value (T (1 .. N)).Value = X, "exact round trip");
         Assert (N = 1 or else T (N) >= 2, "canonical");
         declare
            P, Q : C.Integer_Array (1 .. N);
         begin
            C.Convergents (T (1 .. N), P, Q, Status);
            Assert (Status.Status = Success, "convergents");
            Assert (Real (P (N)) / Real (Q (N)) = X, "last convergent");
            for J in 2 .. N loop
               Assert
                 (Wide (P (J))
                  * Wide (Q (J - 1))
                  - Wide (P (J - 1)) * Wide (Q (J))
                  = (if J mod 2 = 0 then 1 else -1),
                  "determinant");
            end loop;
         end;
         C.Cf_Terms (X, U (1 .. 1), M, Done, Status);
         Assert (M = 1 and U (1) = T (1) and Done = (N = 1), "prefix");
      end Round_Trip;
      procedure Run (Path : String; Expected : Natural) is
         Data    : Rd.Table;
         Message : Unbounded_String;
         Count   : Natural := 0;
         type Samples is array (Positive range <>) of Real;
         Ones    : constant C.Integer_Array (1 .. 256) := [others => 1];
         V       : Real := 1.0;
      begin
         Rd.Read (Path, Data, Message);
         Assert (Length (Message) = 0, To_String (Message));
         for Item of Data.Rows loop
            if Rd.Field (Item, 1) in "cf_terms" | "cf_value" | "convergents"
            then
               Row (Item);
               Count := Count + 1;
            end if;
         end loop;
         Assert (Count = Expected + 221 + 11, "all fixture rows");
         for E in -62 .. 61 loop
            for Mantissa of
              Samples'
                ([1.0,
                  1.0 + Real'Model_Epsilon,
                  Real (Long_Float'(4.0 / 3.0)),
                  2.0 - 2.0 * Real'Model_Epsilon,
                  2.0 - Real'Model_Epsilon])
            loop
               Round_Trip (Real'Scaling (Mantissa, E));
               Round_Trip (-Real'Scaling (Mantissa, E));
            end loop;
         end loop;
         for X of
           Samples'
             ([Real (Long_Float'(3.141592653589793)),
               Real (Long_Float'(2.718281828459045)),
               Real (Long_Float'(1.4142135623730951)),
               0.1,
               -0.3,
               123_456.789,
               -2.75,
               -0.0])
         loop
            Round_Trip (X);
         end loop;
         for J in 2 .. Ones'Length loop
            V := 1.0 + 1.0 / V;
         end loop;
         Assert (C.Cf_Value (Ones).Value = V, "overflow fallback");
         Assert
           (abs (C.Cf_Value ([1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2]).Value
                 - F.Sqrt (2.0))
            < 1.0E-6,
            "sqrt approximation");
      end Run;
   end Checks;
   package Single is new Checks (Float, Ricemath_Expmath.Contfrac_Single);
   package Double is new Checks (Long_Float, Ricemath_Expmath.Contfrac_Double);
   --  Given both fixture sets, when replayed, then all rows and properties pass.
   procedure Replay (Test : in out Fixture) is
      pragma Unreferenced (Test);
   begin
      Double.Run ("tests/fixtures/cases.tsv", 273);
      Single.Run ("tests/fixtures/cases_f32.tsv", 166);
   end Replay;
end Contfrac_Cases;
