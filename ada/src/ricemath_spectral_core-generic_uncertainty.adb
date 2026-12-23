package body Ricemath_Spectral_Core.Generic_Uncertainty is

   function Root (V : Real) return Real
   is (if V > 0.0 then Fl.Sqrt (V) else 0.0);

   procedure Polar
     (Value    : Types.Complex;
      Variance : Types.Complex_Variance;
      Result   : in out Types.Polar;
      Err      : out Error) is
   begin
      Err := (Kind => Ok);
      if not (Fl.Is_Finite (Value.Re) and then Fl.Is_Finite (Value.Im)) then
         Err :=
           (Kind   => Invalid_Input,
            Name   => To_Text ("value"),
            Reason => To_Text ("must be finite"));
         return;
      end if;
      if not (Fl.Is_Finite (Variance.Re)
              and then Variance.Re >= 0.0
              and then Fl.Is_Finite (Variance.Im)
              and then Variance.Im >= 0.0
              and then Fl.Is_Finite (Variance.Covariance))
      then
         Err :=
           (Kind   => Invalid_Input,
            Name   => To_Text ("variance"),
            Reason => To_Text ("must be finite and not negative"));
         return;
      end if;
      declare
         Re      : constant Real := Variance.Re;
         Im      : constant Real := Variance.Im;
         Cov     : constant Real := Variance.Covariance;
         Half    : constant Real := Fl.From_F64 (0.5);
         Largest : constant Real :=
           (Re + Im) * Half + Fl.Hypot ((Re - Im) * Half, Cov);
         Amp     : constant Real := Fl.Hypot (Value.Re, Value.Im);
      begin
         if Amp * Amp <= Largest then
            Err :=
              (Kind   => Invalid_Input,
               Name   => To_Text ("value"),
               Reason => To_Text ("is zero within its uncertainty"));
            return;
         end if;
         declare
            Cos    : constant Real := Value.Re / Amp;
            Sin    : constant Real := Value.Im / Amp;
            Cross  : constant Real := Cos * Sin * Cov * Fl.From_F64 (2.0);
            Along  : constant Real := Cos * Cos * Re + Sin * Sin * Im + Cross;
            Across : constant Real := Sin * Sin * Re + Cos * Cos * Im - Cross;
         begin
            Result :=
              (Amplitude         => Amp,
               Amplitude_Std_Dev => Root (Along),
               Phase             => Fl.Atan2 (Value.Im, Value.Re),
               Phase_Std_Dev     => Root (Across) / Amp);
         end;
      end;
   end Polar;

end Ricemath_Spectral_Core.Generic_Uncertainty;
