--  The Hartley transform, the MDCT and the Walsh-Hadamard transform of
--  real samples. The caller gives each buffer; none of these needs a
--  scratch buffer. On an error the output is unchanged.

with Ricemath_Spectral_Core.Generic_Dft;
with Ricemath_Spectral_Core.Generic_Float;
with Ricemath_Spectral_Core.Generic_Fourier;
with Ricemath_Spectral_Core.Generic_Kernel;
with Ricemath_Spectral_Core.Generic_Types;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Spectral_Core.Generic_Types (Real);
   with package Fl is new Ricemath_Spectral_Core.Generic_Float (Real);
   with package D is new Ricemath_Spectral_Core.Generic_Dft (Real, Types, Fl);
   with package K is new
     Ricemath_Spectral_Core.Generic_Kernel (Real, Types, Fl, D);
   with package F is new
     Ricemath_Spectral_Core.Generic_Fourier (Real, Types, Fl, D, K);
package Ricemath_Spectral_Core.Generic_Trig with
    SPARK_Mode => Off  --  float arithmetic and math functions
is

   --  Discrete Hartley transform by the defining sum.
   --  Formula: out (k) = s * sum over j of x (j) (cos (2 pi j k / n) +
   --  sin (2 pi j k / n)); s is 1 for Backward, 1/n for Forward and
   --  1/sqrt (n) for Ortho. Cost: n**2. Units: those of X. Errors (Err):
   --  Length "x" for no sample; Length "out" when Output'Length /=
   --  X'Length; Invalid_Input "x" for a value that is not finite.
   procedure Hartley
     (X      : F.Real_Array;
      Nrm    : Norm;
      Output : in out F.Real_Array;
      Err    : out Error);

   --  The inverse of Hartley: the same sum, the scale of the other
   --  direction (Backward divides by n, Forward has no scale). Errors
   --  (Err): those of Hartley.
   procedure Inverse_Hartley
     (X      : F.Real_Array;
      Nrm    : Norm;
      Output : in out F.Real_Array;
      Err    : out Error);

   --  Hartley and the exact standard uncertainty of each coefficient.
   --  Formula: std_out (k) = s * sqrt (sum over j of (std_dev (j) (cos +
   --  sin))**2). Units: those of X. Errors (Err): Length or Invalid_Input
   --  "std_dev" (N items or one; finite, not negative); Length "std_out"
   --  when Std_Out'Length /= X'Length; then those of Hartley.
   procedure Hartley_U
     (X       : F.Real_Array;
      Std_Dev : F.Real_Array;
      Nrm     : Norm;
      Output  : in out F.Real_Array;
      Std_Out : in out F.Real_Array;
      Err     : out Error);

   --  MDCT of a block of 2N samples to N coefficients.
   --  Formula: out (k) = sum over n of window (n) x (n) cos (pi / N (n +
   --  1/2 + N/2) (k + 1/2)). Units: those of X. Errors (Err):
   --  Invalid_Input "x" for no sample or an odd count; Length "window"
   --  when Window'Length /= X'Length; Length "out" when Output'Length /=
   --  X'Length / 2; Invalid_Input "x" or "window" for a value that is not
   --  finite; Overflow "trig" when the angle does not fit.
   procedure Mdct
     (X      : F.Real_Array;
      Window : F.Real_Array;
      Output : in out F.Real_Array;
      Err    : out Error);

   --  Inverse MDCT of N coefficients to a block of 2N samples.
   --  Formula: out (n) = 2/N window (n) sum over k of x (k) cos (pi / N
   --  (n + 1/2 + N/2) (k + 1/2)); overlap-add with a shift of N gives
   --  the signal back for a Princen-Bradley window. Errors (Err):
   --  Invalid_Input "x" for no coefficient; Length "window" or "out" when
   --  its length is not 2 N; Invalid_Input for a value that is not
   --  finite; Overflow "trig".
   procedure Imdct
     (X      : F.Real_Array;
      Window : F.Real_Array;
      Output : in out F.Real_Array;
      Err    : out Error);

   --  Walsh-Hadamard transform for a length that is a power of two.
   --  Formula: out (k) = s * sum over j of (-1)**popcount (j and k) x (j)
   --  in Natural_Order; Sequency sorts the rows by their sign changes.
   --  Scale s as for Hartley. Units: those of X. Errors (Err): Length "x"
   --  for no sample; Length "out"; Invalid_Input "x" for a value that is
   --  not finite or a length that is not a power of two.
   procedure Walsh_Hadamard
     (X      : F.Real_Array;
      Order  : Walsh_Order;
      Nrm    : Norm;
      Output : in out F.Real_Array;
      Err    : out Error);

   --  The inverse of Walsh_Hadamard for the same Order and Nrm. Errors
   --  (Err): those of Walsh_Hadamard.
   procedure Inverse_Walsh_Hadamard
     (X      : F.Real_Array;
      Order  : Walsh_Order;
      Nrm    : Norm;
      Output : in out F.Real_Array;
      Err    : out Error);

end Ricemath_Spectral_Core.Generic_Trig;
