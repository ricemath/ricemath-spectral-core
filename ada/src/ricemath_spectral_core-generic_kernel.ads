--  The steps of the fast transform: radix 2, 3 and 5, and Bluestein's
--  method for other lengths.

with Ricemath_Spectral_Core.Generic_Dft;
with Ricemath_Spectral_Core.Generic_Float;
with Ricemath_Spectral_Core.Generic_Types;

generic
   type Real is digits <>;
   with package Types is new Ricemath_Spectral_Core.Generic_Types (Real);
   with package Fl is new Ricemath_Spectral_Core.Generic_Float (Real);
   with
     package D is new Ricemath_Spectral_Core.Generic_Dft (Real, Types, Fl);
package Ricemath_Spectral_Core.Generic_Kernel with
    SPARK_Mode => Off  --  float arithmetic and access to subprogram
is

   --  Sample I of a source of samples.
   --  The functions below take it as an anonymous access parameter.

   --  e**(-+2 pi i index / n) for index < n, exact at the multiples of a
   --  quarter turn. Units: none. Errors: none.
   function Root (Index, N : Natural; Dir : Direction) return Types.Complex;

   --  True when N has no prime factor above 5 (1 is smooth).
   function Is_Smooth (N : Natural) return Boolean;

   --  The power of two for Bluestein's method of length N: the next power
   --  of two not below 2 N - 1. Fits is False when it is above 2**30.
   procedure Bluestein_Len (N : Natural; M : out Natural; Fits : out Boolean);

   --  Items of work that Bluestein's method needs: 4 M, or Natural'Last.
   function Work_Len (N : Natural) return Natural;

   --  Fills the table with the roots of its length.
   procedure Fill_Roots (Table : in out D.Complex_Array; Dir : Direction);

   --  The transform, not scaled, of N samples of Get (Offset + I * Stride)
   --  into Output (N items), for a smooth N. Table holds the N roots.
   procedure Smooth
     (Get    : not null access function (I : Natural) return Types.Complex;
      N      : Positive;
      Output : in out D.Complex_Array;
      Table  : D.Complex_Array);

   --  The transform of any N by Bluestein's method. Work has 4 M items.
   --  Short is True when Work is too short (Output is then unchanged).
   procedure Bluestein
     (Get    : not null access function (I : Natural) return Types.Complex;
      N      : Positive;
      Dir    : Direction;
      Output : in out D.Complex_Array;
      Work   : in out D.Complex_Array;
      Short  : out Boolean);

end Ricemath_Spectral_Core.Generic_Kernel;
