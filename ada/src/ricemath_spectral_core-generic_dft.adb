package body Ricemath_Spectral_Core.Generic_Dft is

   Tau : constant Long_Float := 6.283185307179586;

   function Real_Of (I : Natural) return Real
   is (Fl.From_F64 (Long_Float (I)));

   --  e**(-+2 pi i index / n) for index < n; the angle is at most half a turn.
   function Unit (Index, N : Natural; Dir : Direction) return Types.Complex;

   --  Checks a list of standard uncertainties: N values or one value.
   procedure Check_Std_Dev
     (Values : Complex_Array; N : Natural; Err : out Error);

   function Unit (Index, N : Natural; Dir : Direction) return Types.Complex is
      Turns : constant Real :=
        (if Index > N / 2
         then -(Real_Of (N - Index) / Real_Of (N))
         else Real_Of (Index) / Real_Of (N));
      S, C  : Real;
   begin
      Fl.Sin_Cos (Fl.From_F64 (Tau) * Turns, S, C);
      case Dir is
         when Forward =>
            return (Re => C, Im => -S);

         when Inverse =>
            return (Re => C, Im => S);
      end case;
   end Unit;

   --  The next index of the kernel of output K.
   function Next (I, N, K : Natural) return Natural
   is (if I >= N - K then I - (N - K) else I + K);

   function Mul (A, B : Types.Complex) return Types.Complex
   is (Re => A.Re * B.Re - A.Im * B.Im, Im => A.Re * B.Im + A.Im * B.Re);

   function Factor (N : Positive; Dir : Direction; Nrm : Norm) return Real is
   begin
      if (Nrm = Backward and then Dir = Inverse)
        or else (Nrm = Norm'(Forward) and then Dir = Forward)
      then
         return 1.0 / Real_Of (N);
      elsif Nrm = Ortho then
         return 1.0 / Fl.Sqrt (Real_Of (N));
      end if;
      return 1.0;
   end Factor;

   procedure Dft_Direct
     (X      : Complex_Array;
      Dir    : Direction;
      Nrm    : Norm;
      Output : in out Complex_Array;
      Err    : out Error)
   is
      N : constant Natural := X'Length;
   begin
      Err := (Kind => Ok);
      if N = 0 then
         Err :=
           (Kind        => Length,
            Length_Name => To_Text ("x"),
            Expected    => 1,
            Found       => 0);
         return;
      end if;
      if Output'Length /= N then
         Err :=
           (Kind        => Length,
            Length_Name => To_Text ("out"),
            Expected    => N,
            Found       => Output'Length);
         return;
      end if;
      for V of X loop
         if not (Fl.Is_Finite (V.Re) and then Fl.Is_Finite (V.Im)) then
            Err :=
              (Kind   => Invalid_Input,
               Name   => To_Text ("x"),
               Reason => To_Text ("must be finite"));
            return;
         end if;
      end loop;
      declare
         Scale : constant Types.Complex :=
           (Re => Factor (N, Dir, Nrm), Im => 0.0);
      begin
         for K in 0 .. N - 1 loop
            declare
               Sum : Types.Complex := Types.Complex_Zero;
               Idx : Natural := 0;
            begin
               for M in 0 .. N - 1 loop
                  declare
                     Term : constant Types.Complex :=
                       Mul (X (X'First + M), Unit (Idx, N, Dir));
                  begin
                     Sum := (Re => Sum.Re + Term.Re, Im => Sum.Im + Term.Im);
                  end;
                  Idx := Next (Idx, N, K);
               end loop;
               Output (Output'First + K) := Mul (Sum, Scale);
            end;
         end loop;
      end;
   end Dft_Direct;

   procedure Check_Std_Dev
     (Values : Complex_Array; N : Natural; Err : out Error)
   is
      function Good (V : Real) return Boolean
      is (Fl.Is_Finite (V) and then V >= 0.0);
   begin
      Err := (Kind => Ok);
      if Values'Length /= N and then Values'Length /= 1 then
         Err :=
           (Kind        => Length,
            Length_Name => To_Text ("std_dev"),
            Expected    => N,
            Found       => Values'Length);
         return;
      end if;
      for S of Values loop
         if not (Good (S.Re) and then Good (S.Im)) then
            Err :=
              (Kind   => Invalid_Input,
               Name   => To_Text ("std_dev"),
               Reason => To_Text ("must be finite and not negative"));
            return;
         end if;
      end loop;
   end Check_Std_Dev;

   procedure Dft_Direct_U
     (X        : Complex_Array;
      Std_Dev  : Complex_Array;
      Dir      : Direction;
      Nrm      : Norm;
      Output   : in out Complex_Array;
      Variance : in out Variance_Array;
      Err      : out Error)
   is
      N : constant Natural := X'Length;
   begin
      Check_Std_Dev (Std_Dev, N, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      if Variance'Length /= N then
         Err :=
           (Kind        => Length,
            Length_Name => To_Text ("variance"),
            Expected    => N,
            Found       => Variance'Length);
         return;
      end if;
      Dft_Direct (X, Dir, Nrm, Output, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      declare
         Scale  : constant Real := Factor (N, Dir, Nrm);
         Square : constant Real := Scale * Scale;
      begin
         for K in 0 .. N - 1 loop
            declare
               Sum : Types.Complex_Variance := Types.Variance_Zero;
               Idx : Natural := 0;
            begin
               for M in 0 .. N - 1 loop
                  declare
                     S    : constant Types.Complex :=
                       Std_Dev (Std_Dev'First + M mod Std_Dev'Length);
                     W    : constant Types.Complex := Unit (Idx, N, Dir);
                     A    : constant Real := S.Re * S.Re;
                     B    : constant Real := S.Im * S.Im;
                     Wre2 : constant Real := W.Re * W.Re;
                     Wim2 : constant Real := W.Im * W.Im;
                  begin
                     Sum.Re := Sum.Re + A * Wre2 + B * Wim2;
                     Sum.Im := Sum.Im + A * Wim2 + B * Wre2;
                     Sum.Covariance :=
                       Sum.Covariance + (A - B) * (W.Re * W.Im);
                  end;
                  Idx := Next (Idx, N, K);
               end loop;
               Variance (Variance'First + K) :=
                 (Re         => Sum.Re * Square,
                  Im         => Sum.Im * Square,
                  Covariance => Sum.Covariance * Square);
            end;
         end loop;
      end;
   end Dft_Direct_U;

end Ricemath_Spectral_Core.Generic_Dft;
