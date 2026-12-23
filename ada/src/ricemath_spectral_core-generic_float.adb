with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Spectral_Core.Generic_Float with
    SPARK_Mode => Off  --  float arithmetic and math functions
is

   package Fns is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Twice (X : Real) return Real
   is (X * 2.0);

   function Epsilon return Real
   is (Real'Epsilon);

   function From_F64 (V : Long_Float) return Real
   is (Real (V));

   function To_F64 (X : Real) return Long_Float
   is (Long_Float (X));

   function Infinity return Real
   is (Twice (Real'Last));

   function Not_A_Number return Real is
      Inf : constant Real := Infinity;
   begin
      return Inf - Inf;
   end Not_A_Number;

   function Is_Nan (X : Real) return Boolean
   is (not (X = X));

   function Is_Finite (X : Real) return Boolean
   is (X = X and then abs X <= Real'Last);

   function Round (X : Real) return Real is
   begin
      if not Is_Finite (X) then
         return X;
      end if;
      return Real'Rounding (X);
   end Round;

   function Sqrt (X : Real) return Real is
   begin
      if Is_Nan (X) or else X < 0.0 then
         return Not_A_Number;
      elsif X = 0.0 or else not Is_Finite (X) then
         return X;
      end if;
      return Fns.Sqrt (X);
   end Sqrt;

   function Cos (X : Real) return Real is
   begin
      if not Is_Finite (X) then
         return Not_A_Number;
      end if;
      return Fns.Cos (X);
   end Cos;

   function Ln (X : Real) return Real is
   begin
      if Is_Nan (X) or else X < 0.0 then
         return Not_A_Number;
      elsif X = 0.0 then
         return -Infinity;
      elsif not Is_Finite (X) then
         return X;
      end if;
      return Fns.Log (X);
   end Ln;

   function Exp (X : Real) return Real is
      Limit : constant Real := Fns.Log (Real'Last);
   begin
      if Is_Nan (X) then
         return X;
      elsif X > Limit then
         return Infinity;
      elsif X < -Limit - 40.0 then
         return 0.0;
      end if;
      return Fns.Exp (X);
   end Exp;

   procedure Sin_Cos (X : Real; S, C : out Real) is
   begin
      if not Is_Finite (X) then
         S := Not_A_Number;
         C := Not_A_Number;
      else
         S := Fns.Sin (X);
         C := Fns.Cos (X);
      end if;
   end Sin_Cos;

   function Atan2 (Y, X : Real) return Real is
      Pi : constant Real := Real (Ada.Numerics.Pi);
   begin
      if Is_Nan (X) or else Is_Nan (Y) then
         return Not_A_Number;
      elsif X = 0.0 and then Y = 0.0 then
         if Real'Copy_Sign (1.0, X) > 0.0 then
            return Y;
         end if;
         return Real'Copy_Sign (Pi, Y);
      end if;
      return Fns.Arctan (Y, X);
   end Atan2;

   function Hypot (X, Y : Real) return Real is
      A : constant Real := abs X;
      B : constant Real := abs Y;
      Big, Small, R : Real;
   begin
      if A = Infinity or else B = Infinity then
         return Infinity;
      elsif Is_Nan (A) or else Is_Nan (B) then
         return Not_A_Number;
      end if;
      Big := Real'Max (A, B);
      Small := Real'Min (A, B);
      if Big = 0.0 then
         return 0.0;
      end if;
      R := Small / Big;
      return Big * Fns.Sqrt (1.0 + R * R);
   end Hypot;

end Ricemath_Spectral_Core.Generic_Float;
