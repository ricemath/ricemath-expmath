with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Expmath.Floats;
with Ricemath_Expmath.Rational;

package body Rational_Cases is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Expmath;
   package Rd renames Fixture_Reader;
   package Rp renames Fixture_Replay;
   package Q is new Ricemath_Expmath.Rational (Real);
   use Q;
   package FF is new Ricemath_Expmath.Floats (Real);
   subtype I64 is Long_Long_Integer;

   function Img (V : I64) return String
   is (Ada.Strings.Fixed.Trim (V'Image, Ada.Strings.Both));

   function Is_Fault (R : Fraction_Result; Name : String) return Boolean
   is (R.Status = Failure
       and then R.Kind = Invalid_Input
       and then R.Fault.Name = Name);

   function Is_Fraction
     (R : Fraction_Result; P : I64; D : Unsigned_32) return Boolean
   is (R.Status = Success
       and then R.Value.Numerator = P
       and then R.Value.Denominator = D);

   --  B is A with the numerator negated.
   function Mirror (A, B : Fraction_Result) return Boolean
   is (A.Status = Success
       and then Is_Fraction (B, -A.Value.Numerator, A.Value.Denominator));

   function Is_No_Value (R : Fraction_Result) return Boolean
   is (R.Status = Failure and then R.Kind = No_Value);

   procedure Row (Item : Rd.Row);

   --  Check one fixture row; a success row names one component by index.
   procedure Row (Item : Rd.Row) is
      Args     : constant Rd.Row := Rd.Split (Rd.Field (Item, 3), ',');
      X        : constant Real := Real (Rp.Number (Rd.Field (Args, 1)));
      Expected : constant String := Rd.Field (Item, 5);
      R        : constant Fraction_Result :=
        (if Rd.Field (Item, 1) = "best_rational"
         then Best_Rational (X, I64'Value (Rd.Field (Args, 2)))
         else Rational_Within (X, Real (Rp.Number (Rd.Field (Args, 2)))));
   begin
      if R.Status = Failure then
         Assert
           ((if R.Kind = No_Value
             then Expected = "NoValue"
             else Expected = "InvalidInput:" & R.Fault.Name),
            Rd.Field (Item, 2));
      else
         Assert
           (Expected = "-"
            and then Img
                       (if Rd.Field (Item, 4) = "0"
                        then R.Value.Numerator
                        else R.Value.Denominator)
                     = Rd.Field (Item, 6),
            Rd.Field (Item, 2));
      end if;
   end Row;

   procedure Replay (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Data    : Rd.Table;
      Message : Unbounded_String;
      Count   : Natural := 0;
   begin
      Rd.Read
        ("tests/fixtures/cases"
         & (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv"),
         Data,
         Message);
      Assert (Length (Message) = 0, To_String (Message));
      for Item of Data.Rows loop
         if Rd.Field (Item, 1) in "best_rational" | "rational_within" then
            Row (Item);
            Count := Count + 1;
         end if;
      end loop;
      Assert (Count > 0, "all rational fixture rows:" & Count'Image);
   end Replay;

   procedure Farey_Replay (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Data    : Rd.Table;
      Message : Unbounded_String;
      Seen    : Natural := 0;
   begin
      Rd.Read ("tests/data/farey.tsv", Data, Message);
      Assert (Length (Message) = 0, To_String (Message));
      for Item of Data.Rows loop
         declare
            V      : constant Rd.Row := Rd.Split (Rd.Field (Item, 3), ',');
            Want   : constant String := Rd.Field (Item, 4);
            Fn     : constant String := Rd.Field (Item, 2);
            Failed : Boolean;
            Name   : Unbounded_String;
            Got    : Unbounded_String;
            function N (K : Positive) return I64
            is (I64'Value (Rd.Field (V, K)));
            procedure Show (F : Fraction);
            procedure Show (F : Fraction) is
            begin
               Append (Got, Img (F.Numerator) & "/" & Img (F.Denominator));
            end Show;
         begin
            if Fn = "farey_neighbors" then
               declare
                  R : constant Pair_Result :=
                    Farey_Neighbors (N (1), N (2), N (3));
               begin
                  Failed := R.Status = Failure;
                  if Failed then
                     Name := To_Unbounded_String (R.Fault.Name);
                  else
                     Show (R.Value.Left);
                     Append (Got, " ");
                     Show (R.Value.Right);
                  end if;
               end;
            else
               declare
                  R : constant Fraction_Result :=
                    Simplest_Between (N (1), N (2), N (3), N (4));
               begin
                  Failed := R.Status = Failure;
                  if Failed then
                     Name := To_Unbounded_String (R.Fault.Name);
                  else
                     Show (R.Value);
                  end if;
               end;
            end if;
            Assert
              ((if Failed
                then Want = "error:" & To_String (Name)
                else Want = To_String (Got)),
               Rd.Field (Item, 1) & " " & Want);
            Seen := Seen + 1;
         end;
      end loop;
      Assert (Seen > 0, "Farey rows exist");
   end Farey_Replay;

   procedure Ported (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Pi        : constant Real := Real (3.141592653589793238);
      Min       : constant Real := Real (2.0**(-30));
      Pair      : constant Pair_Result := Farey_Neighbors (2, 5, 10);
      type Real_List is array (Positive range <>) of Real;
      Bad_Tols  : constant Real_List :=
        [0.0, -1.0, FF.Infinity, FF.Nan, Min / 4.0];
      Good_Tols : constant Real_List := [0.01, 0.0001];
   begin
      --  Known values and symmetry.
      Assert (Is_Fraction (Best_Rational (0.0, 1), 0, 1), "zero");
      Assert (Is_Fraction (Best_Rational (0.5, 1), 0, 1), "tie half");
      Assert (Is_Fraction (Best_Rational (-1.5, 1), -2, 1), "tie neg");
      Assert (Is_Fraction (Best_Rational (0.25, 2), 0, 1), "quarter 2");
      Assert (Is_Fraction (Best_Rational (-0.25, 2), 0, 1), "neg quarter 2");
      Assert (Is_Fraction (Best_Rational (Min, 2**30), 1, 2**30), "minimum");
      Assert (Is_Fraction (Best_Rational (Pi, 1000), 355, 113), "pi 1000");
      Assert
        (Mirror (Best_Rational (2.5, 1000), Best_Rational (-2.5, 1000)),
         "symmetry");
      Assert
        (Mirror (Best_Rational (Pi, 1000), Best_Rational (-Pi, 1000)),
         "pi symmetry");
      --  Ties and endpoints of the tolerance form.
      Assert (Is_Fraction (Rational_Within (0.0, 1.0), 0, 1), "within zero");
      Assert (Is_Fraction (Rational_Within (1.5, 0.5), 1, 1), "within 1.5");
      Assert (Is_Fraction (Rational_Within (-1.5, 0.5), -2, 1), "within -1.5");
      Assert (Is_Fraction (Rational_Within (0.375, 0.125), 1, 2), "375");
      Assert (Is_Fraction (Rational_Within (-0.375, 0.125), -1, 2), "-375");
      Assert (Is_Fraction (Rational_Within (Min, Min), 0, 1), "min tol");
      Assert (Is_Fraction (Rational_Within (-Min, Min), 0, 1), "-min tol");
      --  Input checks follow the declared order.
      Assert (Is_Fault (Best_Rational (FF.Nan, 0), "x"), "nan");
      Assert (Is_Fault (Best_Rational (Min / 2.0, 0), "max_den"), "den 0");
      Assert (Is_Fault (Best_Rational (0.0, 2**31 + 1), "max_den"), "den big");
      Assert (Is_Fault (Rational_Within (FF.Infinity, FF.Nan), "x"), "x tol");
      for Tol of Bad_Tols loop
         Assert (Is_Fault (Rational_Within (Min, Tol), "tol"), "tol");
      end loop;
      Assert (Is_No_Value (Best_Rational (Min / 2.0, 1)), "below range");
      Assert (Is_No_Value (Best_Rational (2.0**30, 1)), "above range");
      Assert (Is_No_Value (Rational_Within (Min / 2.0, 1.0)), "within low");
      Assert (Is_No_Value (Rational_Within (2.0**30, 1.0)), "within high");
      --  Smallest denominator within a tolerance.
      for Tol of Good_Tols loop
         declare
            R : constant Fraction_Result := Rational_Within (Pi, Tol);
         begin
            Assert (R.Status = Success, "within pi");
            for D in 1 .. R.Value.Denominator - 1 loop
               Assert
                 (Long_Float'Ceiling
                    ((Long_Float (Pi) - Long_Float (Tol)) * Long_Float (D))
                  > Long_Float'Floor
                      ((Long_Float (Pi) + Long_Float (Tol)) * Long_Float (D)),
                  "smaller denominator");
            end loop;
         end;
      end loop;
      --  Farey and simplest-between values and argument order.
      Assert (Is_Fraction (Simplest_Between (1, 3, 1, 2), 2, 5), "2/5");
      Assert (Is_Fraction (Simplest_Between (-1, 3, 1, 4), 0, 1), "zero in");
      Assert (Is_Fraction (Simplest_Between (3, 2, 2, 1), 5, 3), "5/3");
      Assert (Is_Fraction (Simplest_Between (1, 3, 2, 3), 1, 2), "1/2");
      Assert
        (Mirror
           (Simplest_Between (2, 7, 1, 2), Simplest_Between (-1, 2, -2, 7)),
         "interval symmetry");
      Assert
        (Pair.Status = Success
         and then Pair.Value.Left = (3, 8)
         and then Pair.Value.Right = (3, 7),
         "farey 2/5");
      Assert (Farey_Neighbors (0, 0, 0).Fault.Name = "q", "farey q");
      Assert (Farey_Neighbors (2, 4, 4).Fault.Name = "p", "farey p");
      Assert (Farey_Neighbors (1, 2, 1).Fault.Name = "n", "farey n");
      Assert (Is_Fault (Simplest_Between (1, 0, 2, 0), "q1"), "q1");
      Assert (Is_Fault (Simplest_Between (1, 2, 2, 0), "q2"), "q2");
      Assert
        (Is_Fault (Simplest_Between (Integer_64'Last, 2, 2, 1), "p1"), "p1");
      Assert (Is_Fault (Simplest_Between (2, 1, 1, 1), "p2"), "p2");
   end Ported;
end Rational_Cases;
