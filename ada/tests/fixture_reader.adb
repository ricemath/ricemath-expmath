with Ada.Characters.Handling;
with Ada.Characters.Latin_1;
with Ada.Text_IO;
with Ricemath_Expmath.Floats;

package body Fixture_Reader is
   use type Ada.Containers.Count_Type;
   package FD is new Ricemath_Expmath.Floats (Long_Float);

   function Split (Line : String) return Row;

   function Split (Line : String) return Row is
      Result : Row;
      First  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Ada.Characters.Latin_1.HT then
            Result.Append (To_Unbounded_String (Line (First .. I - 1)));
            First := I + 1;
         end if;
      end loop;
      Result.Append (To_Unbounded_String (Line (First .. Line'Last)));
      return Result;
   end Split;

   procedure Parse
     (Text : String; Result : out Table; Error : out Unbounded_String)
   is
      First  : Positive := Text'First;
      Number : Natural := 0;
   begin
      Result := (others => <>);
      Error := Null_Unbounded_String;
      for I in Text'Range loop
         if Text (I) = Ada.Characters.Latin_1.LF then
            Number := Number + 1;
            declare
               Line   : constant String := Text (First .. I - 1);
               Fields : constant Row := Split (Line);
            begin
               First := I + 1;
               if Line'Length > 0 and then Line (Line'First) = '#' then
                  null;
               elsif Result.Columns.Is_Empty then
                  Result.Columns := Fields;
               elsif Fields.Length = Result.Columns.Length then
                  Result.Rows.Append (Fields);
               else
                  Error :=
                    To_Unbounded_String
                      ("fixture line"
                       & Number'Image
                       & ": got"
                       & Fields.Length'Image
                       & " fields, want"
                       & Result.Columns.Length'Image);
                  return;
               end if;
            end;
         end if;
      end loop;
      if Result.Columns.Is_Empty then
         Error := To_Unbounded_String ("fixture has no header");
      end if;
   end Parse;

   procedure Read
     (Path : String; Result : out Table; Error : out Unbounded_String)
   is
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File));
         Append (Text, Ada.Characters.Latin_1.LF);
      end loop;
      Ada.Text_IO.Close (File);
      Parse (To_String (Text), Result, Error);
   exception
      when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
         Result := (others => <>);
         Error := To_Unbounded_String ("read fixture: " & Path);
   end Read;

   function Field (R : Row; Index : Positive) return String
   is (if Index <= Natural (R.Length) then To_String (R (Index)) else "");

   procedure Parse_Float
     (Text : String; Value : out Long_Float; Present, Valid : out Boolean)
   is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Text);
   begin
      Value := 0.0;
      Present := Text /= "-";
      Valid := True;
      if not Present then
         null;
      elsif Lower in "nan" | "+nan" | "-nan" then
         Value := FD.Nan;
      elsif Lower in "inf" | "+inf" | "infinity" | "-inf" | "-infinity" then
         Value :=
           (if Lower (Lower'First) = '-' then -FD.Infinity else FD.Infinity);
      else
         Value := Long_Float'Value (Text);
      end if;
   exception
      when Constraint_Error =>
         Valid := False;
   end Parse_Float;
end Fixture_Reader;
