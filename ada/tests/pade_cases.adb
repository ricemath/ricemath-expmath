with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Expmath.Pade_Approximants;
with Ricemath_Expmath.Pade_Double;
with Ricemath_Expmath.Floats;

package body Pade_Cases is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Expmath;
   package P is new Ricemath_Expmath.Pade_Approximants (Real);
   package Math is new Ricemath_Expmath.Floats (Real);
   package Q renames Ricemath_Expmath.Pade_Double;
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
   --  Given series, when approximated, then polynomial and residual laws hold.
   procedure Properties (Test : in out Fixture) is
      pragma Unreferenced (Test);
      C : Vec (0 .. 6) := [others => 1.0];
      N : Vec (0 .. 3);
      D : Vec (0 .. 3);
      W : Vec (1 .. 14) := [others => Math.Nan];
      R : P.Outcome;
      S : Real;
   begin
      for I in 1 .. 6 loop
         C (I) := C (I - 1) / Real (I);
      end loop;
      P.Pade (C, N, D (0 .. 0), W (1 .. 0), R);
      Check (R.Status = Success and then N = C (0 .. 3));
      Check (D (0) = 1.0);
      P.Pade ([1.0, 1.0], N (0 .. 0), D (0 .. 1), W, R);
      Check
        (R.Status = Success
         and then N (0) = 1.0
         and then D (0 .. 1) = [1.0, -1.0]);
      P.Pade (C, N, D, W, R);
      Check (R.Status = Success);
      for I in 0 .. 6 loop
         S := 0.0;
         for J in 0 .. Natural'Min (I, 3) loop
            S := S + D (J) * C (I - J);
         end loop;
         Check
           (abs (S - (if I <= 3 then N (I) else 0.0))
            < 64.0 * Real'Model_Epsilon);
      end loop;
      declare
         V : constant P.Scalar_Result := P.Pade_Eval (N, D, 0.1);
      begin
         Check
           (V.Status = Success
            and then abs (V.Value - Math.Exp (0.1))
                     <= Real'Max (1.0E-9, 8.0 * Real'Model_Epsilon));
      end;
      C := [1.0, 0.0, 1.0, 2.0, 3.0, Math.Nan, Math.Nan];
      P.Pade (C, N (1 .. 3), D (1 .. 3), W, R);
      Check (R.Status = Success);
      for I in 0 .. 4 loop
         S := 0.0;
         for J in 0 .. Natural'Min (I, 2) loop
            S := S + D (1 + J) * C (I - J);
         end loop;
         Check
           (abs (S - (if I <= 2 then N (1 + I) else 0.0))
            < 64.0 * Real'Model_Epsilon);
      end loop;
      Check (Math.Is_Nan (W (13)) and then Math.Is_Nan (W (14)));
   end Properties;
   --  Given log1p, when both real types run, then their coefficients agree.
   procedure Types_Agree (Test : in out Fixture) is
      pragma Unreferenced (Test);
      C        : constant Q.Real_Array := [0.0, 1.0, -0.5, 1.0 / 3.0, -0.25];
      F        : constant Vec := [for V of C => Real (V)];
      N, D     : Vec (0 .. 2);
      W        : Vec (1 .. 6);
      N64, D64 : Q.Real_Array (0 .. 2);
      W64      : Q.Real_Array (1 .. 6);
      R        : P.Outcome;
      R64      : Q.Outcome;
   begin
      P.Pade (F, N, D, W, R);
      Q.Pade (C, N64, D64, W64, R64);
      Check (R.Status = Success and then R64.Status = Success);
      for I in N'Range loop
         Check (abs (Long_Float (N (I)) - N64 (I)) <= 1.0E-5 * abs N64 (I));
         Check (abs (Long_Float (D (I)) - D64 (I)) <= 1.0E-5 * abs D64 (I));
      end loop;
      for X of Vec'[-0.25, 0.125, 0.5] loop
         declare
            A : constant P.Scalar_Result := P.Pade_Eval (N, D, X);
            B : constant Q.Scalar_Result :=
              Q.Pade_Eval (N64, D64, Long_Float (X));
         begin
            Check
              (A.Status = Success
               and then B.Status = Success
               and then abs (Long_Float (A.Value) - Long_Float (B.Value))
                        <= 1.0E-5 * abs Long_Float (B.Value));
         end;
      end loop;
   end Types_Agree;
   --  Given invalid inputs, when called, then checks precede all writes.
   procedure Checks (Test : in out Fixture) is
      pragma Unreferenced (Test);
      N : Vec (1 .. 2) := [others => 7.0];
      D : Vec (3 .. 4) := [others => 8.0];
      W : Vec (5 .. 6) := [others => 9.0];
      R : P.Outcome;
      procedure Expect (Name, Reason : String);
      procedure Expect (Name, Reason : String) is
      begin
         Check
           (R.Status = Failure
            and then R.Kind = Invalid_Input
            and then R.Fault.Name = Name
            and then R.Fault.Reason = Reason);
         Check
           (N = [7.0, 7.0] and then D = [8.0, 8.0] and then W = [9.0, 9.0]);
      end Expect;
      procedure Eval (A, B : Vec; X : Real; Name : String);
      procedure Eval (A, B : Vec; X : Real; Name : String) is
         V : constant P.Scalar_Result := P.Pade_Eval (A, B, X);
      begin
         Check (V.Status = Failure);
         Check
           ((if Name = "NoValue"
             then V.Kind = No_Value
             else V.Kind = Invalid_Input and then V.Fault.Name = Name));
      end Eval;
   begin
      P.Pade ([], N (1 .. 0), D (3 .. 2), W, R);
      Expect ("num", "must not be empty");
      P.Pade ([], N, D (3 .. 2), W, R);
      Expect ("den", "must not be empty");
      P.Pade ([Math.Nan], N, D, W (5 .. 4), R);
      Expect ("c", "too few coefficients");
      P.Pade ([1.0, Math.Infinity, 1.0], N, D, W (5 .. 4), R);
      Expect ("c", "must be finite");
      P.Pade ([1.0, 1.0, 0.5], N, D, W (5 .. 5), R);
      Expect ("work", "too short");
      P.Pade ([1.0, 0.0, -0.5], N, D, W, R);
      Check
        (R.Status = Failure
         and then R.Kind = No_Value
         and then R.Fault.Reason = "singular system");
      Eval ([], [], Math.Nan, "num");
      Eval ([Math.Nan], [], Math.Nan, "num");
      Eval ([1.0], [], Math.Nan, "den");
      Eval ([1.0], [Math.Infinity], Math.Nan, "den");
      Eval ([1.0], [1.0], Math.Nan, "x");
      Eval ([1.0], [1.0, -1.0], 1.0, "NoValue");
      Eval ([1.0], [-0.0], 0.0, "NoValue");
      Eval ([Real'Last, Real'Last], [1.0], 2.0, "NoValue");
      P.Pade ([Real'Model_Small, Real'Last], N (1 .. 1), D, W, R);
      Check (R.Status = Failure and then R.Kind = No_Value);
   end Checks;
   --  Given series, when filled, then identities and unused tails hold.
   procedure Series_Properties (Test : in out Fixture) is
      pragma Unreferenced (Test);
      F, G : Vec (0 .. 31) := [others => 0.0];
      R    : P.Outcome;
   begin
      for Size of Rd.Split ("1,8,16,32", ',') loop
         declare
            Last : constant Natural := Natural'Value (To_String (Size)) - 1;
         begin
            F := [others => 0.0];
            F (0) := 1.0;
            F (1) := -1.0;
            P.Series_Reciprocal (F, G (0 .. Last), R);
            Check
              (R.Status = Success
               and then (for all V of G (0 .. Last) => V = 1.0));
            F := [others => 0.0];
            P.Series_Exp (F, G (0 .. Last), R);
            Check
              (R.Status = Success
               and then G (0) = 1.0
               and then (for all V of G (1 .. Last) => V = 0.0));
            F (0) := 1.0;
            P.Series_Log (F, G (0 .. Last), R);
            Check
              (R.Status = Success
               and then (for all V of G (0 .. Last) => V = 0.0));
         end;
      end loop;
      for How in 1 .. 3 loop
         for Used in Boolean loop
            G := [others => 7.0];
            F (0 .. 2) := [1.0, (if Used then Math.Nan else 0.0), Math.Nan];
            case How is
               when 1 =>
                  P.Series_Reciprocal (F, G (0 .. 1), R);

               when 2 =>
                  P.Series_Exp (F, G (0 .. 1), R);

               when 3 =>
                  P.Series_Log (F, G (0 .. 1), R);
            end case;
            if Used then
               Check
                 (R.Status = Failure
                  and then R.Kind = Invalid_Input
                  and then R.Fault.Name = "f"
                  and then (for all V of G => V = 7.0));
            else
               Check
                 (R.Status = Success
                  and then (for all V of G (2 .. 31) => V = 7.0));
            end if;
         end loop;
      end loop;
   end Series_Properties;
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
