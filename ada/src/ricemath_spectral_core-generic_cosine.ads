--  Real cosine and sine transforms of types I to VIII. Types I to IV use
--  one Fourier transform of a phase-rotated input. Types V to VIII use
--  the defining sum and no scratch. The caller gives the scratch buffer:
--  its length is Real_Scratch_Len.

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
package Ricemath_Spectral_Core.Generic_Cosine with
    SPARK_Mode => Off  --  float arithmetic and access to subprogram
is

   --  True for the types V to VIII, which use the defining sum.
   function Is_Extended (Kind : Real_Kind) return Boolean;

   --  The integer denominator d of the angle in units of pi: n - 1 for
   --  Dct1, n + 1 for Dst1, else n. Saturates at Natural'Last.
   function Denominator (N : Natural; Kind : Real_Kind) return Natural;

   --  The scale of a real transform at index K (0-based), with the
   --  correction of the end points for Ortho. Units: none.
   function Scale
     (N : Natural; K : Natural; Kind : Real_Kind; Nrm : Norm) return Real;

   --  The input weight at index J (0-based): one half at an end point of
   --  the types I and III, and its square root for Ortho. Units: none.
   function Weight
     (N : Natural; J : Natural; Kind : Real_Kind; Nrm : Norm) return Real;

   --  The offsets a and b of the kernel, and the index offset, of the
   --  types I to IV. Units: none.
   procedure Offsets (Kind : Real_Kind; A, B : out Real; Offset : out Natural);

   --  True for a sine kernel of the types I to IV.
   function Is_Sine (Kind : Real_Kind) return Boolean;

   --  The rotation e**(-i angle), the angle in radians. Units: none.
   function Turn (Angle : Real) return Types.Complex;

   --  Items of scratch that the transforms need for N samples. The
   --  Fourier length is 2 (n - 1) for Dct1, 2 (n + 1) for Dst1 and 2 n
   --  for the other types of I to IV; scratch holds the input, the output
   --  and Fft_Scratch_Len items. The types V to VIII need 0. The value
   --  saturates at Natural'Last. Errors: none.
   function Real_Scratch_Len (N : Natural; Kind : Real_Kind) return Natural;

   --  A cosine or sine transform of real samples; the result is real.
   --  Formula: out (k) = c (k) * sum over j of 2 w (j) x (j) f (pi (j + a)
   --  (k + b) / d), f the cosine or the sine; (a, b) is (0, 0), (1/2, 0),
   --  (0, 1/2), (1/2, 1/2) for the cosine I to IV and (1, 1), (1/2, 1),
   --  (1, 1/2), (1/2, 1/2) for the sine I to IV. Backward has no scale,
   --  Forward divides by 2 d, Ortho by sqrt (2 d) with the end-point
   --  factors. Units: those of X. Errors (Err): Length "x" (expected 1,
   --  or 2 for Dct1) for too few samples; Invalid_Input "x" for a Fourier
   --  length above 2**32 - 1 or a value that is not finite; Length "out"
   --  when Output'Length /= X'Length; Length "scratch" when Scratch is
   --  shorter than Real_Scratch_Len; Overflow "real_transform" when the
   --  size does not fit. Output is then unchanged.
   procedure Real_Transform
     (X       : F.Real_Array;
      Kind    : Real_Kind;
      Nrm     : Norm;
      Output  : in out F.Real_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error);

   --  The inverse of Real_Transform for the same Kind and Nrm.
   --  Formula: types II and III are exchanged, types I and IV invert
   --  themselves; Backward and Forward exchange their scale. Units: those
   --  of X. Errors (Err): those of Real_Transform.
   procedure Inverse_Real_Transform
     (X       : F.Real_Array;
      Kind    : Real_Kind;
      Nrm     : Norm;
      Output  : in out F.Real_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error);

   --  The work of Real_Transform, and the standard uncertainty of each
   --  coefficient. Formula: for the matrix A of the transform, std_out (k)
   --  = sqrt (sum over j of (A (k, j) std_dev (j))**2); a Fourier
   --  transform of the weighted variances at twice the frequency gives
   --  the sum. Units: those of X. Errors (Err): Length or Invalid_Input
   --  "std_dev" (N items or one; finite, not negative); Length "std_out"
   --  when Std_Out'Length /= X'Length; then those of Real_Transform.
   --  Outputs are then unchanged. Output has the bits of Real_Transform.
   procedure Real_Transform_U
     (X       : F.Real_Array;
      Std_Dev : F.Real_Array;
      Kind    : Real_Kind;
      Nrm     : Norm;
      Output  : in out F.Real_Array;
      Std_Out : in out F.Real_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error);

end Ricemath_Spectral_Core.Generic_Cosine;
