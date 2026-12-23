--  The discrete Fourier transform by its defining sum.

with Ricemath_Spectral_Core.Generic_Float;
with Ricemath_Spectral_Core.Generic_Types;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Spectral_Core.Generic_Types (Real);
   with package Fl is new Ricemath_Spectral_Core.Generic_Float (Real);
package Ricemath_Spectral_Core.Generic_Dft with
    SPARK_Mode => Off  --  float arithmetic and math functions
is

   type Complex_Array is array (Positive range <>) of Types.Complex;

   type Variance_Array is array (Positive range <>) of Types.Complex_Variance;

   --  The value of a count as a Real (the Rust real ()).
   function Real_Of (I : Natural) return Real;

   --  e**(-+2 pi i index / n) for index < n; the angle is at most half a turn.
   function Unit (Index, N : Natural; Dir : Direction) return Types.Complex;

   --  The complex product, with the operations of the Rust Mul.
   function Mul (A, B : Types.Complex) return Types.Complex;

   --  Checks a list of standard uncertainties: N values or one value for
   --  all. Errors (Err): Length "std_dev" (expected N); Invalid_Input
   --  "std_dev" (must be finite and not negative).
   procedure Check_Std_Dev
     (Values : Complex_Array; N : Natural; Err : out Error);

   --  The factor of the norm: 1 / N for Backward inverse and Forward
   --  forward, 1 / sqrt (N) for Ortho, else 1.
   function Factor (N : Positive; Dir : Direction; Nrm : Norm) return Real;

   --  The transform of X by the defining sum.
   --  Formula: out (k) = c * sum over n of x (n) * e**(-+2 pi i n k / N),
   --  c from Nrm. Units: those of X. The work is N * N.
   --  Errors (Err): Length "x" (expected 1) when X is empty; Length "out"
   --  when Output'Length /= X'Length; Invalid_Input "x" (must be finite)
   --  when X is not finite. Output is then unchanged.
   procedure Dft_Direct
     (X      : Complex_Array;
      Dir    : Direction;
      Nrm    : Norm;
      Output : in out Complex_Array;
      Err    : out Error);

   --  The work of Dft_Direct, and the variance of each result.
   --  Formula: each part of each sample has the standard uncertainty of
   --  Std_Dev (one item for all, or one for each sample), independent of
   --  the others; the variance is exact for the linear map, scaled by the
   --  square of the norm factor. Units: the square of those of X.
   --  Errors (Err): Length or Invalid_Input naming "std_dev" (length not
   --  N or 1; a value negative or not finite), Length "variance", then
   --  the errors of Dft_Direct. Outputs are then unchanged.
   procedure Dft_Direct_U
     (X        : Complex_Array;
      Std_Dev  : Complex_Array;
      Dir      : Direction;
      Nrm      : Norm;
      Output   : in out Complex_Array;
      Variance : in out Variance_Array;
      Err      : out Error);

end Ricemath_Spectral_Core.Generic_Dft;
