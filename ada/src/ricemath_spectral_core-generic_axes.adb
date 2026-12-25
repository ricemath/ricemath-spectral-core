package body Ricemath_Spectral_Core.Generic_Axes is

   subtype Wide is Long_Long_Integer;

   Ok_Value : constant Error := (Kind => Ok);

   function Length_Error
     (Name : String; Expected, Found : Natural) return Error
   is (Kind        => Length,
       Length_Name => To_Text (Name),
       Expected    => Expected,
       Found       => Found);

   function Invalid (Name, Reason : String) return Error
   is (Kind   => Invalid_Input,
       Name   => To_Text (Name),
       Reason => To_Text (Reason));

   --  The length of an axis of the shape (1 when the axis is not in it).
   function Axis_Len (Shape : Index_Array; Axis : Natural) return Natural
   is (if Axis < Shape'Length then Shape (Shape'First + Axis) else 1);

   --  The product of the lengths of the axes after Axis.
   function Stride (Shape : Index_Array; Axis : Natural) return Natural;
   function Stride (Shape : Index_Array; Axis : Natural) return Natural is
      Result : Natural := 1;
   begin
      for I in Axis + 1 .. Shape'Length - 1 loop
         Result := Result * Shape (Shape'First + I);
      end loop;
      return Result;
   end Stride;

   --  Checks the shape and the axes; Total is the number of items.
   procedure Check_Layout
     (Shape : Index_Array;
      Axes  : Index_Array;
      Total : out Natural;
      Err   : out Error);
   procedure Check_Layout
     (Shape : Index_Array;
      Axes  : Index_Array;
      Total : out Natural;
      Err   : out Error)
   is
      Product : Wide := 1;
   begin
      Total := 0;
      Err := Ok_Value;
      for N of Shape loop
         if N = 0 then
            Err := Invalid ("shape", "each length must be from 1 to 2^32 - 1");
            return;
         end if;
         Product := Product * Wide (N);
         if Product > Wide (Natural'Last) then
            Err := (Kind => Overflow, Function_Name => To_Text ("shape"));
            return;
         end if;
      end loop;
      for I in Axes'Range loop
         if Axes (I) >= Shape'Length then
            Err := Invalid ("axes", "an axis is not in the shape");
            return;
         end if;
         for J in Axes'First .. I - 1 loop
            if Axes (J) = Axes (I) then
               Err := Invalid ("axes", "an axis occurs two times");
               return;
            end if;
         end loop;
      end loop;
      Total := Natural (Product);
   end Check_Layout;

   procedure Check_Exact
     (Name : String; Expected, Found : Natural; Err : in out Error);
   procedure Check_Exact
     (Name : String; Expected, Found : Natural; Err : in out Error) is
   begin
      if Err.Kind = Ok and then Expected /= Found then
         Err := Length_Error (Name, Expected, Found);
      end if;
   end Check_Exact;

   procedure Check_Min
     (Name : String; Expected, Found : Natural; Err : in out Error);
   procedure Check_Min
     (Name : String; Expected, Found : Natural; Err : in out Error) is
   begin
      if Err.Kind = Ok and then Found < Expected then
         Err := Length_Error (Name, Expected, Found);
      end if;
   end Check_Min;

   procedure Check_Finite (X : D.Complex_Array; Err : in out Error);
   procedure Check_Finite (X : D.Complex_Array; Err : in out Error) is
   begin
      if Err.Kind /= Ok then
         return;
      end if;
      for V of X loop
         if not (Fl.Is_Finite (V.Re) and then Fl.Is_Finite (V.Im)) then
            Err := Invalid ("x", "must be finite");
            return;
         end if;
      end loop;
   end Check_Finite;

   function Fftn_Scratch_Len
     (Shape : Index_Array; Axes : Index_Array) return Natural
   is
      Best : Wide := 0;
   begin
      for A of Axes loop
         if A < Shape'Length then
            declare
               N     : constant Natural := Shape (Shape'First + A);
               Items : constant Wide :=
                 Wide (N) * 2 + Wide (F.Fft_Scratch_Len (N));
            begin
               Best := Wide'Max (Best, Items);
            end;
         end if;
      end loop;
      return
        (if Best > Wide (Natural'Last) then Natural'Last else Natural (Best));
   end Fftn_Scratch_Len;

   --  The transform along each axis in place.
   procedure Along
     (Data    : in out D.Complex_Array;
      Shape   : Index_Array;
      Axes    : Index_Array;
      Dir     : Direction;
      Nrm     : Norm;
      Scratch : in out D.Complex_Array;
      Err     : out Error);
   procedure Along
     (Data    : in out D.Complex_Array;
      Shape   : Index_Array;
      Axes    : Index_Array;
      Dir     : Direction;
      Nrm     : Norm;
      Scratch : in out D.Complex_Array;
      Err     : out Error) is
   begin
      Err := Ok_Value;
      for Axis of Axes loop
         declare
            N    : constant Natural := Axis_Len (Shape, Axis);
            Step : constant Natural := Stride (Shape, Axis);
            S0   : constant Natural := Scratch'First;
         begin
            if Wide (Scratch'Length) < Wide (N) * 2 then
               Err :=
                 Length_Error
                   ("scratch", Fftn_Scratch_Len (Shape, Axes), Scratch'Length);
               return;
            end if;
            declare
               Line   : D.Complex_Array renames Scratch (S0 .. S0 + N - 1);
               Result : D.Complex_Array renames
                 Scratch (S0 + N .. S0 + 2 * N - 1);
               Work   : D.Complex_Array renames
                 Scratch (S0 + 2 * N .. Scratch'Last);
            begin
               for Start in 0 .. Data'Length - 1 loop
                  if (Start / Step) mod N = 0 then
                     for I in 0 .. N - 1 loop
                        Line (S0 + I) := Data (Data'First + Start + I * Step);
                     end loop;
                     F.Fft (Line, Dir, Nrm, Result, Work, Err);
                     if Err.Kind /= Ok then
                        return;
                     end if;
                     for I in 0 .. N - 1 loop
                        Data (Data'First + Start + I * Step) :=
                          Result (S0 + N + I);
                     end loop;
                  end if;
               end loop;
            end;
         end;
      end loop;
   end Along;

   procedure Fftn
     (X       : D.Complex_Array;
      Shape   : Index_Array;
      Axes    : Index_Array;
      Dir     : Direction;
      Nrm     : Norm;
      Output  : in out D.Complex_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error)
   is
      Total : Natural;
   begin
      Check_Layout (Shape, Axes, Total, Err);
      Check_Exact ("x", Total, X'Length, Err);
      Check_Exact ("out", Total, Output'Length, Err);
      Check_Min
        ("scratch", Fftn_Scratch_Len (Shape, Axes), Scratch'Length, Err);
      Check_Finite (X, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      Output := X;
      Along (Output, Shape, Axes, Dir, Nrm, Scratch, Err);
   end Fftn;

   function Rfftn_Scratch_Len
     (Shape : Index_Array; Axes : Index_Array) return Natural
   is (Fftn_Scratch_Len (Shape, Axes));

   function Irfftn_Scratch_Len
     (Shape : Index_Array; Axes : Index_Array) return Natural
   is
      Half : Wide := 1;
   begin
      if Axes'Length = 0 or else Axes (Axes'Last) >= Shape'Length then
         return 0;
      end if;
      for I in 0 .. Shape'Length - 1 loop
         declare
            N : constant Natural := Shape (Shape'First + I);
         begin
            Half :=
              Half * Wide (if I = Axes (Axes'Last) then N / 2 + 1 else N);
            if Half > Wide (Natural'Last) then
               return Natural'Last;
            end if;
         end;
      end loop;
      declare
         Sum : constant Wide := Half + Wide (Fftn_Scratch_Len (Shape, Axes));
      begin
         return
           (if Sum > Wide (Natural'Last) then Natural'Last else Natural (Sum));
      end;
   end Irfftn_Scratch_Len;

   --  The shape with the last axis cut to the bins of a real transform.
   function Half_Of (Shape : Index_Array; Last : Natural) return Index_Array;
   function Half_Of (Shape : Index_Array; Last : Natural) return Index_Array is
      Result : Index_Array := Shape;
   begin
      Result (Shape'First + Last) := Shape (Shape'First + Last) / 2 + 1;
      return Result;
   end Half_Of;

   --  The checks of Rfftn and Irfftn; Total and Half are the items of the
   --  real array and of the half spectrum.
   procedure Check_Real
     (Shape : Index_Array;
      Axes  : Index_Array;
      Total : out Natural;
      Half  : out Natural;
      Err   : out Error);
   procedure Check_Real
     (Shape : Index_Array;
      Axes  : Index_Array;
      Total : out Natural;
      Half  : out Natural;
      Err   : out Error) is
   begin
      Half := 0;
      Check_Layout (Shape, Axes, Total, Err);
      if Err.Kind = Ok and then Axes'Length = 0 then
         Err := Invalid ("axes", "at least one axis is needed");
      end if;
      if Err.Kind = Ok then
         declare
            N : constant Natural := Axis_Len (Shape, Axes (Axes'Last));
         begin
            Half := Total / N * (N / 2 + 1);
         end;
      end if;
   end Check_Real;

   procedure Rfftn
     (X       : F.Real_Array;
      Shape   : Index_Array;
      Axes    : Index_Array;
      Nrm     : Norm;
      Output  : in out D.Complex_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error)
   is
      Total : Natural;
      Half  : Natural;
   begin
      Check_Real (Shape, Axes, Total, Half, Err);
      Check_Exact ("x", Total, X'Length, Err);
      Check_Exact ("out", Half, Output'Length, Err);
      Check_Min
        ("scratch", Rfftn_Scratch_Len (Shape, Axes), Scratch'Length, Err);
      if Err.Kind = Ok then
         for V of X loop
            if not Fl.Is_Finite (V) then
               Err := Invalid ("x", "must be finite");
               exit;
            end if;
         end loop;
      end if;
      if Err.Kind /= Ok then
         return;
      end if;
      declare
         Last   : constant Natural := Axes (Axes'Last);
         N      : constant Natural := Axis_Len (Shape, Last);
         M      : constant Natural := N / 2 + 1;
         Step   : constant Natural := Stride (Shape, Last);
         S0     : constant Natural := Scratch'First;
         Line   : D.Complex_Array renames Scratch (S0 .. S0 + N - 1);
         Result : D.Complex_Array renames Scratch (S0 + N .. S0 + 2 * N - 1);
         Work   : D.Complex_Array renames Scratch (S0 + 2 * N .. Scratch'Last);
      begin
         for Start in 0 .. Total - 1 loop
            if (Start / Step) mod N = 0 then
               for I in 0 .. N - 1 loop
                  Line (S0 + I) :=
                    (Re => X (X'First + Start + I * Step), Im => 0.0);
               end loop;
               F.Fft (Line, Forward, Nrm, Result, Work, Err);
               if Err.Kind /= Ok then
                  return;
               end if;
               declare
                  At_Idx : constant Natural :=
                    Start / (Step * N) * (Step * M) + Start mod Step;
               begin
                  for K in 0 .. M - 1 loop
                     declare
                        V : constant Types.Complex := Result (S0 + N + K);
                     begin
                        Output (Output'First + At_Idx + K * Step) :=
                          (Re => V.Re,
                           Im =>
                             (if K = 0 or else 2 * K = N then 0.0 else V.Im));
                     end;
                  end loop;
               end;
            end if;
         end loop;
         if Axes'Length > 1 then
            Along
              (Output,
               Half_Of (Shape, Last),
               Axes (Axes'First .. Axes'Last - 1),
               Forward,
               Nrm,
               Scratch,
               Err);
         end if;
      end;
   end Rfftn;

   procedure Irfftn
     (X       : D.Complex_Array;
      Shape   : Index_Array;
      Axes    : Index_Array;
      Nrm     : Norm;
      Output  : in out F.Real_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error)
   is
      Total : Natural;
      Half  : Natural;
   begin
      Check_Real (Shape, Axes, Total, Half, Err);
      Check_Exact ("x", Half, X'Length, Err);
      Check_Exact ("out", Total, Output'Length, Err);
      Check_Min
        ("scratch", Irfftn_Scratch_Len (Shape, Axes), Scratch'Length, Err);
      Check_Finite (X, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      declare
         Last : constant Natural := Axes (Axes'Last);
         N    : constant Natural := Axis_Len (Shape, Last);
         M    : constant Natural := N / 2 + 1;
         Step : constant Natural := Stride (Shape, Last);
         S0   : constant Natural := Scratch'First;
         Copy : D.Complex_Array renames Scratch (S0 .. S0 + Half - 1);
         Rest : D.Complex_Array renames Scratch (S0 + Half .. Scratch'Last);
         R0   : constant Natural := Rest'First;
      begin
         Copy := X;
         if Axes'Length > 1 then
            Along
              (Copy,
               Half_Of (Shape, Last),
               Axes (Axes'First .. Axes'Last - 1),
               Inverse,
               Nrm,
               Rest,
               Err);
            if Err.Kind /= Ok then
               return;
            end if;
         end if;
         declare
            Line   : D.Complex_Array renames Rest (R0 .. R0 + N - 1);
            Result : D.Complex_Array renames Rest (R0 + N .. R0 + 2 * N - 1);
            Work   : D.Complex_Array renames Rest (R0 + 2 * N .. Rest'Last);
         begin
            for Start in 0 .. Half - 1 loop
               if (Start / Step) mod M = 0 then
                  for I in 0 .. N - 1 loop
                     declare
                        Flip : constant Boolean := 2 * I > N;
                        K    : constant Natural := (if Flip then N - I else I);
                        V    : constant Types.Complex :=
                          Copy (S0 + Start + K * Step);
                     begin
                        Line (R0 + I) :=
                          (if K = 0 or else 2 * K = N
                           then (Re => V.Re, Im => 0.0)
                           elsif Flip
                           then (Re => V.Re, Im => -V.Im)
                           else V);
                     end;
                  end loop;
                  F.Fft (Line, Inverse, Nrm, Result, Work, Err);
                  if Err.Kind /= Ok then
                     return;
                  end if;
                  declare
                     At_Idx : constant Natural :=
                       Start / (Step * M) * (Step * N) + Start mod Step;
                  begin
                     for I in 0 .. N - 1 loop
                        Output (Output'First + At_Idx + I * Step) :=
                          Result (R0 + N + I).Re;
                     end loop;
                  end;
               end if;
            end loop;
         end;
      end;
   end Irfftn;

   --  Each item of Variance.Re becomes the sum over the lines through it,
   --  for all the axes.
   procedure Sum_Lines
     (Variance : in out D.Variance_Array; Shape, Axes : Index_Array);
   procedure Sum_Lines
     (Variance : in out D.Variance_Array; Shape, Axes : Index_Array)
   is
      Total : constant Natural := Variance'Length;
   begin
      for Axis of Axes loop
         declare
            N    : constant Natural := Axis_Len (Shape, Axis);
            Step : constant Natural := Stride (Shape, Axis);
         begin
            for Start in 0 .. Total - 1 loop
               if (Start / Step) mod N = 0 then
                  declare
                     Line : Real := 0.0;
                  begin
                     for I in 0 .. N - 1 loop
                        Line :=
                          Line
                          + Variance (Variance'First + Start + I * Step).Re;
                     end loop;
                     for I in 0 .. N - 1 loop
                        Variance (Variance'First + Start + I * Step).Re :=
                          Line;
                     end loop;
                  end;
               end if;
            end loop;
         end;
      end loop;
   end Sum_Lines;

   --  The variances of the bins from the sums and the spectrum.
   procedure Spread
     (Spectrum : D.Complex_Array;
      Variance : in out D.Variance_Array;
      Shape    : Index_Array;
      Axes     : Index_Array;
      C        : Real);
   procedure Spread
     (Spectrum : D.Complex_Array;
      Variance : in out D.Variance_Array;
      Shape    : Index_Array;
      Axes     : Index_Array;
      C        : Real)
   is
      Half   : constant Real := Fl.From_F64 (0.5);
      Square : constant Real := C * C;

      function Part (V : Real) return Real
      is (if V > 0.0 then V * Square * Half else 0.0);
   begin
      for K in 0 .. Variance'Length - 1 loop
         declare
            Twice : Integer := K;
         begin
            for A of Axes loop
               declare
                  N  : constant Natural := Axis_Len (Shape, A);
                  S  : constant Natural := Stride (Shape, A);
                  Ka : constant Natural := (K / S) mod N;
                  Da : constant Natural :=
                    (if Ka >= N - Ka then Ka - (N - Ka) else Ka + Ka);
               begin
                  Twice := Twice - Ka * S + Da * S;
               end;
            end loop;
            declare
               P   : constant Types.Complex :=
                 Spectrum (Spectrum'First + Twice);
               Sum : constant Real := Variance (Variance'First + K).Re;
            begin
               Variance (Variance'First + K) :=
                 (Re         => Part (Sum + P.Re),
                  Im         => Part (Sum - P.Re),
                  Covariance => P.Im * Half * Square);
            end;
         end;
      end loop;
   end Spread;

   procedure Fftn_U
     (X        : D.Complex_Array;
      Std_Dev  : D.Complex_Array;
      Shape    : Index_Array;
      Axes     : Index_Array;
      Dir      : Direction;
      Nrm      : Norm;
      Output   : in out D.Complex_Array;
      Variance : in out D.Variance_Array;
      Scratch  : in out D.Complex_Array;
      Err      : out Error)
   is
      Total : Natural;
      Found : Error;
      Plain : constant Norm :=
        (if Dir = Forward then Backward else Norm'(Forward));
      C     : Real := 1.0;
   begin
      Check_Layout (Shape, Axes, Total, Err);
      Check_Exact ("x", Total, X'Length, Err);
      Check_Exact ("out", Total, Output'Length, Err);
      if Err.Kind = Ok then
         D.Check_Std_Dev (Std_Dev, Total, Found);
         Err := Found;
      end if;
      Check_Exact ("variance", Total, Variance'Length, Err);
      Check_Min
        ("scratch", Fftn_Scratch_Len (Shape, Axes), Scratch'Length, Err);
      Check_Finite (X, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      for J in 0 .. Total - 1 loop
         declare
            S : constant Types.Complex :=
              (if J < Std_Dev'Length
               then Std_Dev (Std_Dev'First + J)
               else Std_Dev (Std_Dev'First));
            P : constant Real := S.Re * S.Re;
            Q : constant Real := S.Im * S.Im;
         begin
            Output (Output'First + J) := (Re => P - Q, Im => 0.0);
            Variance (Variance'First + J) :=
              (Re => P + Q, Im => 0.0, Covariance => 0.0);
         end;
      end loop;
      Sum_Lines (Variance, Shape, Axes);
      Along (Output, Shape, Axes, Dir, Plain, Scratch, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      for A of Axes loop
         C := C * D.Factor (Axis_Len (Shape, A), Dir, Nrm);
      end loop;
      Spread (Output, Variance, Shape, Axes, C);
      Fftn (X, Shape, Axes, Dir, Nrm, Output, Scratch, Err);
   end Fftn_U;

   --  The kernel of the real transform from sample J to bin K at Times
   --  times the frequency; Valid is False when the other axes differ.
   procedure Kernel
     (Shape : Index_Array;
      Axes  : Index_Array;
      K, J  : Natural;
      Times : Natural;
      Dir   : Direction;
      Valid : out Boolean;
      Value : out Types.Complex);
   procedure Kernel
     (Shape : Index_Array;
      Axes  : Index_Array;
      K, J  : Natural;
      Times : Natural;
      Dir   : Direction;
      Valid : out Boolean;
      Value : out Types.Complex)
   is
      Last : constant Natural := Axes (Axes'Last);
      Half : constant Index_Array := Half_Of (Shape, Last);
   begin
      Valid := True;
      Value := (Re => 1.0, Im => 0.0);
      for Ax in 0 .. Shape'Length - 1 loop
         declare
            N  : constant Natural := Axis_Len (Shape, Ax);
            Kd : constant Natural :=
              K / Stride (Half, Ax) mod Axis_Len (Half, Ax);
            Jd : constant Natural := J / Stride (Shape, Ax) mod N;
            In_Axes : Boolean := False;
         begin
            for A of Axes loop
               In_Axes := In_Axes or else A = Ax;
            end loop;
            if In_Axes then
               Value :=
                 D.Mul
                   (Value,
                    D.Unit
                      (Natural (Wide (Times) * Wide (Kd) * Wide (Jd)
                                mod Wide (N)),
                       N,
                       Dir));
            elsif Kd /= Jd then
               Valid := False;
               return;
            end if;
         end;
      end loop;
   end Kernel;

   --  The product of the norm factors of the axes.
   function Scale
     (Shape : Index_Array; Axes : Index_Array; Dir : Direction; Nrm : Norm)
      return Real;
   function Scale
     (Shape : Index_Array; Axes : Index_Array; Dir : Direction; Nrm : Norm)
      return Real
   is
      C : Real := 1.0;
   begin
      for A of Axes loop
         C := C * D.Factor (Axis_Len (Shape, A), Dir, Nrm);
      end loop;
      return C;
   end Scale;

   --  Checks real standard uncertainties: N values or one.
   procedure Check_Real_Std_Dev
     (Values : F.Real_Array; N : Natural; Err : in out Error);
   procedure Check_Real_Std_Dev
     (Values : F.Real_Array; N : Natural; Err : in out Error) is
   begin
      if Err.Kind /= Ok then
         return;
      end if;
      if Values'Length /= N and then Values'Length /= 1 then
         Err := Length_Error ("std_dev", N, Values'Length);
         return;
      end if;
      for S of Values loop
         if not (Fl.Is_Finite (S) and then S >= 0.0) then
            Err := Invalid ("std_dev", "must be finite and not negative");
            return;
         end if;
      end loop;
   end Check_Real_Std_Dev;

   procedure Rfftn_U
     (X        : F.Real_Array;
      Std_Dev  : F.Real_Array;
      Shape    : Index_Array;
      Axes     : Index_Array;
      Nrm      : Norm;
      Output   : in out D.Complex_Array;
      Variance : in out D.Variance_Array;
      Scratch  : in out D.Complex_Array;
      Err      : out Error)
   is
      Total  : Natural;
      Half   : Natural;
   begin
      Check_Real (Shape, Axes, Total, Half, Err);
      Check_Exact ("x", Total, X'Length, Err);
      Check_Exact ("out", Half, Output'Length, Err);
      Check_Real_Std_Dev (Std_Dev, Total, Err);
      Check_Exact ("variance", Half, Variance'Length, Err);
      Check_Min
        ("scratch", Rfftn_Scratch_Len (Shape, Axes), Scratch'Length, Err);
      if Err.Kind = Ok then
         for V of X loop
            if not Fl.Is_Finite (V) then
               Err := Invalid ("x", "must be finite");
               exit;
            end if;
         end loop;
      end if;
      if Err.Kind /= Ok then
         return;
      end if;
      declare
         C      : constant Real := Scale (Shape, Axes, Forward, Nrm);
         Square : constant Real := C * C;
         Half_R : constant Real := Fl.From_F64 (0.5);

         function Part (V : Real) return Real
         is (if V > 0.0 then V * Square * Half_R else 0.0);
      begin
         for K in 0 .. Half - 1 loop
            declare
               S     : Real := 0.0;
               Sum_D : Types.Complex := (Re => 0.0, Im => 0.0);
            begin
               for J in 0 .. Total - 1 loop
                  declare
                     Valid : Boolean;
                     Twice : Types.Complex;
                     Sd    : constant Real :=
                       (if J < Std_Dev'Length
                        then Std_Dev (Std_Dev'First + J)
                        else Std_Dev (Std_Dev'First));
                     W     : constant Real := Sd * Sd;
                  begin
                     Kernel (Shape, Axes, K, J, 2, Forward, Valid, Twice);
                     if Valid then
                        S := S + W;
                        Sum_D :=
                          (Re => Sum_D.Re + Twice.Re * W,
                           Im => Sum_D.Im + Twice.Im * W);
                     end if;
                  end;
               end loop;
               Variance (Variance'First + K) :=
                 (Re         => Part (S + Sum_D.Re),
                  Im         => Part (S - Sum_D.Re),
                  Covariance => Sum_D.Im * Half_R * Square);
            end;
         end loop;
      end;
      Rfftn (X, Shape, Axes, Nrm, Output, Scratch, Err);
   end Rfftn_U;

   procedure Irfftn_U
     (X           : D.Complex_Array;
      Std_Dev     : D.Complex_Array;
      Shape       : Index_Array;
      Axes        : Index_Array;
      Nrm         : Norm;
      Output      : in out F.Real_Array;
      Out_Std_Dev : in out F.Real_Array;
      Scratch     : in out D.Complex_Array;
      Err         : out Error)
   is
      Total : Natural;
      Half  : Natural;
      Found : Error;
   begin
      Check_Real (Shape, Axes, Total, Half, Err);
      Check_Exact ("x", Half, X'Length, Err);
      Check_Exact ("out", Total, Output'Length, Err);
      if Err.Kind = Ok then
         D.Check_Std_Dev (Std_Dev, Half, Found);
         Err := Found;
      end if;
      Check_Exact ("out_std_dev", Total, Out_Std_Dev'Length, Err);
      Check_Min
        ("scratch", Irfftn_Scratch_Len (Shape, Axes), Scratch'Length, Err);
      Check_Finite (X, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      declare
         Last : constant Natural := Axes (Axes'Last);
         N    : constant Natural := Axis_Len (Shape, Last);
         Step : constant Natural :=
           Stride (Half_Of (Shape, Last), Last);
         C    : constant Real := Scale (Shape, Axes, Inverse, Nrm);
      begin
         for J in 0 .. Total - 1 loop
            declare
               Sum : Real := 0.0;
            begin
               for K in 0 .. Half - 1 loop
                  declare
                     Valid  : Boolean;
                     P      : Types.Complex;
                     Kl     : constant Natural := K / Step mod (N / 2 + 1);
                     Weight : constant Real :=
                       (if Kl = 0 or else 2 * Kl = N then 1.0 else 2.0);
                     S      : constant Types.Complex :=
                       (if K < Std_Dev'Length
                        then Std_Dev (Std_Dev'First + K)
                        else Std_Dev (Std_Dev'First));
                  begin
                     Kernel (Shape, Axes, K, J, 1, Inverse, Valid, P);
                     if Valid then
                        declare
                           A : constant Real := S.Re * P.Re;
                           B : constant Real := S.Im * P.Im;
                        begin
                           Sum := Sum + Weight * Weight * (A * A + B * B);
                        end;
                     end if;
                  end;
               end loop;
               Out_Std_Dev (Out_Std_Dev'First + J) := C * Fl.Sqrt (Sum);
            end;
         end loop;
      end;
      Irfftn (X, Shape, Axes, Nrm, Output, Scratch, Err);
   end Irfftn_U;

   --  Checks a count of samples and a spacing; the count has the name Name.
   procedure Check_Freq
     (Name : String; N : Natural; Spacing : Real; Err : out Error);
   procedure Check_Freq
     (Name : String; N : Natural; Spacing : Real; Err : out Error) is
   begin
      Err := Ok_Value;
      if N = 0 then
         Err := Length_Error (Name, 1, N);
      elsif not Fl.Is_Finite (Spacing) or else Spacing = 0.0 then
         Err := Invalid ("spacing", "must be finite and not zero");
      end if;
   end Check_Freq;

   procedure Fftfreq
     (Spacing : Real; Output : in out F.Real_Array; Err : out Error)
   is
      N : constant Natural := Output'Length;
   begin
      Check_Freq ("out", N, Spacing, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      declare
         Scale : constant Real := D.Real_Of (N) * Spacing;
         Last  : constant Natural := (N - 1) / 2;
      begin
         for K in 0 .. N - 1 loop
            declare
               I : constant Real :=
                 (if K <= Last
                  then D.Real_Of (K)
                  else 0.0 - D.Real_Of (N - K));
            begin
               Output (Output'First + K) := I / Scale;
            end;
         end loop;
      end;
   end Fftfreq;

   procedure Rfftfreq
     (N       : Natural;
      Spacing : Real;
      Output  : in out F.Real_Array;
      Err     : out Error) is
   begin
      Check_Freq ("n", N, Spacing, Err);
      Check_Exact ("out", N / 2 + 1, Output'Length, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      declare
         Scale : constant Real := D.Real_Of (N) * Spacing;
      begin
         for K in 0 .. Output'Length - 1 loop
            Output (Output'First + K) := D.Real_Of (K) / Scale;
         end loop;
      end;
   end Rfftfreq;

   --  Rolls each line of each axis, forward by n / 2 or back.
   generic
      type Item is private;
      type Item_Array is array (Positive range <>) of Item;
   procedure Roll
     (X       : in out Item_Array;
      Shape   : Index_Array;
      Axes    : Index_Array;
      Inverse : Boolean;
      Err     : out Error);

   procedure Roll
     (X       : in out Item_Array;
      Shape   : Index_Array;
      Axes    : Index_Array;
      Inverse : Boolean;
      Err     : out Error)
   is
      Total : Natural;

      procedure Reverse_Part (Start, Step, From, To : Natural);
      procedure Reverse_Part (Start, Step, From, To : Natural) is
         A : Natural := From;
         B : Natural := To;
         T : Item;
      begin
         while A + 1 < B loop
            B := B - 1;
            T := X (X'First + Start + A * Step);
            X (X'First + Start + A * Step) := X (X'First + Start + B * Step);
            X (X'First + Start + B * Step) := T;
            A := A + 1;
         end loop;
      end Reverse_Part;
   begin
      Check_Layout (Shape, Axes, Total, Err);
      Check_Exact ("x", Total, X'Length, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      for Axis of Axes loop
         declare
            N    : constant Natural := Axis_Len (Shape, Axis);
            Step : constant Natural := Stride (Shape, Axis);
            R    : constant Natural := (if Inverse then N - N / 2 else N / 2);
         begin
            for Start in 0 .. Total - 1 loop
               if (Start / Step) mod N = 0 then
                  Reverse_Part (Start, Step, 0, N);
                  Reverse_Part (Start, Step, 0, R);
                  Reverse_Part (Start, Step, R, N);
               end if;
            end loop;
         end;
      end loop;
   end Roll;

   procedure Fftshift
     (X : in out Item_Array; Shape, Axes : Index_Array; Err : out Error)
   is
      procedure Run is new Roll (Item, Item_Array);
   begin
      Run (X, Shape, Axes, False, Err);
   end Fftshift;

   procedure Ifftshift
     (X : in out Item_Array; Shape, Axes : Index_Array; Err : out Error)
   is
      procedure Run is new Roll (Item, Item_Array);
   begin
      Run (X, Shape, Axes, True, Err);
   end Ifftshift;

end Ricemath_Spectral_Core.Generic_Axes;
