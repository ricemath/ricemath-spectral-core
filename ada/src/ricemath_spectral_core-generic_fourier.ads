--  Fourier transforms of any length: complex, real and inverse real, with
--  uncertainties. The caller gives the scratch buffer: its length is
--  Fft_Scratch_Len for every function here.

with Ricemath_Spectral_Core.Generic_Dft;
with Ricemath_Spectral_Core.Generic_Float;
with Ricemath_Spectral_Core.Generic_Kernel;
with Ricemath_Spectral_Core.Generic_Types;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Spectral_Core.Generic_Types (Real);
   with package Fl is new Ricemath_Spectral_Core.Generic_Float (Real);
   with
     package D is new Ricemath_Spectral_Core.Generic_Dft (Real, Types, Fl);
   with
     package K is
       new Ricemath_Spectral_Core.Generic_Kernel (Real, Types, Fl, D);
package Ricemath_Spectral_Core.Generic_Fourier with
    SPARK_Mode => Off  --  float arithmetic and access to subprogram
is

   type Real_Array is array (Positive range <>) of Real;

   --  Items of scratch that a transform of N samples needs: N items, and
   --  the work of Bluestein's method when N has a prime factor above 5.
   --  The value saturates at Natural'Last. Errors: none.
   function Fft_Scratch_Len (N : Natural) return Natural;

   --  The next length that is a product of 2, 3 and 5, and not below N.
   --  Errors (Err): Invalid_Input "n" (must be at least 1) when N is 0;
   --  Overflow "next_fast_len" when the result is above Natural'Last.
   procedure Next_Fast_Len (N : Natural; Result : out Natural; Err : out Error);

   --  The complex transform of any length, with the conventions of numpy.
   --  Formula: out (k) = c * sum over j of x (j) e**(-+2 pi i j k / N), c
   --  from Nrm. Units: those of X. Errors (Err): Length "x" (expected 1)
   --  when X is empty; Length "out" when Output'Length /= N; Invalid_Input
   --  "x" (must be finite); Length "scratch" when Scratch is shorter than
   --  Fft_Scratch_Len. Output is then unchanged.
   procedure Fft
     (X       : D.Complex_Array;
      Dir     : Direction;
      Nrm     : Norm;
      Output  : in out D.Complex_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error);

   --  The work of Fft, and the variance of each result.
   --  Formula: each part of each sample has the standard uncertainty of
   --  Std_Dev (N items, or one for all), independent of the others; the
   --  variance is exact for the linear map. Units: the square of those of
   --  X. Errors (Err): Length "x"; Length or Invalid_Input "std_dev";
   --  Length "variance", "out", "scratch"; Invalid_Input "x". Outputs are
   --  then unchanged. Output has the same bits as the result of Fft.
   procedure Fft_U
     (X        : D.Complex_Array;
      Std_Dev  : D.Complex_Array;
      Dir      : Direction;
      Nrm      : Norm;
      Output   : in out D.Complex_Array;
      Variance : in out D.Variance_Array;
      Scratch  : in out D.Complex_Array;
      Err      : out Error);

   --  The transform of real samples: the N / 2 + 1 first bins.
   --  Formula: as Fft, forward; the bins 0 and N / 2 (N even) are real.
   --  Units: those of X. Errors (Err): Length "x" (expected 1); Length
   --  "out" (expected N / 2 + 1); Invalid_Input "x"; Length "scratch".
   procedure Rfft
     (X       : Real_Array;
      Nrm     : Norm;
      Output  : in out D.Complex_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error);

   --  The work of Rfft, and the variance of each bin.
   --  Formula: as Fft_U with real standard uncertainties. Units: the
   --  square of those of X. Errors (Err): Length "x"; Length or
   --  Invalid_Input "std_dev"; Length "variance", "out" (expected N / 2 + 1),
   --  "scratch"; Invalid_Input "x". Outputs are then unchanged.
   procedure Rfft_U
     (X        : Real_Array;
      Std_Dev  : Real_Array;
      Nrm      : Norm;
      Output   : in out D.Complex_Array;
      Variance : in out D.Variance_Array;
      Scratch  : in out D.Complex_Array;
      Err      : out Error);

   --  The inverse of Rfft: N = Output'Length samples from N / 2 + 1 bins.
   --  Formula: inverse transform of the bins and their mirror; the imaginary
   --  part of bin 0 and of bin N / 2 (N even) is ignored. Units: those of
   --  X. Errors (Err): Length "out" (expected 1); Length "x" (expected
   --  N / 2 + 1); Invalid_Input "x" (must be finite); Length "scratch".
   procedure Irfft
     (X       : D.Complex_Array;
      Nrm     : Norm;
      Output  : in out Real_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error);

   --  The work of Irfft, and the standard uncertainty of each sample.
   --  Formula: the square root of the exact variance of the linear map.
   --  Units: those of X. Errors (Err): Length "out"; Length or Invalid_Input
   --  "std_dev" (N / 2 + 1 items or one); Length "out_std_dev" (expected
   --  N), "x", "scratch"; then those of Irfft.
   procedure Irfft_U
     (X           : D.Complex_Array;
      Std_Dev     : D.Complex_Array;
      Nrm         : Norm;
      Output      : in out Real_Array;
      Out_Std_Dev : in out Real_Array;
      Scratch     : in out D.Complex_Array;
      Err         : out Error);

end Ricemath_Spectral_Core.Generic_Fourier;
