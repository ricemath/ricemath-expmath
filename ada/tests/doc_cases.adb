with Ada.Characters.Handling;
with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Example_Run;

package body Doc_Cases is
   use AUnit.Assertions;
   use type Ada.Containers.Count_Type;
   package Line_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   subtype Lines is Line_Vectors.Vector;

   Page : constant String := "docs/ada.md";

   function Read (File : in out Ada.Text_IO.File_Type) return Lines;
   function Read_Path (Path : String) return Lines;
   function Block (Text : Lines; Marker : String) return Lines;
   function First_Difference (Expected, Actual : Lines) return Natural;
   function Has_Line (Text : Lines; Prefix : String) return Boolean;
   function Has (Text : Lines; Part : String) return Boolean;
   function Output return Lines;

   function Read (File : in out Ada.Text_IO.File_Type) return Lines is
      Result : Lines;
   begin
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      return Result;
   end Read;

   function Read_Path (Path : String) return Lines is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      return Result : constant Lines := Read (File) do
         Ada.Text_IO.Close (File);
      end return;
   end Read_Path;

   --  The fenced block that follows the marker line, without the fences.
   function Block (Text : Lines; Marker : String) return Lines is
      Result : Lines;
      Found  : Boolean := False;
      Inside : Boolean := False;
   begin
      for Line of Text loop
         if Inside then
            exit when Line = "```";
            Result.Append (Line);
         elsif Found
           and then Line'Length >= 3
           and then Line (Line'First .. Line'First + 2) = "```"
         then
            Inside := True;
         elsif Line = Marker then
            Found := True;
         end if;
      end loop;
      return Result;
   end Block;

   --  Zero when equal, else the number of the first line that differs.
   function First_Difference (Expected, Actual : Lines) return Natural is
      Shortest : constant Natural :=
        Natural'Min (Natural (Expected.Length), Natural (Actual.Length));
   begin
      for I in 1 .. Shortest loop
         if Expected (I) /= Actual (I) then
            return I;
         end if;
      end loop;
      if Expected.Length = Actual.Length then
         return 0;
      end if;
      return Shortest + 1;
   end First_Difference;

   function Has (Text : Lines; Part : String) return Boolean is
   begin
      for Line of Text loop
         if Ada.Strings.Fixed.Index (Line, Part) > 0 then
            return True;
         end if;
      end loop;
      return False;
   end Has;

   function Has_Line (Text : Lines; Prefix : String) return Boolean is
   begin
      for Line of Text loop
         if Line'Length >= Prefix'Length
           and then Line (Line'First .. Line'First + Prefix'Length - 1)
                    = Prefix
         then
            return True;
         end if;
      end loop;
      return False;
   end Has_Line;

   function Output return Lines is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, "");
      Ada.Text_IO.Set_Output (File);
      Example_Run.Run;
      Ada.Text_IO.Set_Output (Ada.Text_IO.Standard_Output);
      Ada.Text_IO.Reset (File, Ada.Text_IO.In_File);
      return Result : constant Lines := Read (File) do
         Ada.Text_IO.Close (File);
      end return;
   end Output;

   --  Given docs/ada.md, when the example is read, then code and output match.
   procedure Example (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Text     : constant Lines := Read_Path (Page);
      Code     : constant Natural :=
        First_Difference
          (Block (Text, "<!-- code of ada/examples/example_run.adb -->"),
           Read_Path ("ada/examples/example_run.adb"));
      Out_Line : constant Natural :=
        First_Difference
          (Block
             (Text,
              "<!-- expected output of ada/examples/example_run.adb -->"),
           Output);
   begin
      Assert (Code = 0, "example code differs at line" & Code'Image);
      Assert (Out_Line = 0, "example output differs at line" & Out_Line'Image);
   end Example;

   --  Given one changed output line, when compared, then the line is named.
   procedure Changed_Line (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Actual  : constant Lines := Output;
      Changed : Lines := Actual;
   begin
      Changed.Replace_Element (2, "changed");
      Assert
        (First_Difference (Changed, Actual) = 2, "the changed line is named");
      Assert (First_Difference (Actual, Actual) = 0, "equal text matches");
   end Changed_Line;

   --  Given the public Ada functions, when the page is read, then each has a
   --  section.
   procedure Functions (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Text  : constant Lines := Read_Path (Page);
      Names : constant String :=
        "Cf_Terms Convergents Cf_Value Sqrt_Cf Pell Pade Pade_Eval"
        & " Series_Reciprocal Series_Exp Series_Log Pslq Lll_Reduce"
        & " Hermite_Normal_Form Smith_Normal_Form Integer_Kernel"
        & " Solve_Integer Farey_Neighbors Simplest_Between Best_Rational"
        & " Rational_Within ";
      First : Positive := Names'First;
   begin
      for I in Names'Range loop
         if Names (I) = ' ' then
            Assert
              (Has_Line
                 (Text,
                  "### "
                  & Ada.Characters.Handling.To_Lower (Names (First .. I - 1))),
               "no section " & Names (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
   end Functions;

   --  Given ada/alire.toml, when read, then every index field is present.
   procedure Alire (Test : in out Fixture) is
      pragma Unreferenced (Test);
      Text : constant Lines := Read_Path ("ada/alire.toml");
      Key  : constant String := "description = """;
      procedure Need (Field : String);
      procedure Need (Field : String) is
      begin
         Assert (Has_Line (Text, Field), "missing " & Field);
      end Need;
   begin
      Need ("long-description");
      Need ("website");
      Need ("authors = [""Kevin J. Rice""]");
      Need ("maintainers = [""Kevin J. Rice <info@ricemath.com>""]");
      Need ("licenses");
      Need ("tags");
      Need ("maintainers-logins = [""justanyone""]");
      Need (Key);
      for Line of Text loop
         if Line'Length > Key'Length
           and then Line (Line'First .. Line'First + Key'Length - 1) = Key
         then
            Assert
              (Line'Length - Key'Length - 1 <= 72, "description is too long");
         end if;
      end loop;
      Assert (Has (Text, "https://ricemath.com/expmath"), "link is missing");
   end Alire;
end Doc_Cases;
