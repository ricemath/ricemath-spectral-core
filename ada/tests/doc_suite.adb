with Ada.Characters.Latin_1;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;      use AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Quick_Start_Text;

package body Doc_Suite is

   LF : constant Character := Ada.Characters.Latin_1.LF;

   Page_Path : constant String := "docs/ada.md";
   Code_Path : constant String := "ada/examples/quick_start_text.adb";
   Toml_Path : constant String := "ada/alire.toml";

   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;

   function Read_File (Path : String) return String is
      File   : Ada.Text_IO.File_Type;
      Result : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Result, Ada.Text_IO.Get_Line (File) & LF);
      end loop;
      Ada.Text_IO.Close (File);
      return To_String (Result);
   end Read_File;

   --  The text of the first fenced block with the given language that
   --  follows the given heading; the fences are not part of it.
   function Block_After
     (Page : String; Heading : String; Lang : String) return String
   is
      Start : constant Natural := Ada.Strings.Fixed.Index (Page, Heading);
      Fence : constant String := "```" & Lang & LF;
      Open  : Natural;
      Close : Natural;
   begin
      Assert (Start > 0, "heading " & Heading & " is in the page");
      Open := Ada.Strings.Fixed.Index (Page (Start .. Page'Last), Fence);
      Assert (Open > 0, "a " & Lang & " block follows " & Heading);
      Open := Open + Fence'Length;
      Close := Ada.Strings.Fixed.Index (Page (Open .. Page'Last), "```");
      Assert (Close > 0, "the block is closed");
      return Page (Open .. Close - 1);
   end Block_After;

   --  Fails with the number of the first line that differs.
   procedure Assert_Same_Lines (Want, Got, Label : String) is
      W : Natural := Want'First;
      G : Natural := Got'First;
      N : Natural := 1;
   begin
      while W <= Want'Last and then G <= Got'Last loop
         declare
            WE : constant Natural :=
              Ada.Strings.Fixed.Index (Want (W .. Want'Last), "" & LF);
            GE : constant Natural :=
              Ada.Strings.Fixed.Index (Got (G .. Got'Last), "" & LF);
            WL : constant String :=
              Want (W .. (if WE = 0 then Want'Last else WE - 1));
            GL : constant String :=
              Got (G .. (if GE = 0 then Got'Last else GE - 1));
         begin
            Assert
              (WL = GL,
               Label
               & ": line"
               & Natural'Image (N)
               & " differs: """
               & WL
               & """ and """
               & GL
               & """");
            exit when WE = 0 or else GE = 0;
            W := WE + 1;
            G := GE + 1;
            N := N + 1;
         end;
      end loop;
      Assert
        (W > Want'Last and then G > Got'Last,
         Label & ": the texts have different line counts");
   end Assert_Same_Lines;

   procedure Test_Functions_Are_Documented (T : in out Fixture) is
      pragma Unreferenced (T);
      Page  : constant String := Read_File (Page_Path);
      Names : constant String :=
        " Dft_Direct Dft_Direct_U Fft_Scratch_Len Next_Fast_Len Fft Fft_U"
        & " Rfft Rfft_U Irfft Irfft_U Fftn_Scratch_Len Fftn Fftn_U Rfftn_Scratch_Len"
        & " Irfftn_Scratch_Len Rfftn Irfftn Fftfreq"
        & " Rfftfreq Fftshift Ifftshift Real_Scratch_Len Real_Transform"
        & " Inverse_Real_Transform Real_Transform_U"
        & " Transform_Axes_Scratch_Len Transform_Axes Transform_Axes_U"
        & " Fft_Batch_Scratch_Len Fft_Batch Fft_Batch_U Polar Message ";
      Parts : constant String :=
        "**In plain words:**|**Call:**|**Inputs:**|**Errors:**|"
        & "**Example:**|**Method:**";
      Pos   : Positive := Names'First + 1;
   begin
      while Pos < Names'Last loop
         declare
            Sp    : constant Positive :=
              Ada.Strings.Fixed.Index (Names (Pos .. Names'Last), " ");
            Name  : constant String := Names (Pos .. Sp - 1);
            Head  : constant String := LF & "### " & Name & LF;
            Start : constant Natural := Ada.Strings.Fixed.Index (Page, Head);
            Stop  : Natural;
            P     : Positive := Parts'First;
         begin
            Assert (Start > 0, "section of " & Name);
            Stop :=
              Ada.Strings.Fixed.Index
                (Page (Start + Head'Length .. Page'Last), LF & "#");
            if Stop = 0 then
               Stop := Page'Last;
            end if;
            loop
               declare
                  Bar  : constant Natural :=
                    Ada.Strings.Fixed.Index (Parts (P .. Parts'Last), "|");
                  Part : constant String :=
                    Parts (P .. (if Bar = 0 then Parts'Last else Bar - 1));
               begin
                  Assert
                    (Ada.Strings.Fixed.Index (Page (Start .. Stop), Part) > 0,
                     Name & " has " & Part);
                  exit when Bar = 0;
                  P := Bar + 1;
               end;
            end loop;
            Pos := Sp + 1;
         end;
      end loop;
   end Test_Functions_Are_Documented;

   procedure Test_Quick_Start_Code (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Assert_Same_Lines
        (Read_File (Code_Path),
         Block_After (Read_File (Page_Path), "## Quick start", "ada"),
         "quick start code");
   end Test_Quick_Start_Code;

   procedure Test_Quick_Start_Output (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Assert_Same_Lines
        (Block_After (Read_File (Page_Path), "## Quick start", "text"),
         Quick_Start_Text.Run,
         "quick start output");
   end Test_Quick_Start_Output;

   procedure Test_Alire_Fields (T : in out Fixture) is
      pragma Unreferenced (T);
      Toml : constant String := Read_File (Toml_Path);

      function Has (S : String) return Boolean
      is (Ada.Strings.Fixed.Index (Toml, S) > 0);

      Key   : constant String := "description = """;
      Start : constant Natural := Ada.Strings.Fixed.Index (Toml, LF & Key);
      Stop  : Natural;
   begin
      Assert (Start > 0, "description");
      Stop :=
        Ada.Strings.Fixed.Index
          (Toml (Start + Key'Length + 1 .. Toml'Last), """");
      Assert
        (Stop - (Start + Key'Length + 1) <= 72,
         "description has at most 72 characters");
      Assert (Has ("long-description = """), "long-description");
      Assert (Has ("https://ricemath.com/spectralcore"), "link");
      Assert (Has ("website = "), "website");
      Assert (Has ("authors = [""Kevin J. Rice""]"), "authors");
      Assert
        (Has ("maintainers = [""Kevin J. Rice <info@ricemath.com>""]"),
         "maintainers");
      Assert (Has ("maintainers-logins = [""justanyone""]"), "logins");
      Assert (Has ("licenses = "), "licenses");
      Assert (Has ("tags = ["), "tags");
   end Test_Alire_Fields;

   package Caller is new AUnit.Test_Caller (Fixture);

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test
        (Caller.Create
           ("Every public function is in docs/ada.md",
            Test_Functions_Are_Documented'Access));
      S.Add_Test
        (Caller.Create
           ("Quick start code equals the file", Test_Quick_Start_Code'Access));
      S.Add_Test
        (Caller.Create
           ("Quick start output equals the real output",
            Test_Quick_Start_Output'Access));
      S.Add_Test
        (Caller.Create
           ("Alire fields are complete", Test_Alire_Fields'Access));
      return S;
   end Suite;

end Doc_Suite;
