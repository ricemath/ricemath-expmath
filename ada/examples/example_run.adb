--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
with Ada.Text_IO;
with Ricemath_Expmath.Contfrac;
with Ricemath_Expmath.Floats;
with Ricemath_Expmath.Rational;

package body Example_Run is
   package CF is new Ricemath_Expmath.Contfrac (Long_Float);
   package Ra is new Ricemath_Expmath.Rational (Long_Float);
   package Fl is new Ricemath_Expmath.Floats (Long_Float);
   use type Ricemath_Expmath.Status_Kind;

   procedure Run is
      Terms    : CF.Integer_Array (0 .. 39) := [others => 0];
      Count    : Natural;
      Complete : Boolean;
      Result   : CF.Outcome;
      Fraction : constant Ra.Fraction_Result :=
        Ra.Best_Rational (3.141592653589793, 1_000);
      Bad      : CF.Outcome;
   begin
      CF.Cf_Terms (3.141592653589793, Terms, Count, Complete, Result);
      if Result.Status = Ricemath_Expmath.Success then
         Ada.Text_IO.Put_Line
           ("count=" & Count'Image & " complete=" & Complete'Image);
         Ada.Text_IO.Put ("terms=");
         for I in 0 .. Count - 1 loop
            Ada.Text_IO.Put (Terms (I)'Image);
         end loop;
         Ada.Text_IO.New_Line;
      end if;
      if Fraction.Status = Ricemath_Expmath.Success then
         Ada.Text_IO.Put_Line
           ("best="
            & Fraction.Value.Numerator'Image
            & "/"
            & Fraction.Value.Denominator'Image);
      end if;
      CF.Cf_Terms (Fl.Nan, Terms, Count, Complete, Bad);
      if Bad.Status = Ricemath_Expmath.Failure then
         Ada.Text_IO.Put_Line (Ricemath_Expmath.Display (Bad.Fault));
      end if;
   end Run;
end Example_Run;
