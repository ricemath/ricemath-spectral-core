--  The public structs of the crate over a float type.

generic
   type Real is digits <>;
package Ricemath_Spectral_Core.Generic_Types with
    SPARK_Mode => Off  --  float arithmetic in the later parts
is

   type Complex is record
      Re : Real := 0.0;
      Im : Real := 0.0;
   end record;

   Complex_Zero : constant Complex := (Re => 0.0, Im => 0.0);

   type Complex_Variance is record
      Re         : Real := 0.0;
      Im         : Real := 0.0;
      Covariance : Real := 0.0;
   end record;

   Variance_Zero : constant Complex_Variance :=
     (Re => 0.0, Im => 0.0, Covariance => 0.0);

   type Polar is record
      Amplitude         : Real := 0.0;
      Amplitude_Std_Dev : Real := 0.0;
      Phase             : Real := 0.0;
      Phase_Std_Dev     : Real := 0.0;
   end record;

   function To_Complex (Re, Im : Real) return Complex
   is (Re => Re, Im => Im);

end Ricemath_Spectral_Core.Generic_Types;
