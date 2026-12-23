package body Ricemath_Spectral_Core.Generic_Fourier is

   subtype Wide is Long_Long_Integer;

   Zero : constant Types.Complex := Types.Complex_Zero;

   Ok_Value : constant Error := (Kind => Ok);

   function Length_Error (Name : String; Expected, Found : Natural) return Error
   is (Kind        => Length,
       Length_Name => To_Text (Name),
       Expected    => Expected,
       Found       => Found);

   function Invalid (Name, Reason : String) return Error
   is (Kind => Invalid_Input, Name => To_Text (Name), Reason => To_Text (Reason));

   function Sat (V : Wide) return Natural
   is (if V > Wide (Natural'Last) then Natural'Last else Natural (V));

   function Fft_Scratch_Len (N : Natural) return Natural is
      Work : constant Natural :=
        (if K.Is_Smooth (N) then N else K.Work_Len (N));
   begin
      return Sat (Wide (Work) + Wide (N));
   end Fft_Scratch_Len;

   --  The smallest product of 2 and an item of the table not below N.
   function Double (B, N : Wide) return Wide;
   function Double (B, N : Wide) return Wide is
      V : Wide := B;
   begin
      while V < N loop
         if V > Wide (Natural'Last) / 2 then
            return 0;
         end if;
         V := V * 2;
      end loop;
      return V;
   end Double;

   procedure Next_Fast_Len (N : Natural; Result : out Natural; Err : out Error)
   is
      Limit : constant Wide := Wide (Natural'Last);
      Best  : Wide := 0;
      P5    : Wide := 1;
      P3    : Wide;
      Live5 : Boolean := True;
      Live3 : Boolean;
      Found : Wide;
   begin
      Result := 0;
      Err := Ok_Value;
      if N = 0 then
         Err := Invalid ("n", "must be at least 1");
         return;
      end if;
      while Live5 loop
         P3 := P5;
         Live3 := True;
         while Live3 loop
            Found := Double (P3, Wide (N));
            if Found /= 0 and then (Best = 0 or else Found < Best) then
               Best := Found;
            end if;
            if P3 >= Wide (N) or else P3 > Limit / 3 then
               Live3 := False;
            else
               P3 := P3 * 3;
            end if;
         end loop;
         if P5 >= Wide (N) or else P5 > Limit / 5 then
            Live5 := False;
         else
            P5 := P5 * 5;
         end if;
      end loop;
      if Best = 0 then
         Err := (Kind => Overflow, Function_Name => To_Text ("next_fast_len"));
      else
         Result := Natural (Best);
      end if;
   end Next_Fast_Len;

   --  Checks a count of samples: at least 1.
   procedure Check_N (Name : String; N : Natural; Err : in out Error);
   procedure Check_N (Name : String; N : Natural; Err : in out Error) is
   begin
      if Err.Kind = Ok and then N = 0 then
         Err := Length_Error (Name, 1, N);
      end if;
   end Check_N;

   procedure Check_Exact
     (Name : String; Expected, Found : Natural; Err : in out Error);
   procedure Check_Exact
     (Name : String; Expected, Found : Natural; Err : in out Error) is
   begin
      if Err.Kind = Ok and then Expected /= Found then
         Err := Length_Error (Name, Expected, Found);
      end if;
   end Check_Exact;

   procedure Check_Scratch (N, Found : Natural; Err : in out Error);
   procedure Check_Scratch (N, Found : Natural; Err : in out Error) is
      Expected : constant Natural := Fft_Scratch_Len (N);
   begin
      if Err.Kind = Ok and then Found < Expected then
         Err := Length_Error ("scratch", Expected, Found);
      end if;
   end Check_Scratch;

   procedure Check_Finite_C (X : D.Complex_Array; Err : in out Error);
   procedure Check_Finite_C (X : D.Complex_Array; Err : in out Error) is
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
   end Check_Finite_C;

   procedure Check_Finite_R (X : Real_Array; Err : in out Error);
   procedure Check_Finite_R (X : Real_Array; Err : in out Error) is
   begin
      if Err.Kind /= Ok then
         return;
      end if;
      for V of X loop
         if not Fl.Is_Finite (V) then
            Err := Invalid ("x", "must be finite");
            return;
         end if;
      end loop;
   end Check_Finite_R;

   --  Checks a list of real standard uncertainties: N values or one.
   procedure Check_Std_Dev_R
     (Values : Real_Array; N : Natural; Err : in out Error);
   procedure Check_Std_Dev_R
     (Values : Real_Array; N : Natural; Err : in out Error) is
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
   end Check_Std_Dev_R;

   procedure Check_Std_Dev_C
     (Values : D.Complex_Array; N : Natural; Err : in out Error)
;
   procedure Check_Std_Dev_C
     (Values : D.Complex_Array; N : Natural; Err : in out Error)
   is
      Found : Error;
   begin
      if Err.Kind = Ok then
         D.Check_Std_Dev (Values, N, Found);
         Err := Found;
      end if;
   end Check_Std_Dev_C;

   --  The transform, not scaled, of the samples of Get into Output.
   procedure Transform
     (Get     : not null access function (I : Natural) return Types.Complex;
      N       : Positive;
      Dir     : Direction;
      Output  : in out D.Complex_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error)
;
   procedure Transform
     (Get     : not null access function (I : Natural) return Types.Complex;
      N       : Positive;
      Dir     : Direction;
      Output  : in out D.Complex_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error)
   is
      Short : Boolean;
   begin
      Err := Ok_Value;
      if K.Is_Smooth (N) then
         if Scratch'Length < N then
            Err := Length_Error ("scratch", N, Scratch'Length);
            return;
         end if;
         declare
            Table : D.Complex_Array
              renames Scratch (Scratch'First .. Scratch'First + N - 1);
         begin
            K.Fill_Roots (Table, Dir);
            K.Smooth (Get, N, Output, Table);
         end;
      else
         K.Bluestein (Get, N, Dir, Output, Scratch, Short);
         if Short then
            Err := Length_Error ("scratch", K.Work_Len (N), Scratch'Length);
         end if;
      end if;
   end Transform;

   --  Multiplies each item by a real factor.
   procedure Scale (Values : in out D.Complex_Array; C : Real);
   procedure Scale (Values : in out D.Complex_Array; C : Real) is
      Factor : constant Types.Complex := (Re => C, Im => 0.0);
   begin
      for V of Values loop
         V := D.Mul (V, Factor);
      end loop;
   end Scale;

   --  The variances of the bins of a transform of samples with independent
   --  errors. Total is the sum of the variances of both parts over all
   --  samples; Spectrum is the transform of the differences.
   procedure Spread
     (Total    : Real;
      Spectrum : D.Complex_Array;
      C        : Real;
      Variance : in out D.Variance_Array)
;
   procedure Spread
     (Total    : Real;
      Spectrum : D.Complex_Array;
      C        : Real;
      Variance : in out D.Variance_Array)
   is
      N      : constant Natural := Spectrum'Length;
      Half   : constant Real := Fl.From_F64 (0.5);
      Square : constant Real := C * C;

      function Part (V : Real) return Real
      is (if V > 0.0 then V * Square * Half else 0.0);
   begin
      for Idx in 0 .. Variance'Length - 1 loop
         declare
            Twice : constant Natural :=
              (if Idx >= N - Idx then Idx - (N - Idx) else Idx + Idx);
            P     : constant Types.Complex :=
              (if Twice < N then Spectrum (Spectrum'First + Twice) else Zero);
         begin
            Variance (Variance'First + Idx) :=
              (Re         => Part (Total + P.Re),
               Im         => Part (Total - P.Re),
               Covariance => P.Im * Half * Square);
         end;
      end loop;
   end Spread;

   --  The variances of both parts of sample J: one item for all or one each.
   procedure Parts
     (Std_Dev : D.Complex_Array; J : Natural; P, Q : out Real)
;
   procedure Parts
     (Std_Dev : D.Complex_Array; J : Natural; P, Q : out Real)
   is
      S : constant Types.Complex :=
        (if J < Std_Dev'Length
         then Std_Dev (Std_Dev'First + J)
         else Std_Dev (Std_Dev'First));
   begin
      P := S.Re * S.Re;
      Q := S.Im * S.Im;
   end Parts;

   procedure Fft
     (X       : D.Complex_Array;
      Dir     : Direction;
      Nrm     : Norm;
      Output  : in out D.Complex_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error)
   is
      N : constant Natural := X'Length;

      function Get (I : Natural) return Types.Complex
      is (if I < N then X (X'First + I) else Zero);
   begin
      Err := Ok_Value;
      Check_N ("x", N, Err);
      Check_Exact ("out", N, Output'Length, Err);
      Check_Finite_C (X, Err);
      Check_Scratch (N, Scratch'Length, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      Transform (Get'Access, N, Dir, Output, Scratch, Err);
      if Err.Kind = Ok then
         Scale (Output, D.Factor (N, Dir, Nrm));
      end if;
   end Fft;

   procedure Fft_U
     (X        : D.Complex_Array;
      Std_Dev  : D.Complex_Array;
      Dir      : Direction;
      Nrm      : Norm;
      Output   : in out D.Complex_Array;
      Variance : in out D.Variance_Array;
      Scratch  : in out D.Complex_Array;
      Err      : out Error)
   is
      N     : constant Natural := X'Length;
      Total : Real := 0.0;

      function Diff (I : Natural) return Types.Complex;
      function Diff (I : Natural) return Types.Complex is
         P, Q : Real;
      begin
         Parts (Std_Dev, I, P, Q);
         return (Re => P - Q, Im => 0.0);
      end Diff;
   begin
      Err := Ok_Value;
      Check_N ("x", N, Err);
      Check_Std_Dev_C (Std_Dev, N, Err);
      Check_Exact ("variance", N, Variance'Length, Err);
      Check_Exact ("out", N, Output'Length, Err);
      Check_Scratch (N, Scratch'Length, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      for J in 0 .. N - 1 loop
         declare
            P, Q : Real;
         begin
            Parts (Std_Dev, J, P, Q);
            Total := Total + (P + Q);
         end;
      end loop;
      Check_Finite_C (X, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      Transform (Diff'Access, N, Dir, Output, Scratch, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      Spread (Total, Output, D.Factor (N, Dir, Nrm), Variance);
      Fft (X, Dir, Nrm, Output, Scratch, Err);
   end Fft_U;

   procedure Rfft
     (X       : Real_Array;
      Nrm     : Norm;
      Output  : in out D.Complex_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error)
   is
      N : constant Natural := X'Length;

      function Get (I : Natural) return Types.Complex
      is (if I < N then (Re => X (X'First + I), Im => 0.0) else Zero);
   begin
      Err := Ok_Value;
      Check_N ("x", N, Err);
      Check_Exact ("out", N / 2 + 1, Output'Length, Err);
      Check_Finite_R (X, Err);
      Check_Scratch (N, Scratch'Length, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      declare
         S0   : constant Natural := Scratch'First;
         Buf  : D.Complex_Array renames Scratch (S0 .. S0 + N - 1);
         Work : D.Complex_Array
           renames Scratch (S0 + N .. Scratch'Last);
         C    : constant Types.Complex :=
           (Re => D.Factor (N, Forward, Nrm), Im => 0.0);
      begin
         Transform (Get'Access, N, Forward, Buf, Work, Err);
         if Err.Kind /= Ok then
            return;
         end if;
         for Idx in 0 .. Output'Length - 1 loop
            declare
               V    : constant Types.Complex := D.Mul (Buf (S0 + Idx), C);
               Edge : constant Boolean := Idx = 0 or else 2 * Idx = N;
            begin
               Output (Output'First + Idx) :=
                 (Re => V.Re, Im => (if Edge then 0.0 else V.Im));
            end;
         end loop;
      end;
   end Rfft;

   procedure Rfft_U
     (X        : Real_Array;
      Std_Dev  : Real_Array;
      Nrm      : Norm;
      Output   : in out D.Complex_Array;
      Variance : in out D.Variance_Array;
      Scratch  : in out D.Complex_Array;
      Err      : out Error)
   is
      N     : constant Natural := X'Length;
      Total : Real := 0.0;

      function Var (J : Natural) return Real
      is (if J < Std_Dev'Length
          then Std_Dev (Std_Dev'First + J) * Std_Dev (Std_Dev'First + J)
          else Std_Dev (Std_Dev'First) * Std_Dev (Std_Dev'First));

      function Get (J : Natural) return Types.Complex
      is (Re => Var (J), Im => 0.0);
   begin
      Err := Ok_Value;
      Check_N ("x", N, Err);
      Check_Std_Dev_R (Std_Dev, N, Err);
      Check_Exact ("variance", N / 2 + 1, Variance'Length, Err);
      Check_Exact ("out", N / 2 + 1, Output'Length, Err);
      Check_Scratch (N, Scratch'Length, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      for J in 0 .. N - 1 loop
         Total := Total + Var (J);
      end loop;
      declare
         S0   : constant Natural := Scratch'First;
         Buf  : D.Complex_Array renames Scratch (S0 .. S0 + N - 1);
         Work : D.Complex_Array
           renames Scratch (S0 + N .. Scratch'Last);
      begin
         Transform (Get'Access, N, Forward, Buf, Work, Err);
         if Err.Kind /= Ok then
            return;
         end if;
         Spread (Total, Buf, D.Factor (N, Forward, Nrm), Variance);
      end;
      Rfft (X, Nrm, Output, Scratch, Err);
   end Rfft_U;

   procedure Irfft
     (X       : D.Complex_Array;
      Nrm     : Norm;
      Output  : in out Real_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error)
   is
      N : constant Natural := Output'Length;

      --  Bin I of the whole spectrum, from the bins 0 .. N / 2.
      function Whole (I : Natural) return Types.Complex;
      function Whole (I : Natural) return Types.Complex is
         Flip : constant Boolean := 2 * I > N;
         Idx  : constant Natural := (if Flip then N - I else I);
         V    : constant Types.Complex :=
           (if Idx < X'Length then X (X'First + Idx) else Zero);
      begin
         if Idx = 0 or else 2 * Idx = N then
            return (Re => V.Re, Im => 0.0);
         elsif Flip then
            return (Re => V.Re, Im => -V.Im);
         end if;
         return V;
      end Whole;
   begin
      Err := Ok_Value;
      Check_N ("out", N, Err);
      Check_Exact ("x", N / 2 + 1, X'Length, Err);
      Check_Finite_C (X, Err);
      Check_Scratch (N, Scratch'Length, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      declare
         S0   : constant Natural := Scratch'First;
         Buf  : D.Complex_Array renames Scratch (S0 .. S0 + N - 1);
         Work : D.Complex_Array
           renames Scratch (S0 + N .. Scratch'Last);
         C    : constant Real := D.Factor (N, Inverse, Nrm);
      begin
         Transform (Whole'Access, N, Inverse, Buf, Work, Err);
         if Err.Kind /= Ok then
            return;
         end if;
         for Idx in 0 .. N - 1 loop
            Output (Output'First + Idx) := Buf (S0 + Idx).Re * C;
         end loop;
      end;
   end Irfft;

   procedure Irfft_U
     (X           : D.Complex_Array;
      Std_Dev     : D.Complex_Array;
      Nrm         : Norm;
      Output      : in out Real_Array;
      Out_Std_Dev : in out Real_Array;
      Scratch     : in out D.Complex_Array;
      Err         : out Error)
   is
      N     : constant Natural := Output'Length;
      Twice : constant Real := Fl.From_F64 (2.0);
      Base  : Real := 0.0;

      function Inner (J : Natural) return Boolean
      is (J > 0 and then 2 * J < N);

      function Diff (J : Natural) return Types.Complex;
      function Diff (J : Natural) return Types.Complex is
         P, Q : Real;
      begin
         Parts (Std_Dev, J, P, Q);
         return (Re => (if Inner (J) then Twice * (P - Q) else 0.0), Im => 0.0);
      end Diff;
   begin
      Err := Ok_Value;
      Check_N ("out", N, Err);
      Check_Std_Dev_C (Std_Dev, N / 2 + 1, Err);
      Check_Exact ("out_std_dev", N, Out_Std_Dev'Length, Err);
      Check_Exact ("x", N / 2 + 1, X'Length, Err);
      Check_Scratch (N, Scratch'Length, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      for J in 0 .. N / 2 loop
         if Inner (J) then
            declare
               P, Q : Real;
            begin
               Parts (Std_Dev, J, P, Q);
               Base := Base + Twice * (P + Q);
            end;
         end if;
      end loop;
      declare
         P0, Q0, PH, QH : Real;
      begin
         Parts (Std_Dev, 0, P0, Q0);
         Parts (Std_Dev, N / 2, PH, QH);
         Base := Base + P0 + (if N mod 2 = 0 then PH else 0.0);
      end;
      Irfft (X, Nrm, Output, Scratch, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      declare
         S0   : constant Natural := Scratch'First;
         Buf  : D.Complex_Array renames Scratch (S0 .. S0 + N - 1);
         Work : D.Complex_Array
           renames Scratch (S0 + N .. Scratch'Last);
         C    : constant Real := D.Factor (N, Inverse, Nrm);
      begin
         Transform (Diff'Access, N, Inverse, Buf, Work, Err);
         if Err.Kind /= Ok then
            return;
         end if;
         for J in 0 .. N - 1 loop
            declare
               Idx : constant Natural :=
                 (if J >= N - J then J - (N - J) else J + J);
               V   : constant Real := (Base + Buf (S0 + Idx).Re) * C * C;
            begin
               Out_Std_Dev (Out_Std_Dev'First + J) :=
                 (if V > 0.0 then Fl.Sqrt (V) else 0.0);
            end;
         end loop;
      end;
   end Irfft_U;

end Ricemath_Spectral_Core.Generic_Fourier;
