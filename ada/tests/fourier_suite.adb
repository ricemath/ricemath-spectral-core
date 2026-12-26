with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Unbounded;
with AUnit.Assertions;       use AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Fixture_Reader;         use Fixture_Reader;
with Replay;
with Ricemath_Spectral_Core; use Ricemath_Spectral_Core;
with Ricemath_Spectral_Core.Generic_Axes;
with Ricemath_Spectral_Core.Generic_Dft;
with Ricemath_Spectral_Core.Generic_Float;
with Ricemath_Spectral_Core.Generic_Fourier;
with Ricemath_Spectral_Core.Generic_Kernel;
with Ricemath_Spectral_Core.Generic_Types;

package body Fourier_Suite is

   Fixture_Path : constant String := "tests/fixtures/values.tsv";

   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;

   type U64 is mod 2**64;

   type Int_Array is array (Positive range <>) of Integer;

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

   function Dir_Of (Name : String) return Direction
   is (if Name = "forward" then Forward else Inverse);

   function Norm_Of (Name : String) return Norm
   is (if Name = "backward"
       then Backward
       elsif Name = "ortho"
       then Ortho
       else Norm'(Forward));

   --  The name that an error carries.
   function Name_Of (E : Error) return String
   is (case E.Kind is
         when Invalid_Input => Image (E.Name),
         when Length        => Image (E.Length_Name),
         when Overflow      => Image (E.Function_Name),
         when others        => "");

   generic
      type Real is digits <>;
      Label : String;
      Tol : Long_Float;  --  the bound of the comparisons with direct sums
      Big : Long_Float;  --  the same bound for the large lengths
   package Tests is
      procedure Test_Fft_Replay (T : in out Fixture);
      procedure Test_Next_Fast_Len (T : in out Fixture);
      procedure Test_Axes_Replay (T : in out Fixture);
      procedure Test_Direct_Sum (T : in out Fixture);
      procedure Test_Real_Transforms (T : in out Fixture);
      procedure Test_Variances (T : in out Fixture);
      procedure Test_Fourier_Errors (T : in out Fixture);
      procedure Test_Axes_Rules (T : in out Fixture);
      procedure Test_Axes_Agree (T : in out Fixture);
      procedure Test_Axes_Variances (T : in out Fixture);
      procedure Test_Real_Axes (T : in out Fixture);
      procedure Test_Real_Axes_U (T : in out Fixture);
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
      package R is new Replay (Real);

      use type D.Complex_Array;
      use type D.Variance_Array;
      use type F.Real_Array;

      subtype Cx is Ty.Complex;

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

      function Reals (N, Seed : Natural) return F.Real_Array is
         Result : F.Real_Array (1 .. N);
      begin
         for I in Result'Range loop
            Result (I) := Fl.From_F64 (Noise (Seed, I));
         end loop;
         return Result;
      end Reals;

      --  Positive standard uncertainties.
      function Spread (N, Seed : Natural) return D.Complex_Array is
         Result : D.Complex_Array := Samples (N, Seed);
      begin
         for V of Result loop
            V := (Re => abs V.Re, Im => abs V.Im);
         end loop;
         return Result;
      end Spread;

      function Complexes (Field : String) return D.Complex_Array is
         V : constant Float_Array := Floats (Field, ',');
         C : D.Complex_Array (1 .. V'Length / 2);
      begin
         for I in C'Range loop
            C (I) :=
              (Re => Fl.From_F64 (V (V'First + 2 * (I - 1))),
               Im => Fl.From_F64 (V (V'First + 2 * (I - 1) + 1)));
         end loop;
         return C;
      end Complexes;

      function Reals_Of (Field : String) return F.Real_Array is
         V : constant Float_Array := Floats (Field, ',');
         C : F.Real_Array (1 .. V'Length);
      begin
         for I in C'Range loop
            C (I) := Fl.From_F64 (V (V'First + I - 1));
         end loop;
         return C;
      end Reals_Of;

      function Indexes (Field : String) return A.Index_Array is
         V : constant Float_Array := Floats (Field, ',');
         C : A.Index_Array (1 .. V'Length);
      begin
         for I in C'Range loop
            C (I) := Natural (V (V'First + I - 1));
         end loop;
         return C;
      end Indexes;

      function Flat (X : D.Complex_Array) return Float_Array is
         Result : Float_Array (1 .. 2 * X'Length);
      begin
         for I in X'Range loop
            Result (2 * (I - X'First) + 1) := Fl.To_F64 (X (I).Re);
            Result (2 * (I - X'First) + 2) := Fl.To_F64 (X (I).Im);
         end loop;
         return Result;
      end Flat;

      function Flat_R (X : F.Real_Array) return Float_Array is
         Result : Float_Array (1 .. X'Length);
      begin
         for I in X'Range loop
            Result (I - X'First + 1) := Fl.To_F64 (X (I));
         end loop;
         return Result;
      end Flat_R;

      --  The largest difference of two lists of complex numbers.
      function Diff (X, Y : D.Complex_Array) return Long_Float is
         Worst : Long_Float := 0.0;
      begin
         if X'Length /= Y'Length then
            return Long_Float'Last;
         end if;
         for I in X'Range loop
            declare
               J : constant Natural := Y'First + I - X'First;
            begin
               Worst :=
                 Long_Float'Max
                   (Worst,
                    Long_Float'Max
                      (abs (Fl.To_F64 (X (I).Re) - Fl.To_F64 (Y (J).Re)),
                       abs (Fl.To_F64 (X (I).Im) - Fl.To_F64 (Y (J).Im))));
            end;
         end loop;
         return Worst;
      end Diff;

      --  The transform of X with a scratch of the right length.
      function Run
        (X : D.Complex_Array; Dir : Direction; Nrm : Norm)
         return D.Complex_Array
      is
         Result  : D.Complex_Array (1 .. X'Length);
         Scratch : D.Complex_Array (1 .. F.Fft_Scratch_Len (X'Length));
         Err     : Error;
      begin
         F.Fft (X, Dir, Nrm, Result, Scratch, Err);
         Assert (Err.Kind = Ok, Label & ": fft: " & Message (Err));
         return Result;
      end Run;

      function Direct
        (X : D.Complex_Array; Dir : Direction; Nrm : Norm)
         return D.Complex_Array
      is
         Result : D.Complex_Array (1 .. X'Length);
         Err    : Error;
      begin
         D.Dft_Direct (X, Dir, Nrm, Result, Err);
         Assert (Err.Kind = Ok, Label & ": dft: " & Message (Err));
         return Result;
      end Direct;

      --  The transform along axes.
      function Run_N
        (X     : D.Complex_Array;
         Shape : A.Index_Array;
         Axes  : A.Index_Array;
         Dir   : Direction;
         Nrm   : Norm) return D.Complex_Array
      is
         Result  : D.Complex_Array (1 .. X'Length);
         Scratch : D.Complex_Array (1 .. A.Fftn_Scratch_Len (Shape, Axes));
         Err     : Error;
      begin
         A.Fftn (X, Shape, Axes, Dir, Nrm, Result, Scratch, Err);
         Assert (Err.Kind = Ok, Label & ": fftn: " & Message (Err));
         return Result;
      end Run_N;

      procedure Test_Fft_Replay (T : in out Fixture) is
         pragma Unreferenced (T);
         Tab  : constant Fixture_Reader.Table := Read (Fixture_Path);
         Seen : Natural := 0;
      begin
         for I in 1 .. Natural (Tab.Rows.Length) loop
            declare
               Name : constant String := Field (Tab, I, "function");
               Args : constant Field_Vectors.Vector :=
                 Split (Field (Tab, I, "args"), ';');
               Note : constant String := Label & " " & Name & " row" & I'Image;
            begin
               if Name = "dft" then
                  declare
                     X   : constant D.Complex_Array :=
                       Complexes (Text (Args, 3));
                     Got : constant D.Complex_Array :=
                       Run
                         (X,
                          Dir_Of (Text (Args, 1)),
                          Norm_Of (Text (Args, 2)));
                  begin
                     Assert
                       (R.Compare
                          (Flat (Got),
                           Floats (Field (Tab, I, "value"), ','),
                           R.Scale_Limit
                             (16.0, To_Float (Field (Tab, I, "scale"))))
                        = "",
                        Note);
                  end;
                  Seen := Seen + 1;
               elsif Name = "rfft" then
                  declare
                     X       : constant F.Real_Array :=
                       Reals_Of (Text (Args, 1));
                     Got     : D.Complex_Array (1 .. X'Length / 2 + 1);
                     Scratch :
                       D.Complex_Array (1 .. F.Fft_Scratch_Len (X'Length));
                     Err     : Error;
                  begin
                     F.Rfft (X, Backward, Got, Scratch, Err);
                     Assert (Err.Kind = Ok, Note & ": " & Message (Err));
                     Assert
                       (R.Compare
                          (Flat (Got),
                           Floats (Field (Tab, I, "value"), ','),
                           R.Scale_Limit
                             (16.0, To_Float (Field (Tab, I, "scale"))))
                        = "",
                        Note);
                  end;
                  Seen := Seen + 1;
               elsif Name = "dft_u" then
                  declare
                     Sd      : constant D.Complex_Array :=
                       Complexes (Text (Args, 2));
                     N       : constant Natural := Sd'Length;
                     X       : constant D.Complex_Array (1 .. N) :=
                       [others => (Re => 1.0, Im => 0.0)];
                     Way     : constant Direction := Dir_Of (Text (Args, 1));
                     Got     : D.Complex_Array (1 .. N);
                     Var     : D.Variance_Array (1 .. N);
                     Scratch : D.Complex_Array (1 .. F.Fft_Scratch_Len (N));
                     Flatv   : Float_Array (1 .. 3 * N);
                     Err     : Error;
                     Nr      : constant Real := Fl.From_F64 (Long_Float (N));
                  begin
                     F.Fft_U (X, Sd, Way, Backward, Got, Var, Scratch, Err);
                     Assert (Err.Kind = Ok, Note & ": " & Message (Err));
                     for J in 1 .. N loop
                        declare
                           Scale : constant Real :=
                             (if Way = Inverse then Nr * Nr else 1.0);
                        begin
                           Flatv (3 * J - 2) := Fl.To_F64 (Var (J).Re * Scale);
                           Flatv (3 * J - 1) := Fl.To_F64 (Var (J).Im * Scale);
                           Flatv (3 * J) :=
                             Fl.To_F64 (Var (J).Covariance * Scale);
                        end;
                     end loop;
                     Assert
                       (R.Compare
                          (Flatv,
                           Floats (Field (Tab, I, "value"), ','),
                           R.Scale_Limit
                             (32.0, To_Float (Field (Tab, I, "scale"))))
                        = "",
                        Note);
                     Assert
                       (Got = Run (X, Way, Backward), Note & ": same bits");
                  end;
                  Seen := Seen + 1;
               end if;
            end;
         end loop;
         Assert (Seen >= 40, Label & ": rows of dft, rfft and dft_u ran");
      end Test_Fft_Replay;

      procedure Test_Next_Fast_Len (T : in out Fixture) is
         pragma Unreferenced (T);
         Tab    : constant Fixture_Reader.Table := Read (Fixture_Path);
         Seen   : Natural := 0;
         Result : Natural;
         Err    : Error;
      begin
         for I in 1 .. Natural (Tab.Rows.Length) loop
            if Field (Tab, I, "function") = "next_fast_len" then
               F.Next_Fast_Len
                 (Natural (To_Float (Field (Tab, I, "args"))), Result, Err);
               Assert (Err.Kind = Ok, Label & ": next_fast_len");
               Assert
                 (Long_Float (Result) = To_Float (Field (Tab, I, "value")),
                  Label & ": next_fast_len row" & I'Image);
               Seen := Seen + 1;
            end if;
         end loop;
         Assert (Seen > 0, Label & ": next_fast_len rows exist");
         F.Next_Fast_Len (0, Result, Err);
         Assert (Err.Kind = Invalid_Input, Label & ": n = 0 is an error");
         Assert (Name_Of (Err) = "n", Label & ": n = 0 names n");
         F.Next_Fast_Len (Natural'Last, Result, Err);
         Assert (Err.Kind = Overflow, Label & ": a result that does not fit");
         Assert (K.Is_Smooth (1080) and then not K.Is_Smooth (1031), "smooth");
      end Test_Next_Fast_Len;

      procedure Test_Axes_Replay (T : in out Fixture) is
         pragma Unreferenced (T);
         Tab  : constant Fixture_Reader.Table := Read (Fixture_Path);
         Seen : Natural := 0;
         Eps  : constant Long_Float := Long_Float (Real'Epsilon);
      begin
         for I in 1 .. Natural (Tab.Rows.Length) loop
            declare
               Name : constant String := Field (Tab, I, "function");
               Args : constant Field_Vectors.Vector :=
                 Split (Field (Tab, I, "args"), ';');
               Want : constant Float_Array :=
                 Floats (Field (Tab, I, "value"), ',');
               Note : constant String := Label & " " & Name & " row" & I'Image;
            begin
               if Name = "fftn" then
                  declare
                     X   : constant D.Complex_Array :=
                       Complexes (Text (Args, 3));
                     Got : constant D.Complex_Array :=
                       Run_N
                         (X,
                          Indexes (Text (Args, 1)),
                          Indexes (Text (Args, 2)),
                          Forward,
                          Backward);
                  begin
                     Assert
                       (R.Compare
                          (Flat (Got),
                           Want,
                           R.Scale_Limit
                             (16.0, To_Float (Field (Tab, I, "scale"))))
                        = "",
                        Note);
                  end;
                  Seen := Seen + 1;
               elsif Name = "fftfreq" or else Name = "rfftfreq" then
                  declare
                     N       : constant Natural :=
                       Natural (To_Float (Text (Args, 1)));
                     Spacing : constant Real :=
                       Fl.From_F64 (To_Float (Text (Args, 2)));
                     Got     : F.Real_Array (1 .. Want'Length);
                     Err     : Error;
                     Top     : Long_Float := 1.0;
                  begin
                     for V of Want loop
                        Top := Long_Float'Max (Top, abs V);
                     end loop;
                     if Name = "fftfreq" then
                        A.Fftfreq (Spacing, Got, Err);
                     else
                        A.Rfftfreq (N, Spacing, Got, Err);
                     end if;
                     Assert (Err.Kind = Ok, Note & ": " & Message (Err));
                     Assert
                       (R.Compare (Flat_R (Got), Want, 4.0 * Eps * Top) = "",
                        Note);
                  end;
                  Seen := Seen + 1;
               end if;
            end;
         end loop;
         Assert (Seen >= 20, Label & ": rows of fftn and the frequencies ran");
      end Test_Axes_Replay;

      procedure Test_Direct_Sum (T : in out Fixture) is
         pragma Unreferenced (T);
         Lengths : constant array (1 .. 5) of Positive :=
           [1009, 1000, 1024, 2187, 1031];
      begin
         for N in 1 .. 200 loop
            declare
               X : constant D.Complex_Array := Samples (N, N);
            begin
               for Way in Direction loop
                  Assert
                    (Diff (Run (X, Way, Ortho), Direct (X, Way, Ortho)) < Tol,
                     Label & ": fft equals the direct sum, n =" & N'Image);
               end loop;
               Assert
                 (Diff (Run (Run (X, Forward, Backward), Inverse, Backward), X)
                  < Tol,
                  Label & ": round trip, n =" & N'Image);
            end;
         end loop;
         for N of Lengths loop
            declare
               X : constant D.Complex_Array := Samples (N, 7);
            begin
               Assert
                 (Diff
                    (Run (X, Forward, Backward), Direct (X, Forward, Backward))
                  < Big,
                  Label & ": large length," & N'Image);
            end;
         end loop;
      end Test_Direct_Sum;

      procedure Test_Real_Transforms (T : in out Fixture) is
         pragma Unreferenced (T);
      begin
         for N in 1 .. 100 loop
            declare
               X       : constant F.Real_Array := Reals (N, 3 + N);
               Whole   : D.Complex_Array (1 .. N);
               Half    : D.Complex_Array (1 .. N / 2 + 1);
               Back    : F.Real_Array (1 .. N);
               Cx_In   : D.Complex_Array (1 .. N);
               Scratch : D.Complex_Array (1 .. F.Fft_Scratch_Len (N));
               Err     : Error;
            begin
               for I in X'Range loop
                  Cx_In (I) := (Re => X (I), Im => 0.0);
               end loop;
               F.Fft (Cx_In, Forward, Norm'(Forward), Whole, Scratch, Err);
               Assert (Err.Kind = Ok, "fft");
               F.Rfft (X, Norm'(Forward), Half, Scratch, Err);
               Assert (Err.Kind = Ok, "rfft");
               Assert
                 (Diff (Half, Whole (1 .. N / 2 + 1)) < Tol,
                  Label & ": rfft equals fft, n =" & N'Image);
               F.Irfft (Half, Norm'(Forward), Back, Scratch, Err);
               Assert (Err.Kind = Ok, "irfft");
               for I in X'Range loop
                  Assert
                    (abs (Fl.To_F64 (X (I)) - Fl.To_F64 (Back (I))) < Tol,
                     Label & ": irfft round trip, n =" & N'Image);
               end loop;
            end;
         end loop;
         declare
            X       : constant D.Complex_Array (1 .. 3) :=
              [(Re => 1.0, Im => 5.0),
               (Re => 2.0, Im => 1.0),
               (Re => 3.0, Im => 9.0)];
            Output  : F.Real_Array (1 .. 4);
            Scratch : D.Complex_Array (1 .. F.Fft_Scratch_Len (4));
            Err     : Error;
         begin
            F.Irfft (X, Norm'(Forward), Output, Scratch, Err);
            Assert (Err.Kind = Ok, "irfft example");
            Assert
              (Output = F.Real_Array'[8.0, -4.0, 0.0, 0.0],
               Label & ": the last bin of an even irfft counts once");
         end;
      end Test_Real_Transforms;

      Extra : constant array (1 .. 3) of Positive := [97, 128, 150];

      procedure Test_Variances (T : in out Fixture) is
         pragma Unreferenced (T);

         procedure Check_Fft_U (N : Positive) is
            X       : constant D.Complex_Array := Samples (N, 11);
            Sd      : constant D.Complex_Array := Spread (N, 12);
            Scratch : D.Complex_Array (1 .. F.Fft_Scratch_Len (N));
            Err     : Error;
         begin
            for Way in Direction loop
               declare
                  Got  : D.Complex_Array (1 .. N);
                  Var  : D.Variance_Array (1 .. N);
                  Want : D.Complex_Array (1 .. N);
                  Vb   : D.Variance_Array (1 .. N);
               begin
                  F.Fft_U (X, Sd, Way, Ortho, Got, Var, Scratch, Err);
                  Assert (Err.Kind = Ok, "fft_u");
                  D.Dft_Direct_U (X, Sd, Way, Ortho, Want, Vb, Err);
                  Assert (Err.Kind = Ok, "dft_direct_u");
                  Assert (Got = Run (X, Way, Ortho), "same bits");
                  for J in 1 .. N loop
                     Assert
                       (abs (Fl.To_F64 (Var (J).Re - Vb (J).Re)) < Tol
                        and then abs (Fl.To_F64 (Var (J).Im - Vb (J).Im)) < Tol
                        and then abs (Fl.To_F64
                                        (Var (J).Covariance
                                         - Vb (J).Covariance))
                                 < Tol,
                        Label & ": fft_u variance, n =" & N'Image);
                  end loop;
               end;
            end loop;
         end Check_Fft_U;

         procedure Check_Rfft_U (N : Positive) is
            X       : constant F.Real_Array := Reals (N, 5);
            Sd      : F.Real_Array := Reals (N, 6);
            Sdc     : D.Complex_Array (1 .. N);
            Xc      : D.Complex_Array (1 .. N);
            H       : constant Natural := N / 2 + 1;
            Got     : D.Complex_Array (1 .. H);
            Plain   : D.Complex_Array (1 .. H);
            Var     : D.Variance_Array (1 .. H);
            Want    : D.Complex_Array (1 .. N);
            Vb      : D.Variance_Array (1 .. N);
            Scratch : D.Complex_Array (1 .. F.Fft_Scratch_Len (N));
            Err     : Error;
         begin
            for I in Sd'Range loop
               Sd (I) := abs Sd (I);
               Sdc (I) := (Re => Sd (I), Im => 0.0);
               Xc (I) := (Re => X (I), Im => 0.0);
            end loop;
            F.Rfft_U (X, Sd, Backward, Got, Var, Scratch, Err);
            Assert (Err.Kind = Ok, "rfft_u");
            F.Rfft (X, Backward, Plain, Scratch, Err);
            Assert (Got = Plain, "rfft_u has the bits of rfft");
            D.Dft_Direct_U (Xc, Sdc, Forward, Backward, Want, Vb, Err);
            for J in 1 .. H loop
               Assert
                 (abs (Fl.To_F64 (Var (J).Re - Vb (J).Re)) < Tol
                  and then abs (Fl.To_F64 (Var (J).Im - Vb (J).Im)) < Tol
                  and then abs (Fl.To_F64
                                  (Var (J).Covariance - Vb (J).Covariance))
                           < Tol,
                  Label & ": rfft_u variance, n =" & N'Image);
            end loop;
            Sd := [others => 0.0];
            F.Rfft_U (X, Sd, Backward, Got, Var, Scratch, Err);
            Assert (Err.Kind = Ok, "rfft_u, zero");
            Assert
              (Var = D.Variance_Array'(Var'Range => Ty.Variance_Zero),
               Label & ": zero std_dev gives zero variance");
         end Check_Rfft_U;

         procedure Check_Irfft_U (N : Positive) is
            H       : constant Natural := N / 2 + 1;
            X       : constant D.Complex_Array := Samples (H, 21);
            Sd      : constant D.Complex_Array := Spread (H, 22);
            Got     : F.Real_Array (1 .. N);
            Plain   : F.Real_Array (1 .. N);
            U       : F.Real_Array (1 .. N);
            Scratch : D.Complex_Array (1 .. F.Fft_Scratch_Len (N));
            Err     : Error;
            Nf      : constant Long_Float := Long_Float (N);
         begin
            F.Irfft_U (X, Sd, Backward, Got, U, Scratch, Err);
            Assert (Err.Kind = Ok, "irfft_u");
            F.Irfft (X, Backward, Plain, Scratch, Err);
            Assert (Got = Plain, "irfft_u has the bits of irfft");
            for J in 0 .. N - 1 loop
               declare
                  Var : Long_Float := 0.0;
               begin
                  for Bin in 0 .. H - 1 loop
                     declare
                        S      : constant Cx := Sd (Sd'First + Bin);
                        Angle  : constant Long_Float :=
                          6.283185307179586
                          * Long_Float ((J * Bin) mod N)
                          / Nf;
                        Single : constant Boolean :=
                          Bin = 0 or else 2 * Bin = N;
                        Wa     : constant Long_Float :=
                          (if Single
                           then 1.0
                           else
                             2.0
                             * Ada.Numerics.Long_Elementary_Functions.Cos
                                 (Angle));
                        Wb     : constant Long_Float :=
                          (if Single
                           then 0.0
                           else
                             2.0
                             * Ada.Numerics.Long_Elementary_Functions.Sin
                                 (Angle));
                        Sr     : constant Long_Float := Fl.To_F64 (S.Re);
                        Si     : constant Long_Float := Fl.To_F64 (S.Im);
                     begin
                        Var := Var + Wa * Wa * Sr * Sr + Wb * Wb * Si * Si;
                     end;
                  end loop;
                  Assert
                    (abs (Fl.To_F64 (U (J + 1))
                          - Ada.Numerics.Long_Elementary_Functions.Sqrt
                              (Var / (Nf * Nf)))
                     < Tol,
                     Label & ": irfft_u std dev, n =" & N'Image);
               end;
            end loop;
            F.Irfft_U
              (X,
               D.Complex_Array'[1 => Ty.Complex_Zero],
               Backward,
               Got,
               U,
               Scratch,
               Err);
            Assert (Err.Kind = Ok, "irfft_u, zero");
            Assert (U = F.Real_Array'(U'Range => 0.0), "zero std_dev gives 0");
         end Check_Irfft_U;
      begin
         for N in 1 .. 40 loop
            Check_Fft_U (N);
            Check_Rfft_U (N);
            Check_Irfft_U (N);
         end loop;
         for N of Extra loop
            Check_Fft_U (N);
         end loop;
      end Test_Variances;

      Bad : constant array (1 .. 3) of Real :=
        [-1.0, Fl.Not_A_Number, Fl.Infinity];

      procedure Test_Fourier_Errors (T : in out Fixture) is
         pragma Unreferenced (T);
         X       : D.Complex_Array (1 .. 7) :=
           [others => (Re => 1.0, Im => 0.0)];
         Output  : D.Complex_Array (1 .. 7) := [others => Ty.Complex_Zero];
         Empty   : constant D.Complex_Array (1 .. 0) := [];
         Empty2  : D.Complex_Array (1 .. 0);
         Scratch : D.Complex_Array (1 .. F.Fft_Scratch_Len (7));
         Half    : D.Complex_Array (1 .. 4) := [others => Ty.Complex_Zero];
         Real7   : F.Real_Array (1 .. 7) := [others => 0.0];
         Err     : Error;

         procedure Expect (Kind : Status_Kind; Name : String; Note : String) is
         begin
            Assert (Err.Kind = Kind, Label & ": " & Note & " kind");
            Assert (Name_Of (Err) = Name, Label & ": " & Note & " name");
         end Expect;
      begin
         F.Fft (Empty, Forward, Backward, Empty2, Scratch, Err);
         Expect (Length, "x", "empty x");
         F.Fft (X, Forward, Backward, Output (1 .. 6), Scratch, Err);
         Expect (Length, "out", "short out");
         F.Fft
           (X,
            Forward,
            Backward,
            Output,
            Scratch (1 .. F.Fft_Scratch_Len (7) - 1),
            Err);
         Expect (Length, "scratch", "short scratch");
         X (4).Im := Fl.Not_A_Number;
         F.Fft (X, Forward, Backward, Output, Scratch, Err);
         Expect (Invalid_Input, "x", "NaN in x");
         X (4).Im := 1.0;
         F.Rfft (Reals (7, 1), Backward, Half (1 .. 3), Scratch, Err);
         Expect (Length, "out", "short rfft out");
         F.Rfft
           (F.Real_Array'(1 .. 7 => Fl.Infinity),
            Backward,
            Half,
            Scratch,
            Err);
         Expect (Invalid_Input, "x", "infinite rfft x");
         F.Irfft (Half (1 .. 3), Backward, Real7, Scratch, Err);
         Expect (Length, "x", "short irfft x");
         F.Irfft (Half, Backward, Real7, Scratch (1 .. 3), Err);
         Expect (Length, "scratch", "short irfft scratch");
         Assert
           (Output = D.Complex_Array'(1 .. 7 => Ty.Complex_Zero),
            Label & ": out is unchanged after an error");
         for S of Bad loop
            declare
               Var4  : D.Variance_Array (1 .. 4);
               Out4  : D.Complex_Array (1 .. 4);
               X4    : constant D.Complex_Array (1 .. 4) :=
                 [others => (Re => 1.0, Im => 0.0)];
               Sc4   : D.Complex_Array (1 .. F.Fft_Scratch_Len (4));
               One   : constant D.Complex_Array (1 .. 1) :=
                 [1 => (Re => S, Im => 0.0)];
               Four  : constant D.Complex_Array (1 .. 4) :=
                 [others => (Re => 0.0, Im => S)];
               Hv    : D.Variance_Array (1 .. 3);
               Ho    : D.Complex_Array (1 .. 3);
               Rr, U : F.Real_Array (1 .. 4);
            begin
               F.Fft_U (X4, One, Forward, Backward, Out4, Var4, Sc4, Err);
               Expect (Invalid_Input, "std_dev", "one bad std_dev");
               F.Fft_U (X4, Four, Forward, Backward, Out4, Var4, Sc4, Err);
               Expect (Invalid_Input, "std_dev", "bad std_dev");
               F.Rfft_U
                 (F.Real_Array'(1 .. 4 => 1.0),
                  F.Real_Array'[1 => S],
                  Backward,
                  Ho,
                  Hv,
                  Sc4,
                  Err);
               Expect (Invalid_Input, "std_dev", "bad rfft_u std_dev");
               F.Irfft_U (Ho, One, Backward, Rr, U, Sc4, Err);
               Expect (Invalid_Input, "std_dev", "bad irfft_u std_dev");
            end;
         end loop;
         declare
            Var4 : D.Variance_Array (1 .. 4);
            Out4 : D.Complex_Array (1 .. 4);
            X4   : constant D.Complex_Array (1 .. 4) :=
              [others => (Re => 1.0, Im => 0.0)];
            Sc4  : D.Complex_Array (1 .. F.Fft_Scratch_Len (4));
         begin
            F.Fft_U
              (X4,
               D.Complex_Array'(1 .. 3 => Ty.Complex_Zero),
               Forward,
               Backward,
               Out4,
               Var4,
               Sc4,
               Err);
            Expect (Length, "std_dev", "std_dev of length 3");
         end;
      end Test_Fourier_Errors;

      procedure Test_Axes_Rules (T : in out Fixture) is
         pragma Unreferenced (T);
         X       : D.Complex_Array := Samples (12, 1);
         Output  : D.Complex_Array (1 .. 12);
         Scratch : D.Complex_Array (1 .. 64);
         Err     : Error;
         Freq    : F.Real_Array (1 .. 4) := [others => 0.0];

         procedure Call
           (Shape, Axes : A.Index_Array;
            Xs          : D.Complex_Array;
            O, S        : Natural;
            Kind        : Status_Kind;
            Name        : String) is
         begin
            A.Fftn
              (Xs,
               Shape,
               Axes,
               Forward,
               Backward,
               Output (1 .. O),
               Scratch (1 .. S),
               Err);
            Assert (Err.Kind = Kind, Label & ": kind for " & Name);
            Assert (Name_Of (Err) = Name, Label & ": name " & Name);
         end Call;

         Odd : Int_Array := [1, 2, 3];
         procedure Shift is new A.Fftshift (Integer, Int_Array);
      begin
         Call ([3, 4], [0, 0], X, 12, 64, Invalid_Input, "axes");
         Call ([3, 4], [2], X, 12, 64, Invalid_Input, "axes");
         Call ([3, 0], [0], X, 12, 64, Invalid_Input, "shape");
         Call ([3, 4], [0], X (1 .. 11), 12, 64, Length, "x");
         Call ([3, 4], [0], X, 11, 64, Length, "out");
         Call ([3, 4], [0, 1], X, 12, 3, Length, "scratch");
         X (4).Re := Fl.Not_A_Number;
         Call ([3, 4], [0], X, 12, 64, Invalid_Input, "x");
         A.Fftfreq (0.0, Freq, Err);
         Assert
           (Err.Kind = Invalid_Input and then Name_Of (Err) = "spacing",
            "zero spacing");
         A.Fftfreq (Fl.Not_A_Number, Freq, Err);
         Assert (Err.Kind = Invalid_Input, "NaN spacing");
         A.Fftfreq (1.0, Freq (1 .. 0), Err);
         Assert
           (Err.Kind = Length and then Name_Of (Err) = "out", "empty out");
         A.Rfftfreq (4, 1.0, Freq, Err);
         Assert
           (Err.Kind = Length and then Name_Of (Err) = "out", "rfftfreq out");
         A.Rfftfreq (0, 1.0, Freq, Err);
         Assert (Err.Kind = Length and then Name_Of (Err) = "n", "rfftfreq n");
         Shift (Odd, [4], [0], Err);
         Assert (Err.Kind = Length, "a shape that does not fit x");
         Shift (Odd, [3], [1], Err);
         Assert (Err.Kind = Invalid_Input, "an axis not in the shape");
      end Test_Axes_Rules;

      procedure Test_Axes_Agree (T : in out Fixture) is
         pragma Unreferenced (T);

         procedure Shift is new A.Fftshift (Integer, Int_Array);
         procedure Unshift is new A.Ifftshift (Integer, Int_Array);

         procedure One_By_One (Shape : A.Index_Array; Seed : Natural) is
            Total : Natural := 1;
            Rank  : constant Natural := Shape'Length;
         begin
            for N of Shape loop
               Total := Total * N;
            end loop;
            declare
               X    : constant D.Complex_Array := Samples (Total, Seed);
               Axes : A.Index_Array (1 .. Rank);
            begin
               for I in Axes'Range loop
                  Axes (I) := I - 1;
               end loop;
               for Way in Direction loop
                  declare
                     Together : constant D.Complex_Array :=
                       Run_N (X, Shape, Axes, Way, Ortho);
                     Step     : D.Complex_Array := X;
                  begin
                     for I in reverse Axes'Range loop
                        Step :=
                          Run_N (Step, Shape, [1 => Axes (I)], Way, Ortho);
                     end loop;
                     Assert
                       (Diff (Together, Step) < Tol,
                        Label & ": one axis at a time, rank" & Rank'Image);
                  end;
               end loop;
            end;
         end One_By_One;

         procedure Check_Shift
           (Count : Positive; Shape, Axes : A.Index_Array; Want : Int_Array)
         is
            X    : Int_Array (1 .. Count);
            Orig : Int_Array (1 .. Count);
            Err  : Error;
         begin
            for I in X'Range loop
               X (I) := I - 1;
            end loop;
            Orig := X;
            Shift (X, Shape, Axes, Err);
            Assert (Err.Kind = Ok, "fftshift");
            Assert (Want'Length = 0 or else X = Want, "fftshift, numpy");
            Unshift (X, Shape, Axes, Err);
            Assert (Err.Kind = Ok and then X = Orig, "ifftshift inverts");
         end Check_Shift;
      begin
         One_By_One ([7], 40);
         One_By_One ([3, 4], 41);
         One_By_One ([5, 1, 6], 42);
         One_By_One ([2, 3, 5], 43);
         One_By_One ([4, 7, 3], 44);
         declare
            Shape : constant A.Index_Array := [3, 5, 4];
            X     : constant D.Complex_Array := Samples (60, 9);
            Y     : constant D.Complex_Array :=
              Run_N (X, Shape, [2, 0], Forward, Backward);
            Z     : constant D.Complex_Array :=
              Run_N (Y, Shape, [0, 2], Inverse, Backward);
         begin
            Assert (Diff (X, Z) < Tol, Label & ": the round trip");
         end;
         Check_Shift (8, [8], [0], [4, 5, 6, 7, 0, 1, 2, 3]);
         Check_Shift (5, [5], [0], [3, 4, 0, 1, 2]);
         Check_Shift (6, [2, 3], [1], [2, 0, 1, 5, 3, 4]);
         Check_Shift (20, [5, 4], [0, 1], []);
         Check_Shift (18, [3, 3, 2], [0, 1, 2], []);
         Check_Shift (6, [1, 6], [0, 1], []);
      end Test_Axes_Agree;

      --  Rfftn equals Fftn on the half spectrum, and Irfftn inverts it: the
      --  cases of tests/realn.rs.
      procedure Test_Real_Axes (T : in out Fixture) is
         pragma Unreferenced (T);

         procedure Check (Shape, Axes : A.Index_Array; Seed : Natural) is
            Total : Natural := 1;
            Last  : constant Natural := Axes (Axes'Last);
         begin
            for N of Shape loop
               Total := Total * N;
            end loop;
            declare
               X    : constant F.Real_Array := Reals (Total, Seed);
               Step : Natural := 1;
               Half : constant Natural :=
                 Total
                 / Shape (Shape'First + Last)
                 * (Shape (Shape'First + Last) / 2 + 1);
               Cx   : D.Complex_Array (1 .. Total);
               M    : constant Natural := Shape (Shape'First + Last) / 2 + 1;
            begin
               for I in Last + 1 .. Shape'Length - 1 loop
                  Step := Step * Shape (Shape'First + I);
               end loop;
               for I in X'Range loop
                  Cx (I) := (Re => X (I), Im => 0.0);
               end loop;
               for Nrm in Norm loop
                  declare
                     Full  : constant D.Complex_Array :=
                       Run_N (Cx, Shape, Axes, Forward, Nrm);
                     Bins  : D.Complex_Array (1 .. Half);
                     Work  :
                       D.Complex_Array
                         (1 .. A.Irfftn_Scratch_Len (Shape, Axes));
                     Back  : F.Real_Array (1 .. Total);
                     Err   : Error;
                     Worst : Long_Float := 0.0;
                  begin
                     A.Rfftn (X, Shape, Axes, Nrm, Bins, Work, Err);
                     Assert
                       (Err.Kind = Ok, Label & ": rfftn: " & Message (Err));
                     for I in 0 .. Half - 1 loop
                        declare
                           Outer : constant Natural := I / (Step * M);
                           K     : constant Natural := I / Step mod M;
                           Inner : constant Natural := I mod Step;
                           W     : constant Ty.Complex :=
                             Full
                               (1
                                + Outer * Step * Shape (Shape'First + Last)
                                + K * Step
                                + Inner);
                           G     : constant Ty.Complex := Bins (I + 1);
                        begin
                           Worst :=
                             Long_Float'Max
                               (Worst,
                                Long_Float'Max
                                  (Fl.To_F64 (abs (G.Re - W.Re)),
                                   Fl.To_F64 (abs (G.Im - W.Im))));
                        end;
                     end loop;
                     Assert (Worst < Tol, Label & ": rfftn equals fftn");
                     A.Irfftn (Bins, Shape, Axes, Nrm, Back, Work, Err);
                     Assert
                       (Err.Kind = Ok, Label & ": irfftn: " & Message (Err));
                     for I in X'Range loop
                        Assert
                          (Fl.To_F64 (abs (X (I) - Back (I))) < Tol,
                           Label & ": rfftn round trip");
                     end loop;
                  end;
               end loop;
            end;
         end Check;

         Err  : Error;
         Real : constant F.Real_Array := Reals (6, 3);
         Bins : D.Complex_Array (1 .. 4);
         Work : D.Complex_Array (1 .. 40);
         Out6 : F.Real_Array (1 .. 6);
      begin
         Check ([3, 4], [0, 1], 7);
         Check ([4, 5], [0, 1], 7);
         Check ([4, 5], [1, 0], 7);
         Check ([2, 3, 6], [0, 2], 7);
         Check ([7], [0], 7);
         Check ([1, 1], [0, 1], 7);
         Check ([3, 5], [0, 1], 11);
         Check ([4, 3], [1, 0], 11);
         Check ([2, 3, 4], [1, 2], 11);
         Check ([1], [0], 11);
         A.Rfftn (Real, [6], [0], Backward, Bins, Work, Err);
         Assert (Err.Kind = Ok, "rfftn: ok");
         A.Rfftn (Real, [6], [], Backward, Bins, Work, Err);
         Assert (Err.Kind = Invalid_Input, "rfftn: no axis");
         A.Rfftn (Real, [6], [1], Backward, Bins, Work, Err);
         Assert (Err.Kind = Invalid_Input, "rfftn: axis not in shape");
         A.Rfftn (Real, [6], [0, 0], Backward, Bins, Work, Err);
         Assert (Err.Kind = Invalid_Input, "rfftn: repeated axis");
         A.Rfftn (Real, [5], [0], Backward, Bins, Work, Err);
         Assert (Err.Kind = Length, "rfftn: x length");
         A.Rfftn (Real, [6], [0], Backward, Bins (1 .. 3), Work, Err);
         Assert (Err.Kind = Length, "rfftn: out length");
         A.Rfftn (Real, [6], [0], Backward, Bins, Work (1 .. 2), Err);
         Assert (Err.Kind = Length, "rfftn: scratch length");
         A.Irfftn (Bins, [6], [0], Backward, Out6, Work (1 .. 2), Err);
         Assert (Err.Kind = Length, "irfftn: scratch length");
         A.Irfftn (Bins (1 .. 3), [6], [0], Backward, Out6, Work, Err);
         Assert (Err.Kind = Length, "irfftn: x length");
         A.Irfftn (Bins, [6], [0], Backward, Out6 (1 .. 5), Work, Err);
         Assert (Err.Kind = Length, "irfftn: out length");
         A.Irfftn (Bins, [6], [], Backward, Out6, Work, Err);
         Assert (Err.Kind = Invalid_Input, "irfftn: no axis");
      end Test_Real_Axes;

      --  Rfftn_U equals Fftn_U of the same data on the half spectrum, and
      --  Irfftn_U equals the case of one axis (Irfft_U); the errors name
      --  the argument.
      procedure Test_Real_Axes_U (T : in out Fixture) is
         pragma Unreferenced (T);

         procedure Check (Shape, Axes : A.Index_Array; Seed : Natural) is
            Total : Natural := 1;
            Last  : constant Natural := Axes (Axes'Last);
         begin
            for N of Shape loop
               Total := Total * N;
            end loop;
            declare
               X     : constant F.Real_Array := Reals (Total, Seed);
               Sd    : F.Real_Array (1 .. Total);
               Cx    : D.Complex_Array (1 .. Total);
               Csd   : D.Complex_Array (1 .. Total);
               Nl    : constant Natural := Shape (Shape'First + Last);
               M     : constant Natural := Nl / 2 + 1;
               Half  : constant Natural := Total / Nl * M;
               Step  : Natural := 1;
               Full  : D.Complex_Array (1 .. Total);
               Fvar  : D.Variance_Array (1 .. Total);
               Bins  : D.Complex_Array (1 .. Half);
               Var   : D.Variance_Array (1 .. Half);
               Work  :
                 D.Complex_Array (1 .. A.Irfftn_Scratch_Len (Shape, Axes));
               Err   : Error;
               Worst : Long_Float := 0.0;
            begin
               for I in Last + 1 .. Shape'Length - 1 loop
                  Step := Step * Shape (Shape'First + I);
               end loop;
               for I in X'Range loop
                  Sd (I) := Fl.From_F64 (0.1 + 0.05 * Long_Float (I mod 3));
                  Cx (I) := (Re => X (I), Im => 0.0);
                  Csd (I) := (Re => Sd (I), Im => 0.0);
               end loop;
               A.Fftn_U
                 (Cx,
                  Csd,
                  Shape,
                  Axes,
                  Forward,
                  Backward,
                  Full,
                  Fvar,
                  Work,
                  Err);
               Assert (Err.Kind = Ok, Label & ": fftn_u: " & Message (Err));
               A.Rfftn_U (X, Sd, Shape, Axes, Backward, Bins, Var, Work, Err);
               Assert (Err.Kind = Ok, Label & ": rfftn_u: " & Message (Err));
               for I in 0 .. Half - 1 loop
                  declare
                     Idx : constant Natural :=
                       1
                       + I / (Step * M) * Step * Nl
                       + I / Step mod M * Step
                       + I mod Step;
                  begin
                     Worst :=
                       Long_Float'Max
                         (Worst,
                          Long_Float'Max
                            (Fl.To_F64 (abs (Var (I + 1).Re - Fvar (Idx).Re)),
                             Long_Float'Max
                               (Fl.To_F64
                                  (abs (Var (I + 1).Im - Fvar (Idx).Im)),
                                Fl.To_F64
                                  (abs (Var (I + 1).Covariance
                                        - Fvar (Idx).Covariance)))));
                  end;
               end loop;
               Assert (Worst < Tol, Label & ": rfftn_u equals fftn_u");
            end;
         end Check;

         Err  : Error;
         Real : constant F.Real_Array := Reals (6, 3);
         Sd1  : constant F.Real_Array := [1 => 0.5];
         Bins : D.Complex_Array (1 .. 4);
         Var  : D.Variance_Array (1 .. 4);
         Work : D.Complex_Array (1 .. 40);
         Out6 : F.Real_Array (1 .. 6);
         Dev6 : F.Real_Array (1 .. 6);
         Zero : constant D.Complex_Array := [1 => Ty.Complex_Zero];
         Ref  : F.Real_Array (1 .. 6);
         Rdev : F.Real_Array (1 .. 6);
         Csd  : constant D.Complex_Array := [1 => (Re => 0.3, Im => 0.2)];
      begin
         Check ([3, 4], [0, 1], 7);
         Check ([4, 5], [1, 0], 7);
         Check ([2, 3, 6], [0, 2], 7);
         Check ([7], [0], 7);
         Check ([1, 1], [0, 1], 7);
         A.Rfftn (Real, [6], [0], Backward, Bins, Work, Err);
         A.Rfftn_U (Real, Sd1, [6], [0], Backward, Bins, Var, Work, Err);
         Assert (Err.Kind = Ok, "rfftn_u: ok");
         A.Irfftn_U (Bins, Zero, [6], [0], Backward, Out6, Dev6, Work, Err);
         Assert (Err.Kind = Ok, "irfftn_u: ok");
         for V of Dev6 loop
            Assert (V = 0.0, "irfftn_u: zero uncertainty");
         end loop;
         A.Irfftn_U (Bins, Csd, [6], [0], Backward, Out6, Dev6, Work, Err);
         F.Irfft_U (Bins, Csd, Backward, Ref, Rdev, Work, Err);
         Assert (Err.Kind = Ok, "irfft_u: ok");
         for I in 1 .. 6 loop
            Assert
              (Fl.To_F64 (abs (Dev6 (I) - Rdev (I))) < Tol,
               "irfftn_u equals irfft_u");
         end loop;
         A.Rfftn_U
           (Real, [1 => -1.0], [6], [0], Backward, Bins, Var, Work, Err);
         Assert (Err.Kind = Invalid_Input, "rfftn_u: negative std_dev");
         A.Rfftn_U
           (Real, [0.1, 0.2], [6], [0], Backward, Bins, Var, Work, Err);
         Assert (Err.Kind = Length, "rfftn_u: std_dev length");
         A.Rfftn_U
           (Real, Sd1, [6], [0], Backward, Bins, Var (1 .. 3), Work, Err);
         Assert (Err.Kind = Length, "rfftn_u: variance length");
         A.Rfftn_U (Real, Sd1, [6], [], Backward, Bins, Var, Work, Err);
         Assert (Err.Kind = Invalid_Input, "rfftn_u: no axis");
         A.Irfftn_U
           (Bins, Zero, [6], [0], Backward, Out6, Dev6 (1 .. 5), Work, Err);
         Assert (Err.Kind = Length, "irfftn_u: out_std_dev length");
         A.Irfftn_U
           (Bins,
            [1 => (Re => -1.0, Im => 0.0)],
            [6],
            [0],
            Backward,
            Out6,
            Dev6,
            Work,
            Err);
         Assert (Err.Kind = Invalid_Input, "irfftn_u: negative std_dev");
      end Test_Real_Axes_U;

      --  The variance of each result by one unit sample at a time.
      procedure Direct_Variance
        (X, Sd       : D.Complex_Array;
         Shape, Axes : A.Index_Array;
         Way         : Direction;
         Nrm         : Norm;
         Direct      : in out D.Variance_Array)
      is
         N : constant Natural := X'Length;
      begin
         for J in 1 .. N loop
            declare
               Unit : D.Complex_Array (1 .. N) := [others => Ty.Complex_Zero];
               P    : constant Real := Sd (J).Re * Sd (J).Re;
               Q    : constant Real := Sd (J).Im * Sd (J).Im;
            begin
               Unit (J) := (Re => 1.0, Im => 0.0);
               Unit := Run_N (Unit, Shape, Axes, Way, Nrm);
               for L in 1 .. N loop
                  declare
                     C : constant Cx := Unit (L);
                  begin
                     Direct (L).Re :=
                       Direct (L).Re + C.Re * C.Re * P + C.Im * C.Im * Q;
                     Direct (L).Im :=
                       Direct (L).Im + C.Im * C.Im * P + C.Re * C.Re * Q;
                     Direct (L).Covariance :=
                       Direct (L).Covariance + C.Re * C.Im * (P - Q);
                  end;
               end loop;
            end;
         end loop;
      end Direct_Variance;

      procedure Check_Variance (Shape, Axes : A.Index_Array; Seed : Natural) is
         N : Natural := 1;
      begin
         for L of Shape loop
            N := N * L;
         end loop;
         declare
            X  : constant D.Complex_Array := Samples (N, 70 + Seed);
            Sd : constant D.Complex_Array := Spread (N, 90 + Seed);
         begin
            for Way in Direction loop
               for Nrm in Norm loop
                  declare
                     Output  : D.Complex_Array (1 .. N);
                     Var     : D.Variance_Array (1 .. N);
                     Direct  : D.Variance_Array (1 .. N) :=
                       [others => Ty.Variance_Zero];
                     Scratch :
                       D.Complex_Array (1 .. A.Fftn_Scratch_Len (Shape, Axes));
                     Err     : Error;
                  begin
                     A.Fftn_U
                       (X,
                        Sd,
                        Shape,
                        Axes,
                        Way,
                        Nrm,
                        Output,
                        Var,
                        Scratch,
                        Err);
                     Assert (Err.Kind = Ok, "fftn_u: " & Message (Err));
                     Assert
                       (Output = Run_N (X, Shape, Axes, Way, Nrm),
                        Label & ": fftn_u values have the bits of fftn");
                     Direct_Variance (X, Sd, Shape, Axes, Way, Nrm, Direct);
                     for J in 1 .. N loop
                        declare
                           Limit : constant Long_Float :=
                             Tol
                             * (1.0
                                + Fl.To_F64 (Direct (J).Re + Direct (J).Im));
                           Dre   : constant Real := Var (J).Re - Direct (J).Re;
                           Dim   : constant Real := Var (J).Im - Direct (J).Im;
                           Dcov  : constant Real :=
                             Var (J).Covariance - Direct (J).Covariance;
                        begin
                           Assert
                             (abs Fl.To_F64 (Dre) < Limit
                              and then abs Fl.To_F64 (Dim) < Limit
                              and then abs Fl.To_F64 (Dcov) < Limit,
                              Label & ": fftn_u variance, n =" & N'Image);
                        end;
                     end loop;
                  end;
               end loop;
            end loop;
         end;
      end Check_Variance;

      procedure Test_Axes_Variances (T : in out Fixture) is
         pragma Unreferenced (T);
         X       : constant D.Complex_Array := Samples (12, 5);
         Output  : D.Complex_Array (1 .. 12);
         Var     : D.Variance_Array (1 .. 12);
         Var2    : D.Variance_Array (1 .. 12);
         Shape   : constant A.Index_Array := [3, 4];
         Axes    : constant A.Index_Array := [0, 1];
         Scratch : D.Complex_Array (1 .. A.Fftn_Scratch_Len (Shape, Axes));
         Err     : Error;
      begin
         Check_Variance ([6], [0], 0);
         Check_Variance ([3, 4], [0, 1], 1);
         Check_Variance ([3, 4], [1], 2);
         Check_Variance ([2, 3, 5], [2, 0], 3);
         Check_Variance ([5, 3], [0, 1], 4);
         A.Fftn_U
           (X,
            [1 => Ty.Complex_Zero],
            Shape,
            Axes,
            Forward,
            Backward,
            Output,
            Var,
            Scratch,
            Err);
         Assert (Err.Kind = Ok, "fftn_u, zero");
         Assert
           (Var = D.Variance_Array'(Var'Range => Ty.Variance_Zero),
            Label & ": zero std_dev gives zero variance");
         A.Fftn_U
           (X,
            [1 => (Re => 0.5, Im => 0.25)],
            Shape,
            Axes,
            Forward,
            Backward,
            Output,
            Var,
            Scratch,
            Err);
         Assert (Err.Kind = Ok, "fftn_u, one value");
         A.Fftn_U
           (X,
            D.Complex_Array'(1 .. 12 => (Re => 0.5, Im => 0.25)),
            Shape,
            Axes,
            Forward,
            Backward,
            Output,
            Var2,
            Scratch,
            Err);
         Assert (Err.Kind = Ok and then Var = Var2, "one value serves all");
         A.Fftn_U
           (X,
            [1 => (Re => -1.0, Im => 0.0)],
            Shape,
            Axes,
            Forward,
            Backward,
            Output,
            Var,
            Scratch,
            Err);
         Assert
           (Err.Kind = Invalid_Input and then Name_Of (Err) = "std_dev",
            "a bad std_dev names std_dev");
      end Test_Axes_Variances;

   end Tests;

   package F32 is new Tests (Float, "f32", 2.0E-3, 5.0E-2);
   package F64 is new Tests (Long_Float, "f64", 1.0E-12, 1.0E-10);

   package Caller is new AUnit.Test_Caller (Fixture);

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test
        (Caller.Create ("f64 fft replay", F64.Test_Fft_Replay'Access));
      S.Add_Test
        (Caller.Create ("f32 fft replay", F32.Test_Fft_Replay'Access));
      S.Add_Test
        (Caller.Create ("f64 next_fast_len", F64.Test_Next_Fast_Len'Access));
      S.Add_Test
        (Caller.Create ("f32 next_fast_len", F32.Test_Next_Fast_Len'Access));
      S.Add_Test
        (Caller.Create ("f64 axes replay", F64.Test_Axes_Replay'Access));
      S.Add_Test
        (Caller.Create ("f32 axes replay", F32.Test_Axes_Replay'Access));
      S.Add_Test
        (Caller.Create ("f64 direct sum", F64.Test_Direct_Sum'Access));
      S.Add_Test
        (Caller.Create ("f32 direct sum", F32.Test_Direct_Sum'Access));
      S.Add_Test
        (Caller.Create
           ("f64 real transforms", F64.Test_Real_Transforms'Access));
      S.Add_Test
        (Caller.Create
           ("f32 real transforms", F32.Test_Real_Transforms'Access));
      S.Add_Test (Caller.Create ("f64 variances", F64.Test_Variances'Access));
      S.Add_Test (Caller.Create ("f32 variances", F32.Test_Variances'Access));
      S.Add_Test
        (Caller.Create ("f64 fourier errors", F64.Test_Fourier_Errors'Access));
      S.Add_Test
        (Caller.Create ("f32 fourier errors", F32.Test_Fourier_Errors'Access));
      S.Add_Test
        (Caller.Create ("f64 axes rules", F64.Test_Axes_Rules'Access));
      S.Add_Test
        (Caller.Create ("f32 axes rules", F32.Test_Axes_Rules'Access));
      S.Add_Test
        (Caller.Create ("f64 axes agree", F64.Test_Axes_Agree'Access));
      S.Add_Test
        (Caller.Create ("f32 axes agree", F32.Test_Axes_Agree'Access));
      S.Add_Test
        (Caller.Create ("f64 axes variances", F64.Test_Axes_Variances'Access));
      S.Add_Test
        (Caller.Create ("f32 axes variances", F32.Test_Axes_Variances'Access));
      S.Add_Test (Caller.Create ("f64 real axes", F64.Test_Real_Axes'Access));
      S.Add_Test (Caller.Create ("f32 real axes", F32.Test_Real_Axes'Access));
      S.Add_Test
        (Caller.Create ("f64 real axes u", F64.Test_Real_Axes_U'Access));
      S.Add_Test
        (Caller.Create ("f32 real axes u", F32.Test_Real_Axes_U'Access));
      return S;
   end Suite;

end Fourier_Suite;
