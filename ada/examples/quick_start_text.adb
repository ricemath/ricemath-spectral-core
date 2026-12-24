with Ada.Characters.Latin_1;
with Ada.Long_Float_Text_IO;
with Ricemath_Spectral_Core;         use Ricemath_Spectral_Core;
with Ricemath_Spectral_Core.Generic_Dft;
with Ricemath_Spectral_Core.Generic_Float;
with Ricemath_Spectral_Core.Generic_Fourier;
with Ricemath_Spectral_Core.Generic_Kernel;
with Ricemath_Spectral_Core.Generic_Types;

package body Quick_Start_Text is

   package Ty is new Ricemath_Spectral_Core.Generic_Types (Long_Float);
   package Fl is new Ricemath_Spectral_Core.Generic_Float (Long_Float);
   package D is new Ricemath_Spectral_Core.Generic_Dft (Long_Float, Ty, Fl);
   package K is new
     Ricemath_Spectral_Core.Generic_Kernel (Long_Float, Ty, Fl, D);
   package F is new
     Ricemath_Spectral_Core.Generic_Fourier (Long_Float, Ty, Fl, D, K);

   function Fmt (X : Long_Float) return String is
      Buffer : String (1 .. 12);
   begin
      if abs X < 0.005 then
         return "0.00";
      end if;
      Ada.Long_Float_Text_IO.Put (Buffer, X, Aft => 2, Exp => 0);
      for I in Buffer'Range loop
         if Buffer (I) /= ' ' then
            return Buffer (I .. Buffer'Last);
         end if;
      end loop;
      return Buffer;
   end Fmt;

   function Run return String is
      LF      : constant Character := Ada.Characters.Latin_1.LF;
      X       : constant D.Complex_Array (1 .. 4) :=
        [Ty.To_Complex (1.0, 0.0),
         Ty.To_Complex (2.0, 0.0),
         Ty.To_Complex (3.0, 0.0),
         Ty.To_Complex (4.0, 0.0)];
      Output  : D.Complex_Array (1 .. 4);
      Short   : D.Complex_Array (1 .. 3);
      Scratch : D.Complex_Array (1 .. F.Fft_Scratch_Len (4));
      Err     : Error;
      Result  : String (1 .. 400);
      Last    : Natural := 0;

      procedure Add (S : String) is
      begin
         Result (Last + 1 .. Last + S'Length) := S;
         Last := Last + S'Length;
      end Add;
   begin
      F.Fft (X, Forward, Backward, Output, Scratch, Err);
      Add ("fft status: " & Status_Kind'Image (Err.Kind) & LF);
      for Item of Output loop
         Add (Fmt (Item.Re) & " " & Fmt (Item.Im) & LF);
      end loop;
      F.Fft (X, Forward, Backward, Short, Scratch, Err);
      Add ("bad call: " & Message (Err) & LF);
      return Result (1 .. Last);
   end Run;

end Quick_Start_Text;
