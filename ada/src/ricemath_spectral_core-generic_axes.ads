--  Transforms along chosen axes of an N-d array, frequency lists and
--  shifts. The array is in C order: the last index is the fastest. A shape
--  lists the length of each axis; an axis is a 0-based index into it. The
--  work goes one line at a time through the scratch of the caller.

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
package Ricemath_Spectral_Core.Generic_Axes with
    SPARK_Mode => Off  --  float arithmetic and access to subprogram
is

   type Index_Array is array (Positive range <>) of Natural;

   --  The scratch length of Fftn: the maximum over the axes of 2 n and
   --  Fft_Scratch_Len (n), where n is the length of the axis. An axis not
   --  in the shape counts for nothing. 0 when there is no axis. Saturates
   --  at Natural'Last. Errors: none.
   function Fftn_Scratch_Len
     (Shape : Index_Array; Axes : Index_Array) return Natural;

   --  The transform along the axes, one after the other.
   --  Formula: Fft along each axis of Axes; the norm factor applies once
   --  for each axis. Units: those of X. Errors (Err): Invalid_Input "shape"
   --  (each length from 1); Overflow "shape" (the product is above
   --  Natural'Last); Invalid_Input "axes" (not in the shape; two times);
   --  Length "x", "out" (expected the product), "scratch" (expected
   --  Fftn_Scratch_Len); Invalid_Input "x" (must be finite). Output is then
   --  unchanged.
   procedure Fftn
     (X       : D.Complex_Array;
      Shape   : Index_Array;
      Axes    : Index_Array;
      Dir     : Direction;
      Nrm     : Norm;
      Output  : in out D.Complex_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error);

   --  The work of Fftn, and the variance of each result.
   --  Formula: independent errors on each part of each item; the variance
   --  is exact for the linear map. Units: the square of those of X.
   --  Errors (Err): those of Fftn, and Length or Invalid_Input "std_dev"
   --  (the product of the shape or one item; finite, not negative), Length
   --  "variance". Outputs are then unchanged.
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
      Err      : out Error);

   --  The scratch length of Rfftn: that of Fftn. Errors: none.
   function Rfftn_Scratch_Len
     (Shape : Index_Array; Axes : Index_Array) return Natural;

   --  The scratch length of Irfftn: the items of the half spectrum, and
   --  Fftn_Scratch_Len. 0 when there is no axis or the last axis is not in
   --  the shape. Saturates at Natural'Last. Errors: none.
   function Irfftn_Scratch_Len
     (Shape : Index_Array; Axes : Index_Array) return Natural;

   --  The transform of a real array along the axes. The last axis of Axes
   --  is the real axis: it keeps n / 2 + 1 bins.
   --  Formula: Rfft along the last axis, then Fft along the other axes in
   --  the order of Axes; the norm factor applies once for each axis. The
   --  bins 0 and n / 2 of the real axis are real. Units: those of X.
   --  Errors (Err): those of Fftn; Invalid_Input "axes" (at least one axis
   --  is needed); Length "x" (expected the product of the shape), "out"
   --  (expected the product with the last axis cut to n / 2 + 1),
   --  "scratch" (expected Rfftn_Scratch_Len). Output is then unchanged.
   procedure Rfftn
     (X       : F.Real_Array;
      Shape   : Index_Array;
      Axes    : Index_Array;
      Nrm     : Norm;
      Output  : in out D.Complex_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error);

   --  The inverse of Rfftn: a real array from its half spectrum. Shape is
   --  the shape of the real result.
   --  Formula: Fft backward along the other axes, then Irfft along the last
   --  axis. Units: those of X. Errors (Err): those of Rfftn, with Length
   --  "x" (expected the half spectrum), "out" (expected the product of the
   --  shape) and "scratch" (expected Irfftn_Scratch_Len); Invalid_Input
   --  "x" (must be finite). Output is then unchanged.
   procedure Irfftn
     (X       : D.Complex_Array;
      Shape   : Index_Array;
      Axes    : Index_Array;
      Nrm     : Norm;
      Output  : in out F.Real_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error);

   --  The work of Rfftn, and the variance of each bin.
   --  Formula: independent errors on each sample; the variance is exact for
   --  the linear map, as the sum over the samples. Units: the square of
   --  those of X. Errors (Err): those of Rfftn, and Length or Invalid_Input
   --  "std_dev" (the product of the shape or one item; finite, not
   --  negative), Length "variance" (expected the half spectrum). Outputs
   --  are then unchanged.
   procedure Rfftn_U
     (X        : F.Real_Array;
      Std_Dev  : F.Real_Array;
      Shape    : Index_Array;
      Axes     : Index_Array;
      Nrm      : Norm;
      Output   : in out D.Complex_Array;
      Variance : in out D.Variance_Array;
      Scratch  : in out D.Complex_Array;
      Err      : out Error);

   --  The work of Irfftn, and the standard uncertainty of each sample.
   --  Formula: independent errors on each part of each bin of the half
   --  spectrum; the bins of the real axis count two times, except the bins
   --  0 and n / 2. Units: those of X. Errors (Err): those of Irfftn, and
   --  Length or Invalid_Input "std_dev" (the half spectrum or one item;
   --  finite, not negative), Length "out_std_dev" (expected the product of
   --  the shape). Outputs are then unchanged.
   procedure Irfftn_U
     (X           : D.Complex_Array;
      Std_Dev     : D.Complex_Array;
      Shape       : Index_Array;
      Axes        : Index_Array;
      Nrm         : Norm;
      Output      : in out F.Real_Array;
      Out_Std_Dev : in out F.Real_Array;
      Scratch     : in out D.Complex_Array;
      Err         : out Error);

   --  The frequencies of Fft for Output'Length samples of the given spacing.
   --  Formula: out (k) = k / (n d) for k <= (n - 1) / 2, else (k - n) / (n d).
   --  Units: 1 / the unit of Spacing. Errors (Err): Length "out" (expected
   --  1) when Output is empty; Invalid_Input "spacing" (must be finite and
   --  not zero).
   procedure Fftfreq
     (Spacing : Real; Output : in out F.Real_Array; Err : out Error);

   --  The frequencies of Rfft for N samples of the given spacing.
   --  Formula: out (k) = k / (n d), k = 0 .. n / 2. Units: 1 / the unit of
   --  Spacing. Errors (Err): Length "n" (expected 1) when N is 0;
   --  Invalid_Input "spacing"; Length "out" (expected n / 2 + 1).
   procedure Rfftfreq
     (N       : Natural;
      Spacing : Real;
      Output  : in out F.Real_Array;
      Err     : out Error);

   --  Moves the zero frequency to the middle along the axes (numpy
   --  fftshift): each line rotates by n / 2 places. Units: none.
   --  Errors (Err): the layout errors of Fftn; Length "x" (expected the
   --  product of the shape).
   generic
      type Item is private;
      type Item_Array is array (Positive range <>) of Item;
   procedure Fftshift
     (X : in out Item_Array; Shape, Axes : Index_Array; Err : out Error);

   --  The inverse of Fftshift: each line rotates by n - n / 2 places.
   --  Units: none. Errors (Err): those of Fftshift.
   generic
      type Item is private;
      type Item_Array is array (Positive range <>) of Item;
   procedure Ifftshift
     (X : in out Item_Array; Shape, Axes : Index_Array; Err : out Error);

end Ricemath_Spectral_Core.Generic_Axes;
