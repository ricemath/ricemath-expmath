with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Expmath.Pade_Approximants;

package body Pade_Cases is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Expmath;
   package P is new Ricemath_Expmath.Pade_Approximants (Real);
   package Rd renames Fixture_Reader;
   package Rp renames Fixture_Replay;
   use type P.Real_Array;
   subtype Vec is P.Real_Array;
   procedure Check (OK : Boolean);
   procedure Check (OK : Boolean) is
   begin
      Assert (OK, "Pade law or input check");
   end Check;
   procedure Row (Item : Rd.Row);
   procedure Row (Item : Rd.Row) is
      Fn    : constant String := Rd.Field (Item, 1);
      Args  : constant Rd.Row := Rd.Split (Rd.Field (Item, 3), ',');
      A     : constant Vec :=
        [for V of Args => Real (Rp.Number (To_String (V)))];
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
         Check
           (Error = "-"
            and then Rp.Check_Value
                       ((False, Long_Float (Got)),
                        Item,
                        Long_Float (Real'Model_Epsilon)));
      else
         Check
           ((if R.Kind = No_Value
             then Error in "NoValue" | "no_value"
             else
               Error = "InvalidInput:" & R.Fault.Name
               or else Error = "invalid:" & R.Fault.Name));
         if R.Kind = Invalid_Input then
            Check ((for all V of Vec'(N & D & W & O) => V = 7.0));
         end if;
      end if;
   end Row;
   --  Given all fixture rows, when replayed, then values and errors match.
   procedure Replay (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Data    : Rd.Table;
      Message : Unbounded_String;
      Count   : Natural := 0;
      N, D    : Vec (1 .. 1) := [7.0];
      W       : Vec (1 .. 0);
      R       : P.Outcome;
      Suffix  : constant String :=
        (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
   begin
      P.Pade ([], N (1 .. 0), D (1 .. 0), W, R);
      Check (R.Status = Failure and then R.Fault.Name = "num");
      P.Pade ([], N, D (1 .. 0), W, R);
      Check (R.Status = Failure and then R.Fault.Name = "den");
      Check (N = [7.0] and then D = [7.0]);
      Check (P.Pade_Eval ([], [], 0.0).Status = Failure);
      for Base of Rd.Split ("tests/fixtures/cases,tests/data/series", ',') loop
         Rd.Read (To_String (Base) & Suffix, Data, Message);
         Check (Length (Message) = 0);
         for Item of Data.Rows loop
            if Rd.Field (Item, 1) in "pade" | "pade_eval"
              or else To_String (Base) = "tests/data/series"
            then
               Row (Item);
               Count := Count + 1;
            end if;
         end loop;
      end loop;
      Check (Count = 524);
   end Replay;
end Pade_Cases;
