--  The uncertainty of a complex output, and the step to amplitude and phase.

with Ricemath_Spectral_Core.Generic_Float;
with Ricemath_Spectral_Core.Generic_Types;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Spectral_Core.Generic_Types (Real);
   with package Fl is new Ricemath_Spectral_Core.Generic_Float (Real);
package Ricemath_Spectral_Core.Generic_Uncertainty with
    SPARK_Mode => Off  --  float arithmetic and math functions
is

   --  Polar form of a complex value with standard uncertainties.
   --  Formula: amplitude = hypot (re, im); phase = atan2 (im, re); the
   --  variance of amplitude and phase comes from the first derivative of
   --  the variance (re, im, covariance). Units: the unit of Value for
   --  amplitude, radians for phase (-pi to pi).
   --  Errors (Err): Invalid_Input "value" when Value is not finite;
   --  Invalid_Input "variance" when a variance is negative or a part is
   --  not finite; Invalid_Input "value" (is zero within its uncertainty)
   --  when amplitude**2 is not above the largest variance in any
   --  direction. Result is then unchanged.
   procedure Polar
     (Value    : Types.Complex;
      Variance : Types.Complex_Variance;
      Result   : in out Types.Polar;
      Err      : out Error);

end Ricemath_Spectral_Core.Generic_Uncertainty;
