with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Expmath.Pade_Approximants;
with Ricemath_Expmath.Floats;

package body Pade_Cases
  with SPARK_Mode => Off
is
   --  Floating-point fixture and property tests.
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Expmath;
   package P is new Ricemath_Expmath.Pade_Approximants (Real);
   package F is new Ricemath_Expmath.Floats (Real);
   package Rd renames Fixture_Reader;
   use type P.Real_Array;
   subtype Vec is P.Real_Array;
   type Natural_Array is array (Positive range <>) of Natural;
   procedure Series
     (Fn : String; Input : Vec; Output : in out Vec; R : out P.Outcome);
   procedure Row (Item : Rd.Row);
   procedure File (Path : String; Expected : Natural);
   procedure Residual (C : Vec; N, D : Positive);
   procedure Evaluation_Checks;
   procedure Cross_Types;

   procedure Series
     (Fn : String; Input : Vec; Output : in out Vec; R : out P.Outcome) is
   begin
      if Fn = "series_reciprocal" then
         P.Series_Reciprocal (Input, Output, R);
      elsif Fn = "series_exp" then
         P.Series_Exp (Input, Output, R);
      else
         P.Series_Log (Input, Output, R);
      end if;
   end Series;

   procedure Row (Item : Rd.Row) is
      Fn             : constant String := Rd.Field (Item, 1);
      Args           : constant Rd.Row := Rd.Split (Rd.Field (Item, 3), ',');
      A              : Vec (0 .. Natural (Args.Length) - 1);
      R              : P.Outcome;
      Got            : Real := 0.0;
      X              : Long_Float;
      Present, Valid : Boolean;
      I              : constant Natural := Natural'Value (Rd.Field (Item, 4));
      Expected       : constant String := Rd.Field (Item, 5);
   begin
      for J in A'Range loop
         Rd.Parse_Float (Rd.Field (Args, J + 1), X, Present, Valid);
         Assert (Present and Valid, "valid argument");
         A (J) := Real (X);
      end loop;
      if Fn = "pade" then
         declare
            N : Vec (0 .. Natural (A (0)));
            D : Vec (0 .. Natural (A (1)));
            W : Vec (1 .. Natural (A (2)));
         begin
            P.Pade (A (3 .. A'Last), N, D, W, R);
            if R.Status = Success then
               Got := (if I < N'Length then N (I) else D (I - N'Length));
            end if;
         end;
      elsif Fn = "pade_eval" then
         declare
            L : constant Natural := Natural (A (0));
            M : constant Natural := Natural (A (1));
         begin
            R :=
              P.Outcome
                (P.Pade_Eval
                   (A (2 .. 2 + L), A (3 + L .. 3 + L + M), A (4 + L + M)));
            if R.Status = Success then
               Got := R.Value;
            end if;
         end;
      else
         declare
            Output : Vec (0 .. Integer (A (0)) - 1) := [others => 7.0];
         begin
            Series (Fn, A (1 .. A'Last), Output, R);
            if R.Status = Success then
               Got := Output (I);
            end if;
         end;
      end if;
      if R.Status = Success then
         Assert
           (Expected = "-"
            and then Fixture_Replay.Check_Value
                       ((False, Long_Float (Got)),
                        Item,
                        Long_Float (Real'Model_Epsilon)),
            Fn & " " & Rd.Field (Item, 2) & " " & I'Image);
      else
         Assert
           ((if R.Kind = No_Value
             then Expected in "NoValue" | "no_value"
             else
               Expected = "InvalidInput:" & R.Fault.Name
               or else Expected = "invalid:" & R.Fault.Name),
            Fn & " " & Rd.Field (Item, 2) & " " & Display (R.Fault));
      end if;
   end Row;

   procedure File (Path : String; Expected : Natural) is
      Data          : Rd.Table;
      Message       : Unbounded_String;
      Count, Errors : Natural := 0;
   begin
      Rd.Read (Path, Data, Message);
      Assert (Length (Message) = 0, To_String (Message));
      for Item of Data.Rows loop
         if Rd.Field (Item, 1)
            in "pade"
             | "pade_eval"
             | "series_reciprocal"
             | "series_exp"
             | "series_log"
         then
            Row (Item);
            Count := Count + 1;
            if Rd.Field (Item, 5) /= "-" then
               Errors := Errors + 1;
            end if;
         end if;
      end loop;
      Assert (Count = Expected, "all fixture rows: " & Count'Image);
      Assert (Errors = (if Expected = 101 then 8 else 30), "error rows");
   end File;

   --  Given both fixture sets, when replayed, then all O and X bounds pass.
   procedure Replay (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Suffix : constant String :=
        (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
   begin
      File ("tests/fixtures/cases" & Suffix, 101);
      File ("tests/data/series" & Suffix, 423);
   end Replay;

   procedure Residual (C : Vec; N, D : Positive) is
      Num  : Vec (3 .. N + 2) := [others => 0.0];
      Den  : Vec (7 .. D + 6) := [others => 0.0];
      Size : constant Natural := (D - 1) * D;
      Work : Vec (0 .. Size + 1) := [others => F.Nan];
      R    : P.Outcome;
      Sum  : Real;
   begin
      P.Pade (C, Num, Den, Work, R);
      Assert (R.Status = Success, "construct");
      for I in 0 .. N + D - 2 loop
         Sum := 0.0;
         for J in 0 .. Natural'Min (I, D - 1) loop
            Sum := Sum + Den (7 + J) * C (C'First + I - J);
         end loop;
         if I < N then
            Sum := Sum - Num (3 + I);
         end if;
         Assert (abs Sum < 64.0 * Real'Model_Epsilon, "series residual");
      end loop;
      Assert
        (F.Is_Nan (Work (Size)) and F.Is_Nan (Work (Size + 1)), "unused work");
      if D = 1 then
         Assert
           (Num = C (C'First .. C'First + N - 1) and Den (7) = 1.0,
            "polynomial");
      elsif D = 2 then
         Assert (Num (3) = 1.0 and Den = [1.0, -1.0], "geometric");
      elsif D = 4 then
         Assert
           (abs (P.Pade_Eval (Num, Den, 0.1).Value - F.Exp (0.1))
            < Real'Max (1.0E-9, 4.0 * Real'Model_Epsilon),
            "exp value");
      end if;
   end Residual;

   --  Given series, when approximated, then defining identities hold.
   procedure Properties (Test : in out Fixture) is
      pragma Unreferenced (Test);
      C    : Vec (0 .. 6) := [others => 1.0];
      R    : P.Outcome;
      Num  : Vec (0 .. 1);
      Den  : Vec (0 .. 2);
      Work : Vec (0 .. 5);
   begin
      for K in 1 .. 6 loop
         C (K) := C (K - 1) / Real (K);
      end loop;
      Cross_Types;
      Residual (C, 5, 1);
      Residual ([1.0, 1.0], 1, 2);
      Residual (C, 4, 4);
      Residual ([1.0, 0.0, 1.0, 2.0, 3.0, F.Nan], 3, 3);
      P.Pade ([1.0, 1.0, 2.0, 3.0], Num, Den, Work, R);
      Assert
        (R.Status = Success
         and Num = [1.0, 0.0]
         and Den = [1.0, -1.0, -1.0]
         and Work = [2.0, 1.0, -3.0, 0.0, 0.5, -0.5],
         "pivot swap");
      P.Pade ([2.0, 1.0, 1.0, 3.0], Num, Den, Work, R);
      Assert
        (R.Status = Success and Work = [1.0, 2.0, -1.0, 0.0, -1.0, -2.0],
         "pivot tie");
      for N of Natural_Array'([1, 8, 16, 32]) loop
         declare
            Input, Output : Vec (1 .. N) := [others => 0.0];
         begin
            Input (1) := 1.0;
            if N > 1 then
               Input (2) := -1.0;
            end if;
            P.Series_Reciprocal (Input, Output, R);
            Assert
              (R.Status = Success and (for all V of Output => V = 1.0),
               "reciprocal");
            Input := [others => 0.0];
            P.Series_Exp (Input, Output, R);
            Assert
              (R.Status = Success
               and Output (1) = 1.0
               and (for all J in 2 .. N => Output (J) = 0.0),
               "exp");
            Input (1) := 1.0;
            P.Series_Log (Input, Output, R);
            Assert
              (R.Status = Success and (for all V of Output => V = 0.0), "log");
         end;
      end loop;
   end Properties;

   procedure Evaluation_Checks is
      R : P.Outcome;
   begin
      for K in 1 .. 8 loop
         R :=
           P.Outcome
             ((case K is
                 when 1      => P.Pade_Eval ([], [], F.Nan),
                 when 2      => P.Pade_Eval ([0 => F.Nan], [], F.Nan),
                 when 3      => P.Pade_Eval ([0 => 1.0], [], F.Nan),
                 when 4      =>
                   P.Pade_Eval ([0 => 1.0], [0 => F.Infinity], F.Nan),
                 when 5      => P.Pade_Eval ([0 => 1.0], [0 => 1.0], F.Nan),
                 when 6      => P.Pade_Eval ([0 => 1.0], [1.0, -1.0], 1.0),
                 when 7      => P.Pade_Eval ([0 => 1.0], [0 => -0.0], 0.0),
                 when others =>
                   P.Pade_Eval ([Real'Last, Real'Last], [0 => 1.0], 2.0)));
         Assert
           (R.Status = Failure
            and then (if K > 5
                      then R.Kind = No_Value
                      else
                        R.Kind = Invalid_Input
                        and then R.Fault.Name
                                 = (if K < 3
                                    then "num"
                                    elsif K < 5
                                    then "den"
                                    else "x")),
            "evaluation checks");
      end loop;
   end Evaluation_Checks;

   procedure Cross_Types is
      package D is new Ricemath_Expmath.Pade_Approximants (Long_Float);
      C      : constant D.Real_Array := [0.0, 1.0, -0.5, 1.0 / 3.0, -0.25];
      Input  : constant Vec := [for V of C => Real (V)];
      N, Q   : Vec (0 .. 2);
      W      : Vec (1 .. 6);
      ND, QD : D.Real_Array (0 .. 2);
      WD     : D.Real_Array (1 .. 6);
      R      : P.Outcome;
      RD     : D.Outcome;
      A, B   : Long_Float;
   begin
      D.Pade (C, ND, QD, WD, RD);
      P.Pade (Input, N, Q, W, R);
      Assert (R.Status = Success and RD.Status = Success, "log1p build");
      for J in N'Range loop
         Assert
           (abs (Long_Float (N (J)) - ND (J)) <= 1.0E-5 * abs ND (J)
            and abs (Long_Float (Q (J)) - QD (J)) <= 1.0E-5 * abs QD (J),
            "log1p coefficient types agree");
      end loop;
      for X of Vec'([-0.25, 0.125, 0.5]) loop
         A := D.Pade_Eval (ND, QD, Long_Float (X)).Value;
         B := Long_Float (P.Pade_Eval (N, Q, X).Value);
         Assert (abs (A - B) <= 1.0E-5 * abs A, "log1p value types agree");
      end loop;
   end Cross_Types;

   --  Given invalid inputs, when called, then errors precede output writes.
   procedure Validation (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Num  : Vec (0 .. 1) := [others => 7.0];
      Den  : Vec (0 .. 1) := [others => 8.0];
      Work : Vec (0 .. 1) := [others => 9.0];
      R    : P.Outcome;
   begin
      for K in 1 .. 5 loop
         case K is
            when 1 =>
               P.Pade ([], Num (1 .. 0), Den (1 .. 0), Work, R);

            when 2 =>
               P.Pade ([], Num, Den (1 .. 0), Work, R);

            when 3 =>
               P.Pade ([F.Nan], Num, Den, Work (1 .. 0), R);

            when 4 =>
               P.Pade ([1.0, F.Infinity, 1.0], Num, Den, Work, R);

            when 5 =>
               P.Pade ([1.0, 1.0, 0.5], Num, Den, Work (0 .. 0), R);
         end case;
         Assert
           (R.Status = Failure
            and then R.Kind = Invalid_Input
            and then R.Fault.Name
                     = (case K is
                          when 1      => "num",
                          when 2      => "den",
                          when 5      => "work",
                          when others => "c"),
            "check order");
         Assert
           (Num = [7.0, 7.0] and Den = [8.0, 8.0] and Work = [9.0, 9.0],
            "unchanged outputs");
      end loop;
      P.Pade ([1.0, 0.0, -0.5], Num, Den, Work, R);
      Assert (R.Status = Failure and R.Kind = No_Value, "singular");
      Evaluation_Checks;
      P.Pade
        ([Real (2.0**(Real'Machine_Emin - 1)), Real'Last],
         Num (0 .. 0),
         Den,
         Work,
         R);
      Assert
        (R.Status = Failure and R.Kind = No_Value, "coefficient overflow");
      for Fn of Rd.Split ("series_reciprocal,series_exp,series_log", ',') loop
         Num := [others => 7.0];
         Series (To_String (Fn), [1.0, F.Nan], Num, R);
         Assert
           (R.Status = Failure
            and then R.Fault.Name = "f"
            and then Num = [7.0, 7.0],
            "series validation");
         Series (To_String (Fn), [1.0, 0.0, F.Nan], Num, R);
         Assert (R.Status = Success, "series unused input");
         Series (To_String (Fn), [0 => 1.0], Den (0 .. 0), R);
         Assert (R.Status = Success and Num (0) = Den (0), "series prefix");
      end loop;
   end Validation;
end Pade_Cases;
