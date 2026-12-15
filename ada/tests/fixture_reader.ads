with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

--  Reader for the tab-separated fixture files of tests/fixtures/. Comment
--  lines start with "#". The first other line holds the column names.
--  A bad row is an error value that names the line.

package Fixture_Reader is
   use Ada.Strings.Unbounded;

   package Field_Vectors is new
     Ada.Containers.Vectors (Positive, Unbounded_String);
   subtype Row is Field_Vectors.Vector;

   package Row_Vectors is new
     Ada.Containers.Vectors
       (Positive,
        Field_Vectors.Vector,
        "=" => Field_Vectors."=");

   type Table is record
      Columns : Row;
      Rows    : Row_Vectors.Vector;
   end record;

   function Split
     (Line : String; Separator : Character := ASCII.HT) return Row;

   procedure Parse
     (Text : String; Result : out Table; Error : out Unbounded_String);
   procedure Read
     (Path : String; Result : out Table; Error : out Unbounded_String);

   function Field (R : Row; Index : Positive) return String;

   procedure Parse_Float
     (Text : String; Value : out Long_Float; Present, Valid : out Boolean);
end Fixture_Reader;
