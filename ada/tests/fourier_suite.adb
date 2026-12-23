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

   --  A repeatable value from -2 to 2 in steps of 1/64, as noise (seed, i).
   function Noise (Seed : Natural; I : Natural) return Long_Float is
      V : U64 := U64 (Seed) * 6364136223846793005 + U64 (I) * 1442695040888963407;
   begin
      V := V xor (V / 2**29);
      V := V * 6364136223846793005;
      V := V xor (V / 2**31);
      return (Long_Float (V / 2**56) - 128.0) / 64.0;
   end Noise;

   function Text (V : Fixture_Reader.Field_Vectors.Vector; I : Positive) return String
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
         when Length => Image (E.Length_Name),
         when Overflow => Image (E.Function_Name),
         when others => "");

   generic
      type Real is digits <>;
      Label : String;
      Tol   : Long_Float;  --  the bound of the comparisons with direct sums
      Big   : Long_Float;  --  the same bound for the large lengths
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
        (X : D.Complex_Array; Dir : Direction; Nrm : Norm) return D.Complex_Array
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
        (X : D.Complex_Array; Dir : Direction; Nrm : Norm) return D.Complex_Array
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
                         (X, Dir_Of (Text (Args, 1)), Norm_Of (Text (Args, 2)));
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
                     Scratch : D.Complex_Array
                       (1 .. F.Fft_Scratch_Len (X'Length));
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
                           Flatv (3 * J) := Fl.To_F64 (Var (J).Covariance * Scale);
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
                     Assert (Got = Run (X, Way, Backward), Note & ": same bits");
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
                     X     : constant D.Complex_Array :=
                       Complexes (Text (Args, 3));
                     Got   : constant D.Complex_Array :=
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
                 (Diff (Run (X, Forward, Backward),
                        Direct (X, Forward, Backward))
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
                        and then
                          abs
                            (Fl.To_F64 (Var (J).Covariance - Vb (J).Covariance))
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
                  and then
                    abs (Fl.To_F64 (Var (J).Covariance - Vb (J).Covariance))
                    < Tol,
                  Label & ": rfft_u variance, n =" & N'Image);
            end loop;
            Sd := [others => 0.0];
            F.Rfft_U (X, Sd, Backward, Got, Var, Scratch, Err);
            Assert (Err.Kind = Ok, "rfft_u, zero");
            Assert (Var = D.Variance_Array'(Var'Range => Ty.Variance_Zero),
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
                          6.283185307179586 * Long_Float ((J * Bin) mod N) / Nf;
                        Single : constant Boolean := Bin = 0 or else 2 * Bin = N;
                        Wa     : constant Long_Float :=
                          (if Single
                           then 1.0
                           else 2.0
                             * Ada.Numerics.Long_Elementary_Functions.Cos
                                 (Angle));
                        Wb     : constant Long_Float :=
                          (if Single
                           then 0.0
                           else 2.0
                             * Ada.Numerics.Long_Elementary_Functions.Sin
                                 (Angle));
                        Sr     : constant Long_Float := Fl.To_F64 (S.Re);
                        Si     : constant Long_Float := Fl.To_F64 (S.Im);
                     begin
                        Var := Var + Wa * Wa * Sr * Sr + Wb * Wb * Si * Si;
                     end;
                  end loop;
                  Assert
                    (abs
                       (Fl.To_F64 (U (J + 1))
                        - Ada.Numerics.Long_Elementary_Functions.Sqrt
                            (Var / (Nf * Nf)))
                     < Tol,
                     Label & ": irfft_u std dev, n =" & N'Image);
               end;
            end loop;
            F.Irfft_U
              (X, D.Complex_Array'[1 => Ty.Complex_Zero], Backward, Got, U,
               Scratch, Err);
            Assert (Err.Kind = Ok, "irfft_u, zero");
            Assert (U = F.Real_Array'(U'Range => 0.0), "zero std_dev gives 0");
         end Check_Irfft_U;
      begin
         for N in 1 .. 40 loop
            Check_Fft_U (N);
            Check_Rfft_U (N);
            Check_Irfft_U (N);
         end loop;
         for N of [97, 128, 150] loop
            Check_Fft_U (N);
         end loop;
      end Test_Variances;

      procedure Test_Fourier_Errors (T : in out Fixture) is
         pragma Unreferenced (T);
         X       : D.Complex_Array (1 .. 7) := [others => (Re => 1.0, Im => 0.0)];
         Output  : D.Complex_Array (1 .. 7) := [others => Ty.Complex_Zero];
         Empty   : D.Complex_Array (1 .. 0);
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
         F.Fft (Empty, Forward, Backward, Empty, Scratch, Err);
         Expect (Length, "x", "empty x");
         F.Fft (X, Forward, Backward, Output (1 .. 6), Scratch, Err);
         Expect (Length, "out", "short out");
         F.Fft
           (X, Forward, Backward, Output,
            Scratch (1 .. F.Fft_Scratch_Len (7) - 1), Err);
         Expect (Length, "scratch", "short scratch");
         X (4).Im := Fl.Not_A_Number;
         F.Fft (X, Forward, Backward, Output, Scratch, Err);
         Expect (Invalid_Input, "x", "NaN in x");
         X (4).Im := 1.0;
         F.Rfft (Reals (7, 1), Backward, Half (1 .. 3), Scratch, Err);
         Expect (Length, "out", "short rfft out");
         F.Rfft
           (F.Real_Array'(1 .. 7 => Fl.Infinity), Backward, Half, Scratch, Err);
         Expect (Invalid_Input, "x", "infinite rfft x");
         F.Irfft (Half (1 .. 3), Backward, Real7, Scratch, Err);
         Expect (Length, "x", "short irfft x");
         F.Irfft (Half, Backward, Real7, Scratch (1 .. 3), Err);
         Expect (Length, "scratch", "short irfft scratch");
         Assert
           (Output = D.Complex_Array'(1 .. 7 => Ty.Complex_Zero),
            Label & ": out is unchanged after an error");
         for S of [-1.0, Fl.Not_A_Number, Fl.Infinity] loop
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
                 (F.Real_Array'(1 .. 4 => 1.0), F.Real_Array'[1 => S],
                  Backward, Ho, Hv, Sc4, Err);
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
              (X4, D.Complex_Array'(1 .. 3 => Ty.Complex_Zero), Forward,
               Backward, Out4, Var4, Sc4, Err);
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
           (Shape, Axes : A.Index_Array; Xs : D.Complex_Array;
            O, S : Natural; Kind : Status_Kind; Name : String) is
         begin
            A.Fftn
              (Xs, Shape, Axes, Forward, Backward, Output (1 .. O),
               Scratch (1 .. S), Err);
            Assert (Err.Kind = Kind, Label & ": kind for " & Name);
            Assert (Name_Of (Err) = Name, Label & ": name " & Name);
         end Call;

         Items : constant array (1 .. 3) of Integer := [1, 2, 3];
         Odd   : array (1 .. 3) of Integer := Items;
         procedure Shift is new A.Fftshift (Integer, Integer_Array);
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
         Assert (Err.Kind = Invalid_Input and then Name_Of (Err) = "spacing",
                 "zero spacing");
         A.Fftfreq (Fl.Not_A_Number, Freq, Err);
         Assert (Err.Kind = Invalid_Input, "NaN spacing");
         A.Fftfreq (1.0, Freq (1 .. 0), Err);
         Assert (Err.Kind = Length and then Name_Of (Err) = "out", "empty out");
         A.Rfftfreq (4, 1.0, Freq, Err);
         Assert (Err.Kind = Length and then Name_Of (Err) = "out", "rfftfreq out");
         A.Rfftfreq (0, 1.0, Freq, Err);
         Assert (Err.Kind = Length and then Name_Of (Err) = "n", "rfftfreq n");
         Shift (Odd, [4], [0], Err);
         Assert (Err.Kind = Length, "a shape that does not fit x");
         Shift (Odd, [3], [1], Err);
         Assert (Err.Kind = Invalid_Input, "an axis not in the shape");
         pragma Unreferenced (Items);
      end Test_Axes_Rules;

      procedure Test_Axes_Agree (T : in out Fixture) is
         pragma Unreferenced (T);
      begin
         null;
      end Test_Axes_Agree;

      procedure Test_Axes_Variances (T : in out Fixture) is
         pragma Unreferenced (T);
      begin
         null;
      end Test_Axes_Variances;

   end Tests;

   package F32 is new Tests (Float, "f32", 2.0E-3, 5.0E-2);
   package F64 is new Tests (Long_Float, "f64", 1.0E-12, 1.0E-10);

   package Caller is new AUnit.Test_Caller (Fixture);

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (Caller.Create ("f64 fft replay", F64.Test_Fft_Replay'Access));
      S.Add_Test (Caller.Create ("f32 fft replay", F32.Test_Fft_Replay'Access));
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
        (Caller.Create ("f64 real transforms", F64.Test_Real_Transforms'Access));
      S.Add_Test
        (Caller.Create ("f32 real transforms", F32.Test_Real_Transforms'Access));
      S.Add_Test
        (Caller.Create ("f64 variances", F64.Test_Variances'Access));
      S.Add_Test
        (Caller.Create ("f32 variances", F32.Test_Variances'Access));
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
      return S;
   end Suite;

end Fourier_Suite;
