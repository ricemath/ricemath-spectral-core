with Ada.Text_IO;

package body Fixture_Reader is

   use type Ada.Containers.Count_Type;

   LF : constant Character := Character'Val (10);
   CR : constant Character := Character'Val (13);

   function Split (Text : String; Sep : Character) return Field_Vectors.Vector
   is
      Result : Field_Vectors.Vector;
      Start  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Sep then
            Result.Append (To_Unbounded_String (Text (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (To_Unbounded_String (Text (Start .. Text'Last)));
      return Result;
   end Split;

   function Number (N : Natural) return String is
      Image : constant String := Natural'Image (N);
   begin
      return Image (Image'First + 1 .. Image'Last);
   end Number;

   function Parse (Name : String; Content : String) return Table is
      Result : Table;
      Start  : Positive := Content'First;
      Line   : Natural := 0;

      procedure Take (Text : String) is
         Fields : constant Field_Vectors.Vector :=
           Split (Text, Character'Val (9));
      begin
         if Text'Length > 0 and then Text (Text'First) = '#' then
            return;
         elsif Result.Columns.Is_Empty then
            Result.Columns := Fields;
         elsif Fields.Length /= Result.Columns.Length then
            raise Fixture_Error
              with
                Name
                & ":"
                & Number (Line)
                & ": "
                & Number (Natural (Fields.Length))
                & " fields, expected "
                & Number (Natural (Result.Columns.Length));
         else
            Result.Rows.Append (Fields);
         end if;
      end Take;
   begin
      for I in Content'Range loop
         if Content (I) = LF then
            Line := Line + 1;
            if I > Start and then Content (I - 1) = CR then
               Take (Content (Start .. I - 2));
            else
               Take (Content (Start .. I - 1));
            end if;
            Start := I + 1;
         end if;
      end loop;
      if Start <= Content'Last then
         Line := Line + 1;
         Take (Content (Start .. Content'Last));
      end if;
      return Result;
   end Parse;

   function Read (Path : String) return Table is
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
   begin
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      exception
         when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
            raise Fixture_Error with Path & ": cannot open the file";
      end;
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File));
         Append (Text, LF);
      end loop;
      Ada.Text_IO.Close (File);
      return Parse (Path, To_String (Text));
   end Read;

   function Column (T : Table; Name : String) return Natural is
   begin
      for I in 1 .. Natural (T.Columns.Length) loop
         if To_String (T.Columns (I)) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column;

   function Field (T : Table; Row : Positive; Name : String) return String is
      C : constant Natural := Column (T, Name);
   begin
      if C = 0 then
         raise Fixture_Error with "no column " & Name;
      end if;
      return To_String (T.Rows (Row) (C));
   end Field;

   function Make_Inf return Long_Float is
      pragma
        Warnings
          (Off,
           "is not modified",
           Reason => "Volatile stops constant folding");
      Big : Long_Float := Long_Float'Last;
      pragma Volatile (Big);
      pragma Warnings (On, "is not modified");
   begin
      return Big * 2.0;
   end Make_Inf;

   function To_Float (Field : String) return Long_Float is
      Inf : constant Long_Float := Make_Inf;
   begin
      if Field = "nan" then
         return Inf - Inf;
      elsif Field = "inf" then
         return Inf;
      elsif Field = "-inf" then
         return -Inf;
      end if;
      return Long_Float'Value (Field);
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number " & Field;
   end To_Float;

   function Floats (Field : String; Sep : Character) return Float_Array is
   begin
      if Field = "-" or else Field = "" then
         return [1 .. 0 => 0.0];
      end if;
      declare
         Parts  : constant Field_Vectors.Vector := Split (Field, Sep);
         Result : Float_Array (1 .. Natural (Parts.Length));
      begin
         for I in Result'Range loop
            Result (I) := To_Float (To_String (Parts (I)));
         end loop;
         return Result;
      end;
   end Floats;

end Fixture_Reader;
