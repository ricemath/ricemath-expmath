with Ada.Characters.Handling;
with Ada.Characters.Latin_1;
with Ada.Strings.Fixed;
with Ada.Text_IO;

package body Fixture_Reader is
   use type Ada.Containers.Count_Type;
   Tab : constant Character := Ada.Characters.Latin_1.HT;

   function Split (Line : String) return Row;
   procedure Add_Line
     (Line   : String;
      Number : Positive;
      Result : in out Table;
      Error  : in out Unbounded_String);
   function Twice (X : Long_Float) return Long_Float;

   function Split (Line : String) return Row is
      Result : Row;
      First  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Tab then
            Result.Append (To_Unbounded_String (Line (First .. I - 1)));
            First := I + 1;
         end if;
      end loop;
      Result.Append (To_Unbounded_String (Line (First .. Line'Last)));
      return Result;
   end Split;

   procedure Add_Line
     (Line   : String;
      Number : Positive;
      Result : in out Table;
      Error  : in out Unbounded_String) is
   begin
      if Line'Length > 0 and then Line (Line'First) = '#' then
         return;
      end if;
      declare
         Fields : constant Row := Split (Line);
      begin
         if Result.Columns.Is_Empty then
            Result.Columns := Fields;
         elsif Fields.Length /= Result.Columns.Length then
            Error :=
              To_Unbounded_String
                ("fixture line"
                 & Number'Image
                 & ": got"
                 & Fields.Length'Image
                 & " fields, want"
                 & Result.Columns.Length'Image);
         else
            Result.Rows.Append (Fields);
         end if;
      end;
   end Add_Line;

   procedure Parse
     (Text : String; Result : out Table; Error : out Unbounded_String)
   is
      First  : Positive := Text'First;
      Number : Positive := 1;
   begin
      Result := (others => <>);
      Error := Null_Unbounded_String;
      for I in Text'Range loop
         if Text (I) = Ada.Characters.Latin_1.LF then
            Add_Line (Text (First .. I - 1), Number, Result, Error);
            exit when Length (Error) > 0;
            First := I + 1;
            Number := Number + 1;
         end if;
      end loop;
      if Length (Error) = 0 and then First <= Text'Last then
         Add_Line (Text (First .. Text'Last), Number, Result, Error);
      end if;
      if Length (Error) = 0 and then Result.Columns.Is_Empty then
         Error := To_Unbounded_String ("fixture has no header");
      end if;
   end Parse;

   procedure Read
     (Path : String; Result : out Table; Error : out Unbounded_String)
   is
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
   begin
      Result := (others => <>);
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File));
         Append (Text, Ada.Characters.Latin_1.LF);
      end loop;
      Ada.Text_IO.Close (File);
      Parse (To_String (Text), Result, Error);
   exception
      when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
         Error := To_Unbounded_String ("read fixture: " & Path);
   end Read;

   function Field (R : Row; Index : Positive) return String
   is (if Index <= Natural (R.Length)
       then To_String (R (Index))
       else "");

   function Twice (X : Long_Float) return Long_Float is (X + X);

   procedure Parse_Float
     (Text : String; Value : out Long_Float; Present, Valid : out Boolean)
   is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Text);
      Inf   : constant Long_Float := Twice (Long_Float'Last);
      Nan   : constant Long_Float := Inf - Twice (Long_Float'Last);
      Zero  : constant Long_Float := Nan - Nan;
   begin
      Value := Zero;
      Present := Text /= "-";
      Valid := True;
      if not Present then
         return;
      end if;
      if Lower = "nan" or else Lower = "+nan" or else Lower = "-nan" then
         Value := Nan;
      elsif Lower in "inf" | "+inf" | "infinity" then
         Value := Inf;
      elsif Lower = "-inf" or else Lower = "-infinity" then
         Value := -Inf;
      elsif Ada.Strings.Fixed.Index (Lower, ".") = 0
        and then Ada.Strings.Fixed.Index (Lower, "e") = 0
      then
         Value := Long_Float'Value (Text & ".0");
      else
         Value := Long_Float'Value (Text);
      end if;
   exception
      when Constraint_Error =>
         Valid := False;
   end Parse_Float;
end Fixture_Reader;
