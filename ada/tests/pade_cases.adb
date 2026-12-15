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
   function Number (Text : String) return Real;
   function Number (Text : String) return Real is
      X              : Long_Float;
      Present, Valid : Boolean;
   begin
      Rd.Parse_Float (Text, X, Present, Valid);
      Assert (Present and Valid, "argument");
      return Real (X);
   end Number;
   procedure Row (Item : Rd.Row);
   procedure Row (Item : Rd.Row) is
      Fn    : constant String := Rd.Field (Item, 1);
      Args  : constant Rd.Row := Rd.Split (Rd.Field (Item, 3), ',');
      A     : constant Vec := [for V of Args => Number (To_String (V))];
      L     : constant Natural := Natural (A (0));
      M     : constant Natural :=
        (if Fn in "pade" | "pade_eval" then Natural (A (1)) else 0);
      N     : Vec (0 .. L) := [others => 7.0];
      D     : Vec (0 .. M) := [others => 7.0];
      W     : Vec (1 .. (if Fn = "pade" then Natural (A (2)) else 0)) :=
        [others => 7.0];
      O     : Vec (1 .. L) := [others => 7.0];
      R     : P.Outcome;
      Got   : Real;
      I     : constant Natural := Natural'Value (Rd.Field (Item, 4));
      Error : constant String := Rd.Field (Item, 5);
   begin
      if Fn = "pade" then
         P.Pade (A (3 .. A'Last), N, D, W, R);
      elsif Fn = "pade_eval" then
         R :=
           P.Outcome
             (P.Pade_Eval
                (A (2 .. 2 + L), A (3 + L .. 3 + L + M), A (4 + L + M)));
      elsif Fn = "series_reciprocal" then
         P.Series_Reciprocal (A (1 .. A'Last), O, R);
      elsif Fn = "series_exp" then
         P.Series_Exp (A (1 .. A'Last), O, R);
      else
         P.Series_Log (A (1 .. A'Last), O, R);
      end if;
      if R.Status = Success then
         Got :=
           (if Fn = "pade"
            then (if I <= L then N (I) else D (I - L - 1))
            elsif Fn = "pade_eval"
            then R.Value
            else O (I + 1));
         Assert
           (Error = "-"
            and then Fixture_Replay.Check_Value
                       ((False, Long_Float (Got)),
                        Item,
                        Long_Float (Real'Model_Epsilon)),
            Fn & Rd.Field (Item, 2));
      else
         Assert
           ((if R.Kind = No_Value
             then Error in "NoValue" | "no_value"
             else
               Error = "InvalidInput:" & R.Fault.Name
               or else Error = "invalid:" & R.Fault.Name),
            Fn & Rd.Field (Item, 2));
         if R.Kind = Invalid_Input then
            Assert
              ((for all V of Vec'(N & D & W & O) => V = 7.0), "no writes");
         end if;
      end if;
   end Row;

   --  Given both precisions, replay every row against O, X and error names.
   procedure Replay (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Data    : Rd.Table;
      Message : Unbounded_String;
      Count   : Natural := 0;
      Suffix  : constant String :=
        (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
   begin
      for Base of Rd.Split ("tests/fixtures/cases,tests/data/series", ',') loop
         Rd.Read (To_String (Base) & Suffix, Data, Message);
         Assert (Length (Message) = 0, To_String (Message));
         for Item of Data.Rows loop
            if Rd.Field (Item, 1) in "pade" | "pade_eval"
              or else To_String (Base) = "tests/data/series"
            then
               Row (Item);
               Count := Count + 1;
            end if;
         end loop;
      end loop;
      Assert (Count = 524, "all rows");
   end Replay;

   --  Given a pivot swap and unused tails, Q*c-P has zero residual.
   procedure Properties (Test : in out Fixture) is
      pragma Unreferenced (Test);
      C    : constant Vec := [1.0, 0.0, 1.0, 2.0, 3.0, F.Nan];
      N, D : Vec (0 .. 2);
      W    : Vec (0 .. 7) := [others => F.Nan];
      R    : P.Outcome;
      S    : Real;
   begin
      P.Pade (C, N, D, W, R);
      Assert (R.Status = Success, "pivot swap");
      for I in 0 .. 4 loop
         S := 0.0;
         for J in 0 .. Natural'Min (I, 2) loop
            S := S + D (J) * C (I - J);
         end loop;
         Assert
           (abs (S - (if I < 3 then N (I) else 0.0))
            < 64.0 * Real'Model_Epsilon,
            "residual");
      end loop;
      Assert (F.Is_Nan (W (6)) and F.Is_Nan (W (7)), "unused work");
   end Properties;

   --  Given invalid empty buffers, checks precede writes and name the input.
   procedure Validation (Test : in out Fixture) is
      pragma Unreferenced (Test);
      N, D, W : Vec (1 .. 0);
      R       : P.Outcome;
   begin
      P.Pade ([], N, D, W, R);
      Assert (R.Status = Failure and then R.Fault.Name = "num", "empty");
      R := P.Outcome (P.Pade_Eval ([], [], F.Nan));
      Assert (R.Status = Failure and then R.Fault.Name = "num", "order");
   end Validation;
end Pade_Cases;
