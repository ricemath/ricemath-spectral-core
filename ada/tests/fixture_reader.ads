--  The reader of the tab-separated fixture files of tests/fixtures.

with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

package Fixture_Reader is

   use Ada.Strings.Unbounded;

   Fixture_Error : exception;

   package Field_Vectors is new
     Ada.Containers.Vectors (Positive, Unbounded_String);

   package Row_Vectors is new
     Ada.Containers.Vectors
       (Positive,
        Field_Vectors.Vector,
        Field_Vectors."=");

   type Table is record
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   type Float_Array is array (Positive range <>) of Long_Float;

   --  Reads a file. A line that starts with '#' is a comment. The first
   --  other line holds the column names. A row with another field count
   --  raises Fixture_Error with the text "path:line: ...".
   function Read (Path : String) return Table;

   --  The same for the text of a file.
   function Parse (Name : String; Content : String) return Table;

   --  The index of a column, or 0 when it is absent.
   function Column (T : Table; Name : String) return Natural;

   --  The field at a column of a row, as text.
   function Field (T : Table; Row : Positive; Name : String) return String;

   --  A float field: "nan", "inf" and "-inf" are allowed.
   function To_Float (Field : String) return Long_Float;

   --  A list field. The fields "" and "-" give no values.
   function Floats (Field : String; Sep : Character) return Float_Array;

   --  Splits a text at each separator, empty items included.
   function Split
     (Text : String; Sep : Character) return Field_Vectors.Vector;

end Fixture_Reader;
