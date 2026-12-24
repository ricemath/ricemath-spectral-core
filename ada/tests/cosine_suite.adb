with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Unbounded;
with AUnit.Assertions;       use AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Fixture_Reader;         use Fixture_Reader;
with Replay;
with Ricemath_Spectral_Core; use Ricemath_Spectral_Core;
with Ricemath_Spectral_Core.Generic_Axes;
with Ricemath_Spectral_Core.Generic_Cosine;
with Ricemath_Spectral_Core.Generic_Dft;
with Ricemath_Spectral_Core.Generic_Float;
with Ricemath_Spectral_Core.Generic_Fourier;
with Ricemath_Spectral_Core.Generic_Kernel;
with Ricemath_Spectral_Core.Generic_Mixed;
with Ricemath_Spectral_Core.Generic_Types;

package body Cosine_Suite is

   package Lf renames Ada.Numerics.Long_Elementary_Functions;

   Fixture_Path : constant String := "tests/fixtures/values.tsv";

   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;

   type U64 is mod 2**64;

   type Kind_List is array (Positive range <>) of Real_Kind;

   type Norm_List is array (Positive range <>) of Norm;

   --  The eight kinds of the types I to IV, in the order of the Rust tests.
   Plain_Kinds : constant Kind_List :=
     [Dct1, Dct2, Dct3, Dct4, Dst1, Dst2, Dst3, Dst4];

   Extended_Kinds : constant Kind_List :=
     [Dct5, Dct6, Dct7, Dct8, Dst5, Dst6, Dst7, Dst8];

   All_Norms : constant Norm_List := [Backward, Norm'(Forward), Ortho];

   --  A repeatable value from -2 to 2 in steps of 1/64, as noise (seed, i).
   function Noise (Seed : Natural; I : Natural) return Long_Float is
      V : U64 :=
        U64 (Seed) * 6364136223846793005 + U64 (I) * 1442695040888963407;
   begin
      V := V xor (V / 2**29);
      V := V * 6364136223846793005;
      V := V xor (V / 2**31);
      return (Long_Float (V / 2**56) - 128.0) / 64.0;
   end Noise;

   function Text
     (V : Fixture_Reader.Field_Vectors.Vector; I : Positive) return String
   is (Ada.Strings.Unbounded.To_String (V (I)));

   --  The name that an error carries.
   function Name_Of (E : Error) return String
   is (case E.Kind is
         when Invalid_Input => Image (E.Name),
         when Length        => Image (E.Length_Name),
         when Overflow      => Image (E.Function_Name),
         when others        => "");

   --  The number of a count in a text.
   function Count_Text (N : Natural) return String is
      Image : constant String := Natural'Image (N);
   begin
      return Image (Image'First + 1 .. Image'Last);
   end Count_Text;

   generic
      type Real is digits <>;
      Label : String;
   package Tests is
      procedure Test_Cosine_Replay (T : in out Fixture);
      procedure Test_Mixed_Replay (T : in out Fixture);
      procedure Test_Inverse_Energy (T : in out Fixture);
      procedure Test_Direct_Sum (T : in out Fixture);
      procedure Test_Cosine_Errors (T : in out Fixture);
      procedure Test_Buffer_Bounds (T : in out Fixture);
      procedure Test_Extended (T : in out Fixture);
      procedure Test_Axes_Agree (T : in out Fixture);
      procedure Test_Batches (T : in out Fixture);
      procedure Test_Mixed_Errors (T : in out Fixture);
      procedure Test_Axes_Variances (T : in out Fixture);
   end Tests;

   package body Tests is

      package Ty is new Ricemath_Spectral_Core.Generic_Types (Real);
      package Fl is new Ricemath_Spectral_Core.Generic_Float (Real);
      package D is new Ricemath_Spectral_Core.Generic_Dft (Real, Ty, Fl);
      package K is new Ricemath_Spectral_Core.Generic_Kernel (Real, Ty, Fl, D);
      package F is new
        Ricemath_Spectral_Core.Generic_Fourier (Real, Ty, Fl, D, K);
      package A is new
        Ricemath_Spectral_Core.Generic_Axes (Real, Ty, Fl, D, K, F);
      package C is new
        Ricemath_Spectral_Core.Generic_Cosine (Real, Ty, Fl, D, K, F);
      package M is new
        Ricemath_Spectral_Core.Generic_Mixed (Real, Ty, Fl, D, K, F, A, C);
      package R is new Replay (Real);

      use type D.Complex_Array;
      use type D.Variance_Array;
      use type F.Real_Array;

      Eps : constant Long_Float := Long_Float (Real'Epsilon);

      function Samples (N, Seed : Natural) return D.Complex_Array is
         Result : D.Complex_Array (1 .. N);
      begin
         for I in Result'Range loop
            Result (I) :=
              (Re => Fl.From_F64 (Noise (Seed, 2 * I)),
               Im => Fl.From_F64 (Noise (Seed, 2 * I + 1)));
         end loop;
         return Result;
      end Samples;

      --  Positive standard uncertainties.
      function Spread (N, Seed : Natural) return D.Complex_Array is
         Result : D.Complex_Array := Samples (N, Seed);
      begin
         for V of Result loop
            V := (Re => abs V.Re, Im => abs V.Im);
         end loop;
         return Result;
      end Spread;

      function Reals_Of (V : Float_Array) return F.Real_Array is
         Result : F.Real_Array (1 .. V'Length);
      begin
         for I in Result'Range loop
            Result (I) := Fl.From_F64 (V (V'First + I - 1));
         end loop;
         return Result;
      end Reals_Of;

      function Complexes (V : Float_Array) return D.Complex_Array is
         Result : D.Complex_Array (1 .. V'Length / 2);
      begin
         for I in Result'Range loop
            Result (I) :=
              (Re => Fl.From_F64 (V (V'First + 2 * (I - 1))),
               Im => Fl.From_F64 (V (V'First + 2 * (I - 1) + 1)));
         end loop;
         return Result;
      end Complexes;

      function Flat (X : D.Complex_Array) return Float_Array is
         Result : Float_Array (1 .. 2 * X'Length);
      begin
         for I in X'Range loop
            Result (2 * (I - X'First) + 1) := Fl.To_F64 (X (I).Re);
            Result (2 * (I - X'First) + 2) := Fl.To_F64 (X (I).Im);
         end loop;
         return Result;
      end Flat;

      function Indexes (S : String) return A.Index_Array is
         Parts  : constant Field_Vectors.Vector := Split (S, ',');
         Result : A.Index_Array (1 .. Natural (Parts.Length));
      begin
         for I in Result'Range loop
            Result (I) := Natural'Value (Text (Parts, I));
         end loop;
         return Result;
      end Indexes;

      function Kind_Of (Name : String) return Real_Kind
      is (Real_Kind'Value (Name));

      function Axis_Of (Name : String) return Axis_Kind
      is (if Name = "none"
          then (Class => No_Transform)
          elsif Name = "fft"
          then (Class => Fourier, Dir => Forward)
          else (Class => Real_Transform, Kind => Kind_Of (Name)));

      function Axes_Of (S : String) return M.Kind_Array is
         Parts  : constant Field_Vectors.Vector := Split (S, ',');
         Result : M.Kind_Array (1 .. Natural (Parts.Length));
      begin
         for I in Result'Range loop
            Result (I) := Axis_Of (Text (Parts, I));
         end loop;
         return Result;
      end Axes_Of;

      function All_Axis_Kinds return M.Kind_Array
      is ([(Class => No_Transform),
           (Class => Fourier, Dir => Forward),
           (Class => Real_Transform, Kind => Dct1),
           (Class => Real_Transform, Kind => Dct2),
           (Class => Real_Transform, Kind => Dct3),
           (Class => Real_Transform, Kind => Dct4),
           (Class => Real_Transform, Kind => Dst1),
           (Class => Real_Transform, Kind => Dst2),
           (Class => Real_Transform, Kind => Dst3),
           (Class => Real_Transform, Kind => Dst4)]);

      procedure Expect (E : Error; Want : Status_Kind; Name, Note : String) is
      begin
         Assert
           (E.Kind = Want and then Name_Of (E) = Name,
            Label & " " & Note & ": " & Message (E));
      end Expect;

      --  The plain transform of X with its own scratch.
      function Run_Real
        (X : F.Real_Array; Kind : Real_Kind; Nrm : Norm) return F.Real_Array
      is
         Result  : F.Real_Array (1 .. X'Length) := [others => 0.0];
         Scratch : D.Complex_Array (1 .. C.Real_Scratch_Len (X'Length, Kind));
         Err     : Error;
      begin
         C.Real_Transform (X, Kind, Nrm, Result, Scratch, Err);
         Assert (Err.Kind = Ok, "Run_Real: " & Message (Err));
         return Result;
      end Run_Real;

      --  The mixed transform of X with its own scratch.
      function Run_Mixed
        (X     : D.Complex_Array;
         Shape : A.Index_Array;
         Kinds : M.Kind_Array;
         Nrm   : Norm) return D.Complex_Array
      is
         Result  : D.Complex_Array (1 .. X'Length) :=
           [others => Ty.Complex_Zero];
         Scratch :
           D.Complex_Array (1 .. M.Transform_Axes_Scratch_Len (Shape, Kinds));
         Err     : Error;
      begin
         M.Transform_Axes (X, Shape, Kinds, Nrm, Result, Scratch, Err);
         Assert (Err.Kind = Ok, "Run_Mixed: " & Message (Err));
         return Result;
      end Run_Mixed;

      ----------------------------------------------------------------
      --  Fixture replay.
      ----------------------------------------------------------------

      procedure Test_Cosine_Replay (T : in out Fixture) is
         pragma Unreferenced (T);
         Tab  : constant Fixture_Reader.Table := Read (Fixture_Path);
         Seen : Natural := 0;
      begin
         for I in 1 .. Natural (Tab.Rows.Length) loop
            if Field (Tab, I, "function") = "real_transform" then
               declare
                  Args : constant Field_Vectors.Vector :=
                    Split (Field (Tab, I, "args"), ';');
                  Kind : constant Real_Kind := Kind_Of (Text (Args, 1));
                  X    : constant F.Real_Array :=
                    Reals_Of (Floats (Text (Args, 2), ','));
                  Got  : constant F.Real_Array := Run_Real (X, Kind, Backward);
                  Flat : Float_Array (1 .. Got'Length);
               begin
                  for J in Flat'Range loop
                     Flat (J) := Fl.To_F64 (Got (J));
                  end loop;
                  Assert
                    (R.Compare
                       (Flat,
                        Floats (Field (Tab, I, "value"), ','),
                        R.Scale_Limit
                          (48.0, To_Float (Field (Tab, I, "scale"))))
                     = "",
                     Label & " real_transform row" & I'Image);
               end;
               Seen := Seen + 1;
            end if;
         end loop;
         Assert (Seen = 56, Label & ": 56 real_transform rows");
      end Test_Cosine_Replay;

      procedure Test_Mixed_Replay (T : in out Fixture) is
         pragma Unreferenced (T);
         Tab  : constant Fixture_Reader.Table := Read (Fixture_Path);
         Seen : Natural := 0;
      begin
         for I in 1 .. Natural (Tab.Rows.Length) loop
            if Field (Tab, I, "function") = "mixed" then
               declare
                  Args  : constant Field_Vectors.Vector :=
                    Split (Field (Tab, I, "args"), ';');
                  Shape : constant A.Index_Array := Indexes (Text (Args, 1));
                  Kinds : constant M.Kind_Array := Axes_Of (Text (Args, 2));
                  X     : constant D.Complex_Array :=
                    Complexes (Floats (Text (Args, 3), ','));
                  Got   : constant D.Complex_Array :=
                    Run_Mixed (X, Shape, Kinds, Backward);
               begin
                  Assert
                    (R.Compare
                       (Flat (Got),
                        Floats (Field (Tab, I, "value"), ','),
                        R.Scale_Limit
                          (16.0, To_Float (Field (Tab, I, "scale"))))
                     = "",
                     Label & " mixed row" & I'Image);
               end;
               Seen := Seen + 1;
            end if;
         end loop;
         Assert (Seen = 3, Label & ": 3 mixed rows");
      end Test_Mixed_Replay;

      ----------------------------------------------------------------
      --  The ports of tests/cosine.rs.
      ----------------------------------------------------------------

      procedure Check_Round_Trip
        (N         : Natural;
         Kind      : Real_Kind;
         Nrm       : Norm;
         Tolerance : Long_Float;
         Energy    : Boolean)
      is
         X                    : F.Real_Array (1 .. N);
         Back                 : F.Real_Array (1 .. N) := [others => 0.0];
         Note                 : constant String :=
           Label & " " & Real_Kind'Image (Kind) & Count_Text (N);
         Err                  : Error;
         Scratch              :
           D.Complex_Array (1 .. C.Real_Scratch_Len (N, Kind));
         Out_V                : F.Real_Array (1 .. N) := [others => 0.0];
         Energy_X, Energy_Out : Long_Float := 0.0;
      begin
         for J in X'Range loop
            X (J) := Fl.From_F64 (Lf.Sin (Long_Float (J - 1) * 1.7));
         end loop;
         C.Real_Transform (X, Kind, Nrm, Out_V, Scratch, Err);
         Assert (Err.Kind = Ok, Note & ": " & Message (Err));
         C.Inverse_Real_Transform (Out_V, Kind, Nrm, Back, Scratch, Err);
         Assert (Err.Kind = Ok, Note & ": " & Message (Err));
         for J in X'Range loop
            Assert
              (abs (Fl.To_F64 (X (J)) - Fl.To_F64 (Back (J))) < Tolerance,
               Note & " round trip");
            Energy_X := Energy_X + Fl.To_F64 (X (J))**2;
            Energy_Out := Energy_Out + Fl.To_F64 (Out_V (J))**2;
         end loop;
         if Energy and then Nrm = Ortho then
            Assert
              (abs (Energy_X - Energy_Out) < Tolerance * Long_Float (N),
               Note & " energy");
         end if;
      end Check_Round_Trip;

      procedure Test_Inverse_Energy (T : in out Fixture) is
         pragma Unreferenced (T);
         Lengths : constant array (1 .. 9) of Natural :=
           [1, 2, 5, 6, 11, 17, 31, 64, 101];
      begin
         for N of Lengths loop
            for Kind of Plain_Kinds loop
               if not (N = 1 and then Kind = Dct1) then
                  for Nrm of All_Norms loop
                     Check_Round_Trip (N, Kind, Nrm, 256.0 * Eps, True);
                  end loop;
               end if;
            end loop;
         end loop;
      end Test_Inverse_Energy;

      --  The defining matrix of the types I to IV, with the end-point
      --  factors applied one by one (independent of the library).
      function Coefficient
        (N, J, K : Natural; Kind : Real_Kind; Nrm : Norm) return Long_Float
      is
         Nf      : constant Long_Float := Long_Float (N);
         Jf      : constant Long_Float := Long_Float (J);
         Kf      : constant Long_Float := Long_Float (K);
         Sine    : constant Boolean := Kind in Dst1 | Dst2 | Dst3 | Dst4;
         Ao      : constant Long_Float :=
           (case Kind is
              when Dct1 | Dct3 => Jf,
              when Dst1 | Dst3 => Jf + 1.0,
              when others      => Jf + 0.5);
         Bo      : constant Long_Float :=
           (case Kind is
              when Dct1 | Dct2 => Kf,
              when Dst1 | Dst2 => Kf + 1.0,
              when others      => Kf + 0.5);
         Den     : constant Long_Float :=
           (case Kind is
              when Dct1   => Nf - 1.0,
              when Dst1   => Nf + 1.0,
              when others => Nf);
         Angle   : constant Long_Float := Ada.Numerics.Pi * Ao * Bo / Den;
         V       : Long_Float :=
           2.0 * (if Sine then Lf.Sin (Angle) else Lf.Cos (Angle));
         In_End  : constant Boolean :=
           (case Kind is
              when Dct1   => J = 0 or else J = N - 1,
              when Dct3   => J = 0,
              when Dst3   => J = N - 1,
              when others => False);
         Out_End : constant Boolean :=
           (case Kind is
              when Dct1   => K = 0 or else K = N - 1,
              when Dct2   => K = 0,
              when Dst2   => K = N - 1,
              when others => False);
      begin
         if In_End then
            V := V * (if Nrm = Ortho then Lf.Sqrt (0.5) else 0.5);
         end if;
         if Nrm = Ortho then
            if Out_End then
               V := V / Lf.Sqrt (2.0);
            end if;
            V := V / Lf.Sqrt (2.0 * Den);
         elsif Nrm = Norm'(Forward) then
            V := V / (2.0 * Den);
         end if;
         return V;
      end Coefficient;

      procedure Check_Uncertainty
        (N : Natural; Kind : Real_Kind; Nrm : Norm; Broadcast : Boolean)
      is
         Count                  : constant Natural :=
           (if Broadcast then 1 else N);
         X                      : F.Real_Array (1 .. N);
         S                      : F.Real_Array (1 .. Count);
         Scratch                :
           D.Complex_Array (1 .. C.Real_Scratch_Len (N, Kind));
         Output, Plain, Std_Out : F.Real_Array (1 .. N) := [others => 0.0];
         Err                    : Error;
         Abs_Sum                : Long_Float := 0.0;
      begin
         for J in X'Range loop
            X (J) := Fl.From_F64 (Long_Float (J - 1) - 2.0);
            Abs_Sum := Abs_Sum + abs Fl.To_F64 (X (J));
         end loop;
         for J in S'Range loop
            S (J) := Fl.From_F64 (0.125 * Long_Float (J));
         end loop;
         C.Real_Transform (X, Kind, Nrm, Plain, Scratch, Err);
         C.Real_Transform_U (X, S, Kind, Nrm, Output, Std_Out, Scratch, Err);
         Assert (Err.Kind = Ok, Label & ": " & Message (Err));
         Assert (Output = Plain, Label & ": values keep their bits");
         for K in 0 .. N - 1 loop
            declare
               Want  : Long_Float := 0.0;
               Value : Long_Float := 0.0;
               Got   : constant Long_Float := Fl.To_F64 (Std_Out (K + 1))**2;
            begin
               for J in 0 .. N - 1 loop
                  Want :=
                    Want
                    + (Coefficient (N, J, K, Kind, Nrm)
                       * Fl.To_F64 (S (if Broadcast then 1 else J + 1)))
                      **2;
                  Value :=
                    Value
                    + Coefficient (N, J, K, Kind, Nrm) * Fl.To_F64 (X (J + 1));
               end loop;
               Assert
                 (abs (Got - Want) < 256.0 * Eps * Long_Float'Max (Want, 1.0),
                  Label & " variance " & Real_Kind'Image (Kind));
               Assert
                 (abs (Fl.To_F64 (Output (K + 1)) - Value)
                  < 64.0 * Eps * Long_Float'Max (Abs_Sum, 1.0),
                  Label & " value " & Real_Kind'Image (Kind));
            end;
         end loop;
         C.Real_Transform_U
           (X, [Fl.From_F64 (0.0)], Kind, Nrm, Output, Std_Out, Scratch, Err);
         Assert (Err.Kind = Ok, Label & ": zero std_dev");
         Assert (Std_Out = F.Real_Array'(1 .. N => 0.0), Label & ": zeros");
      end Check_Uncertainty;

      procedure Test_Direct_Sum (T : in out Fixture) is
         pragma Unreferenced (T);
         Lengths : constant array (1 .. 5) of Natural := [1, 2, 5, 11, 17];
      begin
         for N of Lengths loop
            for Kind of Plain_Kinds loop
               if not (N = 1 and then Kind = Dct1) then
                  for Nrm of All_Norms loop
                     Check_Uncertainty (N, Kind, Nrm, False);
                     Check_Uncertainty (N, Kind, Nrm, True);
                  end loop;
               end if;
            end loop;
         end loop;
      end Test_Direct_Sum;

      procedure Check_Bad_Std_Dev (Kind : Real_Kind; S : F.Real_Array) is
         Scratch : D.Complex_Array (1 .. C.Real_Scratch_Len (2, Kind));
         Output  : F.Real_Array (1 .. 2) := [9.0, 9.0];
         Std_Out : F.Real_Array (1 .. 2) := [9.0, 9.0];
         Err     : Error;
      begin
         C.Real_Transform_U
           ([1.0, 2.0], S, Kind, Backward, Output, Std_Out, Scratch, Err);
         Expect
           (Err,
            (if S'Length = 0 or else S'Length = 3
             then Length
             else Invalid_Input),
            "std_dev",
            "bad std_dev");
         Assert (Output = F.Real_Array'(9.0, 9.0), "out unchanged");
         Assert (Std_Out = F.Real_Array'(9.0, 9.0), "std_out unchanged");
      end Check_Bad_Std_Dev;

      procedure Check_Bad_Samples (Kind : Real_Kind; X : F.Real_Array) is
         Scratch : D.Complex_Array (1 .. C.Real_Scratch_Len (2, Kind));
         Output  : F.Real_Array (1 .. 2) := [9.0, 9.0];
         Err     : Error;
      begin
         C.Real_Transform (X, Kind, Backward, Output, Scratch, Err);
         Assert (Err.Kind /= Ok and then Name_Of (Err) = "x", "bad x");
         Assert (Output = F.Real_Array'(9.0, 9.0), "out unchanged");
      end Check_Bad_Samples;

      procedure Test_Cosine_Errors (T : in out Fixture) is
         pragma Unreferenced (T);
         Nan   : constant Real := Fl.Not_A_Number;
         Inf   : constant Real := Fl.Infinity;
         Empty : constant F.Real_Array (1 .. 0) := [];
      begin
         for Kind of Plain_Kinds loop
            declare
               Scratch : D.Complex_Array (1 .. C.Real_Scratch_Len (2, Kind));
               Output  : F.Real_Array (1 .. 2) := [9.0, 9.0];
               Std_Out : F.Real_Array (1 .. 2) := [9.0, 9.0];
               Err     : Error;
            begin
               Check_Bad_Samples (Kind, Empty);
               Check_Bad_Samples (Kind, [Nan, 1.0]);
               Check_Bad_Samples (Kind, [1.0, Inf]);
               C.Real_Transform
                 ([1.0, 2.0], Kind, Backward, Output (1 .. 0), Scratch, Err);
               Expect (Err, Length, "out", "empty out");
               C.Real_Transform
                 ([1.0, 2.0], Kind, Backward, Output, Scratch (1 .. 0), Err);
               Expect (Err, Length, "scratch", "empty scratch");
               Check_Bad_Std_Dev (Kind, Empty);
               Check_Bad_Std_Dev (Kind, [-1.0]);
               Check_Bad_Std_Dev (Kind, [Nan]);
               Check_Bad_Std_Dev (Kind, [Inf]);
               Check_Bad_Std_Dev (Kind, [1.0, 2.0, 3.0]);
               Check_Bad_Std_Dev (Kind, [0.0, -1.0]);
               Check_Bad_Std_Dev (Kind, [0.0, Nan]);
               Check_Bad_Std_Dev (Kind, [0.0, -Inf]);
               C.Real_Transform_U
                 ([1.0, 2.0],
                  [1.0],
                  Kind,
                  Backward,
                  Output,
                  Std_Out (1 .. 0),
                  Scratch,
                  Err);
               Expect (Err, Length, "std_out", "empty std_out");
               Assert (Output = F.Real_Array'(9.0, 9.0), "out unchanged");
            end;
         end loop;
         declare
            Scratch : D.Complex_Array (1 .. 32);
            Output  : F.Real_Array (1 .. 1) := [0.0];
            Err     : Error;
         begin
            C.Real_Transform ([1.0], Dct1, Backward, Output, Scratch, Err);
            Expect (Err, Length, "x", "Dct1 with one sample");
         end;
         Assert
           (C.Real_Scratch_Len (Natural'Last, Dst1) = Natural'Last,
            "the scratch length saturates");
      end Test_Cosine_Errors;

      procedure Check_Bounds (N : Natural; Kind : Real_Kind; Nrm : Norm) is
         X        : constant F.Real_Array (1 .. N) := [others => 1.0];
         Required : constant Natural := C.Real_Scratch_Len (N, Kind);
         Counts   : constant array (1 .. 4) of Natural :=
           [0, Natural'Max (N, 1) - 1, N, N + 1];
         Avail    : constant array (1 .. 4) of Natural :=
           [0, Natural'Max (Required, 1) - 1, Required, Required + 1];
      begin
         for Count of Counts loop
            for Available of Avail loop
               declare
                  Valid   : constant Boolean :=
                    N >= (if Kind = Dct1 then 2 else 1)
                    and then Count = N
                    and then Available >= Required;
                  Scratch : D.Complex_Array (1 .. Available) :=
                    [others => (Re => Fl.Not_A_Number, Im => Fl.Not_A_Number)];
                  Output  : F.Real_Array (1 .. Count) := [others => 9.0];
                  Std_Out : F.Real_Array (1 .. N) := [others => 9.0];
                  Err     : Error;
               begin
                  for Inverse in Boolean loop
                     Output := [others => 9.0];
                     if Inverse then
                        C.Inverse_Real_Transform
                          (X, Kind, Nrm, Output, Scratch, Err);
                     else
                        C.Real_Transform (X, Kind, Nrm, Output, Scratch, Err);
                     end if;
                     Assert (Valid = (Err.Kind = Ok), Label & " bounds");
                     Assert
                       (Valid
                        or else Output = F.Real_Array'(1 .. Count => 9.0),
                        Label & " out unchanged");
                  end loop;
                  Output := [others => 9.0];
                  C.Real_Transform_U
                    (X, [0.25], Kind, Nrm, Output, Std_Out, Scratch, Err);
                  Assert (Valid = (Err.Kind = Ok), Label & " bounds u");
                  Assert
                    (Valid
                     or else (Output = F.Real_Array'(1 .. Count => 9.0)
                              and then Std_Out = F.Real_Array'(1 .. N => 9.0)),
                     Label & " outputs unchanged");
               end;
            end loop;
         end loop;
      end Check_Bounds;

      procedure Test_Buffer_Bounds (T : in out Fixture) is
         pragma Unreferenced (T);
      begin
         for N in 0 .. 6 loop
            for Kind of Plain_Kinds loop
               for Nrm of All_Norms loop
                  Check_Bounds (N, Kind, Nrm);
               end loop;
            end loop;
         end loop;
      end Test_Buffer_Bounds;

      ----------------------------------------------------------------
      --  The types V to VIII.
      ----------------------------------------------------------------

      procedure Test_Extended (T : in out Fixture) is
         pragma Unreferenced (T);
         Empty         : constant F.Real_Array (1 .. 0) := [];
         Err           : Error;
         Scr           : D.Complex_Array (1 .. 0);
         Short_Lengths : constant array (1 .. 5) of Natural :=
           [1, 2, 5, 6, 11];
      begin
         for Kind of Extended_Kinds loop
            Assert (C.Real_Scratch_Len (7, Kind) = 0, "no scratch");
            for N of Short_Lengths loop
               for Nrm of All_Norms loop
                  Check_Round_Trip (N, Kind, Nrm, 1024.0 * Eps, False);
               end loop;
            end loop;
            declare
               X       : constant F.Real_Array := [1.0, -2.0, 0.5];
               Output  : F.Real_Array (1 .. 3) := [others => 9.0];
               Plain   : F.Real_Array (1 .. 3) := [others => 0.0];
               Std_Out : F.Real_Array (1 .. 3) := [others => 9.0];
            begin
               C.Real_Transform (Empty, Kind, Backward, Output, Scr, Err);
               Expect (Err, Length, "x", "empty x");
               C.Real_Transform (X, Kind, Backward, Output (1 .. 2), Scr, Err);
               Expect (Err, Length, "out", "short out");
               C.Real_Transform
                 ([1.0, Fl.Not_A_Number, 0.0],
                  Kind,
                  Backward,
                  Output,
                  Scr,
                  Err);
               Expect (Err, Invalid_Input, "x", "NaN in x");
               C.Real_Transform_U
                 (X, [1.0, 2.0], Kind, Backward, Output, Std_Out, Scr, Err);
               Expect (Err, Length, "std_dev", "bad std_dev length");
               C.Real_Transform_U
                 (X, [-1.0], Kind, Backward, Output, Std_Out, Scr, Err);
               Expect (Err, Invalid_Input, "std_dev", "negative std_dev");
               C.Real_Transform_U
                 (X,
                  [1.0],
                  Kind,
                  Backward,
                  Output,
                  Std_Out (1 .. 2),
                  Scr,
                  Err);
               Expect (Err, Length, "std_out", "short std_out");
               Assert (Output = F.Real_Array'(9.0, 9.0, 9.0), "out unchanged");
               C.Real_Transform (X, Kind, Ortho, Plain, Scr, Err);
               C.Real_Transform_U
                 (X, [0.0], Kind, Ortho, Output, Std_Out, Scr, Err);
               Assert (Err.Kind = Ok, "extended u");
               Assert (Output = Plain, "extended u keeps the bits");
               Assert (Std_Out = F.Real_Array'(0.0, 0.0, 0.0), "zeros");
            end;
         end loop;
      end Test_Extended;

      ----------------------------------------------------------------
      --  The ports of tests/mixed.rs.
      ----------------------------------------------------------------

      procedure Test_Axes_Agree (T : in out Fixture) is
         pragma Unreferenced (T);
         X : constant D.Complex_Array := Samples (5, 3);
      begin
         for Kind of Plain_Kinds loop
            declare
               Got : constant D.Complex_Array :=
                 Run_Mixed
                   (X, [5], [(Class => Real_Transform, Kind => Kind)], Ortho);
               Re  : F.Real_Array (1 .. 5);
               Im  : F.Real_Array (1 .. 5);
            begin
               for J in X'Range loop
                  Re (J) := X (J).Re;
                  Im (J) := X (J).Im;
               end loop;
               Assert
                 (F.Real_Array'
                    (Got (1).Re,
                     Got (2).Re,
                     Got (3).Re,
                     Got (4).Re,
                     Got (5).Re)
                  = Run_Real (Re, Kind, Ortho),
                  Label & " real part " & Real_Kind'Image (Kind));
               Assert
                 (F.Real_Array'
                    (Got (1).Im,
                     Got (2).Im,
                     Got (3).Im,
                     Got (4).Im,
                     Got (5).Im)
                  = Run_Real (Im, Kind, Ortho),
                  Label & " imaginary part " & Real_Kind'Image (Kind));
            end;
         end loop;
         declare
            Y : constant D.Complex_Array := Samples (6, 4);
         begin
            Assert
              (Run_Mixed
                 (Y,
                  [2, 3],
                  [(Class => No_Transform), (Class => No_Transform)],
                  Backward)
               = Y,
               Label & " none axes only copy");
         end;
      end Test_Axes_Agree;

      procedure Check_Batch (Lengths : A.Index_Array; Seed : Natural) is
         Offsets : A.Index_Array (1 .. Lengths'Length + 1) := [others => 0];
         Total   : Natural;
      begin
         for I in Lengths'Range loop
            Offsets (I + 1) := Offsets (I) + Lengths (I);
         end loop;
         Total := Offsets (Offsets'Last);
         declare
            X       : constant D.Complex_Array := Samples (Total, Seed);
            Sd      : constant D.Complex_Array := Spread (Total, Seed + 20);
            Scratch : D.Complex_Array (1 .. M.Fft_Batch_Scratch_Len (Offsets));
            Out_A   : D.Complex_Array (1 .. Total);
            Out_B   : D.Complex_Array (1 .. Total);
            Var     : D.Variance_Array (1 .. Total);
            Err     : Error;
         begin
            for Dir in Direction loop
               for Nrm of All_Norms loop
                  M.Fft_Batch (X, Offsets, Dir, Nrm, Out_A, Scratch, Err);
                  Assert (Err.Kind = Ok, Label & " batch: " & Message (Err));
                  M.Fft_Batch_U
                    (X, Sd, Offsets, Dir, Nrm, Out_B, Var, Scratch, Err);
                  Assert (Err.Kind = Ok, Label & " batch u: " & Message (Err));
                  Assert (Out_A = Out_B, Label & " u keeps the bits");
                  for I in Lengths'Range loop
                     declare
                        Lo  : constant Natural := Offsets (I) + 1;
                        Hi  : constant Natural := Offsets (I + 1);
                        One : D.Complex_Array (Lo .. Hi);
                        V1  : D.Variance_Array (Lo .. Hi);
                        S1  :
                          D.Complex_Array
                            (1 .. F.Fft_Scratch_Len (Lengths (I)));
                     begin
                        if Hi >= Lo then
                           F.Fft (X (Lo .. Hi), Dir, Nrm, One, S1, Err);
                           Assert (One = Out_A (Lo .. Hi), Label & " row");
                           F.Fft_U
                             (X (Lo .. Hi),
                              Sd (Lo .. Hi),
                              Dir,
                              Nrm,
                              One,
                              V1,
                              S1,
                              Err);
                           Assert
                             (V1 = Var (Lo .. Hi), Label & " row variance");
                        end if;
                     end;
                  end loop;
               end loop;
            end loop;
         end;
      end Check_Batch;

      procedure Test_Batches (T : in out Fixture) is
         pragma Unreferenced (T);
         Empty : constant A.Index_Array (1 .. 0) := [];
      begin
         Check_Batch (Empty, 70);
         Check_Batch ([0], 71);
         Check_Batch ([5], 72);
         Check_Batch ([3, 0, 8, 1, 0], 73);
         Check_Batch ([16, 7, 9, 12, 2], 74);
         Check_Batch ([1009, 6], 75);
      end Test_Batches;

      procedure Test_Mixed_Errors (T : in out Fixture) is
         pragma Unreferenced (T);
         X     : constant D.Complex_Array := Samples (6, 5);
         Fou   : constant M.Kind_Array := [(Class => Fourier, Dir => Forward)];
         Two   : constant M.Kind_Array :=
           [(Class => No_Transform), (Class => Fourier, Dir => Forward)];
         Out_V : D.Complex_Array (1 .. 6);
         Sc    :
           D.Complex_Array (1 .. M.Transform_Axes_Scratch_Len ([2, 3], Two));
         Bad   : constant D.Complex_Array (1 .. 6) :=
           [others => (Re => Fl.Not_A_Number, Im => 0.0)];
         Err   : Error;

         procedure Call
           (Xs    : D.Complex_Array;
            Shape : A.Index_Array;
            Kinds : M.Kind_Array;
            Count : Natural;
            Avail : Natural;
            Want  : Status_Kind;
            Name  : String) is
         begin
            M.Transform_Axes
              (Xs,
               Shape,
               Kinds,
               Backward,
               Out_V (1 .. Count),
               Sc (1 .. Avail),
               Err);
            Expect (Err, Want, Name, "transform_axes " & Name);
         end Call;

         procedure Batch
           (Offsets : A.Index_Array;
            Count   : Natural;
            Avail   : Natural;
            Name    : String)
         is
            Scratch : D.Complex_Array (1 .. 8);
         begin
            M.Fft_Batch
              (X,
               Offsets,
               Forward,
               Backward,
               Out_V (1 .. Count),
               Scratch (1 .. Avail),
               Err);
            Assert
              (Err.Kind /= Ok and then Name_Of (Err) = Name,
               Label & " batch " & Name & ": " & Message (Err));
         end Batch;
      begin
         Call (X, [2, 3], Fou, 6, Sc'Length, Length, "kinds");
         Call (X, [0, 3], Two, 6, Sc'Length, Invalid_Input, "shape");
         Call (X (1 .. 5), [2, 3], Two, 6, Sc'Length, Length, "x");
         Call (X, [2, 3], Two, 6, 1, Length, "scratch");
         Call (Bad, [2, 3], Two, 6, Sc'Length, Invalid_Input, "x");
         Call
           (X,
            [6, 1],
            [(Class => No_Transform), (Class => Real_Transform, Kind => Dct1)],
            6,
            Sc'Length,
            Length,
            "shape");
         Call (X, [2, 3], Two, 5, Sc'Length, Length, "out");
         Call
           (X,
            [6],
            [(Class => Real_Transform, Kind => Dct5)],
            6,
            Sc'Length,
            Invalid_Input,
            "kinds");
         Batch ([1, 6], 6, 8, "offsets");
         Batch ([0, 5], 6, 8, "offsets");
         Batch ([0, 4, 3, 6], 6, 8, "offsets");
         Batch ([0, 6], 6, 1, "scratch");
         Batch ([0, 6], 5, 8, "out");
         declare
            Offsets : constant A.Index_Array (1 .. 0) := [];
         begin
            Batch (Offsets, 6, 8, "offsets");
         end;
         Assert
           (M.Transform_Axes_Scratch_Len
              ([2, 3], [(Class => No_Transform), (Class => No_Transform)])
            = 0,
            "no scratch for no transform");
      end Test_Mixed_Errors;

      procedure Check_Std_Dev_Names is
         X     : constant D.Complex_Array := Samples (6, 6);
         Kinds : constant M.Kind_Array :=
           [(Class => Fourier, Dir => Forward),
            (Class => Real_Transform, Kind => Dct2)];
         Sc    :
           D.Complex_Array (1 .. M.Transform_Axes_Scratch_Len ([2, 3], Kinds));
         Out_V : D.Complex_Array (1 .. 6);
         Var   : D.Variance_Array (1 .. 6);
         Err   : Error;
         Nan   : constant Real := Fl.Not_A_Number;

         procedure Try (Sd : D.Complex_Array) is
         begin
            M.Transform_Axes_U
              (X, Sd, [2, 3], Kinds, Backward, Out_V, Var, Sc, Err);
            Expect (Err, Err.Kind, "std_dev", "transform_axes_u");
            Assert (Err.Kind /= Ok, "an error");
            M.Fft_Batch_U
              (X, Sd, [0, 2, 6], Forward, Backward, Out_V, Var, Sc, Err);
            Expect (Err, Err.Kind, "std_dev", "fft_batch_u");
            Assert (Err.Kind /= Ok, "an error");
         end Try;
      begin
         Try ([(Re => -1.0, Im => 0.0)]);
         Try ([(Re => 0.0, Im => Nan)]);
         Try ([(Re => Fl.Infinity, Im => 0.0)]);
         Try ([1 .. 4 => (Re => 1.0, Im => 1.0)]);
         Try (D.Complex_Array'(1 .. 0 => Ty.Complex_Zero));
      end Check_Std_Dev_Names;

      procedure Check_Variance
        (Shape : A.Index_Array;
         Kinds : M.Kind_Array;
         Nrm   : Norm;
         Seed  : Natural)
      is
         Total : Natural := 1;
      begin
         for N of Shape loop
            Total := Total * N;
         end loop;
         declare
            X     : constant D.Complex_Array := Samples (Total, 11 + Seed);
            Sd    : constant D.Complex_Array := Spread (Total, 55 + Seed);
            Out_V : D.Complex_Array (1 .. Total);
            Var   : D.Variance_Array (1 .. Total);
            Sc    :
              D.Complex_Array
                (1 .. M.Transform_Axes_Scratch_Len (Shape, Kinds));
            Want  : array (1 .. Total, 1 .. 3) of Long_Float :=
              [others => [others => 0.0]];
            Err   : Error;
            Limit : constant Long_Float := 4096.0 * Eps;
         begin
            M.Transform_Axes_U (X, Sd, Shape, Kinds, Nrm, Out_V, Var, Sc, Err);
            Assert (Err.Kind = Ok, Label & " axes u: " & Message (Err));
            Assert
              (Out_V = Run_Mixed (X, Shape, Kinds, Nrm),
               Label & " values keep their bits");
            for J in 1 .. Total loop
               declare
                  E : D.Complex_Array (1 .. Total) :=
                    [others => Ty.Complex_Zero];
                  P : constant Long_Float := Fl.To_F64 (Sd (J).Re)**2;
                  Q : constant Long_Float := Fl.To_F64 (Sd (J).Im)**2;
               begin
                  E (J) := (Re => 1.0, Im => 0.0);
                  declare
                     Col : constant D.Complex_Array :=
                       Run_Mixed (E, Shape, Kinds, Nrm);
                  begin
                     for I in 1 .. Total loop
                        declare
                           Cr : constant Long_Float := Fl.To_F64 (Col (I).Re);
                           Ci : constant Long_Float := Fl.To_F64 (Col (I).Im);
                        begin
                           Want (I, 1) :=
                             Want (I, 1) + Cr * Cr * P + Ci * Ci * Q;
                           Want (I, 2) :=
                             Want (I, 2) + Ci * Ci * P + Cr * Cr * Q;
                           Want (I, 3) := Want (I, 3) + Cr * Ci * (P - Q);
                        end;
                     end loop;
                  end;
               end;
            end loop;
            for I in 1 .. Total loop
               declare
                  Big : constant Long_Float :=
                    Long_Float'Max
                      (Long_Float'Max (Want (I, 1), Want (I, 2)), 1.0E-300);
               begin
                  Assert
                    (abs (Fl.To_F64 (Var (I).Re) - Want (I, 1)) <= Limit * Big
                     and then abs (Fl.To_F64 (Var (I).Im) - Want (I, 2))
                              <= Limit * Big
                     and then abs (Fl.To_F64 (Var (I).Covariance)
                                   - Want (I, 3))
                              <= Limit * Big,
                     Label & " variance is the direct sum");
               end;
            end loop;
            M.Transform_Axes_U
              (X,
               [(Re => 0.0, Im => 0.0)],
               Shape,
               Kinds,
               Nrm,
               Out_V,
               Var,
               Sc,
               Err);
            Assert (Err.Kind = Ok, Label & " zero std_dev");
            Assert
              (Var = D.Variance_Array'(1 .. Total => Ty.Variance_Zero),
               Label & " zero std_dev gives zero");
         end;
      end Check_Variance;

      procedure Test_Axes_Variances (T : in out Fixture) is
         pragma Unreferenced (T);
         Kinds : constant M.Kind_Array := All_Axis_Kinds;

         function Shape_Of (I : Positive) return A.Index_Array
         is (case I is
               when 1      => [3, 4],
               when 2      => [4, 3],
               when 3      => [2, 3, 4],
               when others => [5, 1]);
      begin
         Check_Std_Dev_Names;
         for I in 1 .. 4 loop
            for Mi in 0 .. 9 loop
               declare
                  Shape : constant A.Index_Array := Shape_Of (I);
                  Pick  : constant M.Kind_Array :=
                    [Kinds (Kinds'First + Mi),
                     Kinds (Kinds'First + (Mi * 3 + I - 1) mod 10),
                     Kinds (Kinds'First + (Mi + 5) mod 10)];
                  Ks    : constant M.Kind_Array := Pick (1 .. Shape'Length);
                  Skip  : Boolean := False;
               begin
                  for Ax in Shape'Range loop
                     if Shape (Ax) < 2
                       and then Ks (Ax).Class = Real_Transform
                       and then Ks (Ax).Kind = Dct1
                     then
                        Skip := True;
                     end if;
                  end loop;
                  if not Skip then
                     Check_Variance (Shape, Ks, Backward, Mi);
                     Check_Variance (Shape, Ks, Ortho, Mi);
                  end if;
               end;
            end loop;
         end loop;
      end Test_Axes_Variances;

   end Tests;

   package F64 is new Tests (Long_Float, "f64");
   package F32 is new Tests (Float, "f32");

   package Caller is new AUnit.Test_Caller (Fixture);

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test
        (Caller.Create ("f64 cosine replay", F64.Test_Cosine_Replay'Access));
      S.Add_Test
        (Caller.Create ("f32 cosine replay", F32.Test_Cosine_Replay'Access));
      S.Add_Test
        (Caller.Create ("f64 mixed replay", F64.Test_Mixed_Replay'Access));
      S.Add_Test
        (Caller.Create ("f32 mixed replay", F32.Test_Mixed_Replay'Access));
      S.Add_Test
        (Caller.Create
           ("f64 inverse and energy", F64.Test_Inverse_Energy'Access));
      S.Add_Test
        (Caller.Create
           ("f32 inverse and energy", F32.Test_Inverse_Energy'Access));
      S.Add_Test
        (Caller.Create ("f64 cosine direct sum", F64.Test_Direct_Sum'Access));
      S.Add_Test
        (Caller.Create ("f32 cosine direct sum", F32.Test_Direct_Sum'Access));
      S.Add_Test
        (Caller.Create ("f64 cosine errors", F64.Test_Cosine_Errors'Access));
      S.Add_Test
        (Caller.Create ("f32 cosine errors", F32.Test_Cosine_Errors'Access));
      S.Add_Test
        (Caller.Create ("f64 buffer bounds", F64.Test_Buffer_Bounds'Access));
      S.Add_Test
        (Caller.Create ("f32 buffer bounds", F32.Test_Buffer_Bounds'Access));
      S.Add_Test
        (Caller.Create ("f64 types V to VIII", F64.Test_Extended'Access));
      S.Add_Test
        (Caller.Create ("f32 types V to VIII", F32.Test_Extended'Access));
      S.Add_Test
        (Caller.Create ("f64 mixed agree", F64.Test_Axes_Agree'Access));
      S.Add_Test
        (Caller.Create ("f32 mixed agree", F32.Test_Axes_Agree'Access));
      S.Add_Test (Caller.Create ("f64 batches", F64.Test_Batches'Access));
      S.Add_Test (Caller.Create ("f32 batches", F32.Test_Batches'Access));
      S.Add_Test
        (Caller.Create ("f64 mixed errors", F64.Test_Mixed_Errors'Access));
      S.Add_Test
        (Caller.Create ("f32 mixed errors", F32.Test_Mixed_Errors'Access));
      S.Add_Test
        (Caller.Create
           ("f64 mixed variances", F64.Test_Axes_Variances'Access));
      S.Add_Test
        (Caller.Create
           ("f32 mixed variances", F32.Test_Axes_Variances'Access));
      return S;
   end Suite;

end Cosine_Suite;
