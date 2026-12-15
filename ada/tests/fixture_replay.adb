with Ada.Strings.Fixed;

package body Fixture_Replay is
   use Fixture_Reader;

   function Number (Text : String) return Long_Float;
   function Is_Integer_Text (Text : String) return Boolean;

   function Number (Text : String) return Long_Float is
      Value          : Long_Float;
      Present, Valid : Boolean;
   begin
      Parse_Float (Text, Value, Present, Valid);
      if Present and then Valid then
         return Value;
      end if;
      Parse_Float ("NaN", Value, Present, Valid);
      return Value;
   end Number;

   function Is_Integer_Text (Text : String) return Boolean is
      Start : constant Positive :=
        (if Text'Length > 0 and then Text (Text'First) = '-'
         then Text'First + 1
         else Text'First);
   begin
      if Text'Length = 0 or else Start > Text'Last then
         return False;
      end if;
      for C of Text (Start .. Text'Last) loop
         if C not in '0' .. '9' then
            return False;
         end if;
      end loop;
      return True;
   end Is_Integer_Text;

   function Check_Value
     (Got     : Output;
      Item    : Fixture_Reader.Row;
      Eps     : Long_Float;
      Summary : in out Report) return Boolean
   is
      Text  : constant String := Field (Item, 6);
      O     : constant Long_Float := Number (Text);
      Scale : constant Long_Float := Number (Field (Item, 7));
      K     : constant Long_Float := Number (Field (Item, 8));
      X     : constant String := Field (Item, 9);
      Unit  : constant Long_Float := Eps * Scale;
      Bound : constant Long_Float := K * Unit;
      Delta_O : Long_Float;
      Pass    : Boolean;
   begin
      if Is_Integer_Text (Text) then
         return Got.Is_Integer
           and then Ada.Strings.Fixed.Trim (Got.I'Image, Ada.Strings.Both)
                    = Text;
      end if;
      if Got.Is_Integer then
         return False;
      end if;
      Delta_O := abs (Got.F - O);
      if Unit > 0.0 and then Delta_O / Unit > Summary.Worst then
         Summary.Worst := Delta_O / Unit;
      end if;
      Pass := (if Scale = 0.0 then Got.F = O else Delta_O <= Bound);
      if X /= "-" then
         Summary.X_Rows := Summary.X_Rows + 1;
         Pass :=
           Pass
           and then abs (Got.F - Number (X)) <= Bound + abs (Number (X) - O);
      end if;
      return Pass;
   end Check_Value;

   function Count
     (Data : Fixture_Reader.Table; Function_Name : String) return Natural
   is
      Total : Natural := 0;
   begin
      for R of Data.Rows loop
         if Field (R, 1) = Function_Name then
            Total := Total + 1;
         end if;
      end loop;
      return Total;
   end Count;
end Fixture_Replay;
