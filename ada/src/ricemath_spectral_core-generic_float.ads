--  The float helpers: the operations of the Rust Float trait that the crate uses.

generic
   type Real is digits <>;
package Ricemath_Spectral_Core.Generic_Float with
    SPARK_Mode => Off  --  float arithmetic and math functions
is

   --  The machine epsilon: 2**(-23) or 2**(-52).
   function Epsilon return Real;

   --  The value nearest to V (ties to even).
   function From_F64 (V : Long_Float) return Real;

   --  The value as Long_Float.
   function To_F64 (X : Real) return Long_Float;

   --  Positive infinity.
   function Infinity return Real;

   --  A quiet NaN.
   function Not_A_Number return Real;

   --  True when X is neither infinite nor NaN.
   function Is_Finite (X : Real) return Boolean;

   --  True when X is NaN.
   function Is_Nan (X : Real) return Boolean;

   --  The nearest integer, a tie away from 0.
   function Round (X : Real) return Real;

   --  The square root; NaN for a negative value.
   function Sqrt (X : Real) return Real;

   --  The cosine of an angle in radians; NaN for an infinite angle.
   function Cos (X : Real) return Real;

   --  The natural logarithm; NaN below 0, minus infinity at 0.
   function Ln (X : Real) return Real;

   --  The exponential function.
   function Exp (X : Real) return Real;

   --  The sine and the cosine.
   procedure Sin_Cos (X : Real; S, C : out Real);

   --  The angle of the point (X, Y).
   function Atan2 (Y, X : Real) return Real;

   --  The square root of X * X + Y * Y, without overflow.
   function Hypot (X, Y : Real) return Real;

end Ricemath_Spectral_Core.Generic_Float;
