--  A different transform on each axis of an N-d array, and batches of
--  rows of unequal length. The array is in C order: the last index is the
--  fastest. A shape lists the length of each axis, and the kinds list the
--  transform of each axis. The caller gives the scratch buffer.

with Ricemath_Spectral_Core.Generic_Axes;
with Ricemath_Spectral_Core.Generic_Cosine;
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
   with package A is new
     Ricemath_Spectral_Core.Generic_Axes (Real, Types, Fl, D, K, F);
   with package C is new
     Ricemath_Spectral_Core.Generic_Cosine (Real, Types, Fl, D, K, F);
package Ricemath_Spectral_Core.Generic_Mixed with
    SPARK_Mode => Off  --  float arithmetic and access to subprogram
is

   type Kind_Array is array (Positive range <>) of Axis_Kind;

   --  The scratch length of Transform_Axes: the maximum over the axes
   --  that have a transform of 4 n + the work, where n is the length of
   --  the axis and the work is Fft_Scratch_Len (n) for Fourier or
   --  Real_Scratch_Len (n, kind) for a real kind. 0 when no axis has a
   --  transform. Saturates at Natural'Last. Errors: none.
   function Transform_Axes_Scratch_Len
     (Shape : A.Index_Array; Kinds : Kind_Array) return Natural;

   --  The transform of each axis in turn, with the kind of that axis.
   --  Formula: No_Transform leaves the axis; Fourier is Fft on each line;
   --  a real kind is Real_Transform of the real part and of the imaginary
   --  part of each line. The norm factor applies once for each axis.
   --  Units: those of X. Errors (Err): Length "kinds" (expected the number
   --  of axes); Invalid_Input "shape" (each length from 1 to 2**32 - 1, or
   --  a Fourier length of a real kind above 2**32 - 1); Length "shape"
   --  (Dct1 needs 2); Invalid_Input "kinds" (the types V to VIII are not
   --  supported); Overflow "shape" (the product does not fit); Length "x",
   --  "out" (expected the product), "scratch" (expected
   --  Transform_Axes_Scratch_Len); Invalid_Input "x" (must be finite).
   --  Output is then unchanged.
   procedure Transform_Axes
     (X       : D.Complex_Array;
      Shape   : A.Index_Array;
      Kinds   : Kind_Array;
      Nrm     : Norm;
      Output  : in out D.Complex_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error);

   --  The work of Transform_Axes, and the variance of each result.
   --  Formula: independent errors on each part of each item; the variance
   --  is exact for the linear map: for a real kind it is the sum of the
   --  squares of the matrix, for Fourier the squares are a transform at
   --  twice the frequency. Units: the square of those of X. Errors (Err):
   --  those of Transform_Axes, and Length or Invalid_Input "std_dev" (the
   --  product of the shape or one item; finite, not negative), Length
   --  "variance". Outputs are then unchanged. Output has the bits of
   --  Transform_Axes.
   procedure Transform_Axes_U
     (X        : D.Complex_Array;
      Std_Dev  : D.Complex_Array;
      Shape    : A.Index_Array;
      Kinds    : Kind_Array;
      Nrm      : Norm;
      Output   : in out D.Complex_Array;
      Variance : in out D.Variance_Array;
      Scratch  : in out D.Complex_Array;
      Err      : out Error);

   --  The scratch length of Fft_Batch: the maximum over the rows of
   --  Fft_Scratch_Len (n), where n is the length of the row; an empty row
   --  counts for 0. Saturates at Natural'Last. Errors: none.
   function Fft_Batch_Scratch_Len (Offsets : A.Index_Array) return Natural;

   --  The Fourier transform of each row. Row i is X (Offsets (i) ..
   --  Offsets (i + 1) - 1), 0-based. Formula: Fft on each row, so each row
   --  has the bits of Fft on that row. Units: those of X. Errors (Err):
   --  Invalid_Input "offsets" (must start with 0; the last offset must be
   --  the length of x; must not fall; a row longer than 2**32 - 1); Length
   --  "out" (expected the length of x), "scratch" (expected
   --  Fft_Batch_Scratch_Len); Invalid_Input "x" (must be finite). Output
   --  is then unchanged.
   procedure Fft_Batch
     (X       : D.Complex_Array;
      Offsets : A.Index_Array;
      Dir     : Direction;
      Nrm     : Norm;
      Output  : in out D.Complex_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error);

   --  The work of Fft_Batch, and the variance of each result. Formula:
   --  Fft_U on each row; Std_Dev has one item for all rows, or one item
   --  for each sample. Units: the square of those of X. Errors (Err): those
   --  of Fft_Batch, and Length or Invalid_Input "std_dev" (finite, not
   --  negative), Length "variance". Outputs are then unchanged.
   procedure Fft_Batch_U
     (X        : D.Complex_Array;
      Std_Dev  : D.Complex_Array;
      Offsets  : A.Index_Array;
      Dir      : Direction;
      Nrm      : Norm;
      Output   : in out D.Complex_Array;
      Variance : in out D.Variance_Array;
      Scratch  : in out D.Complex_Array;
      Err      : out Error);

end Ricemath_Spectral_Core.Generic_Mixed;
