--  Spectral transforms with checked inputs; an error is a value.

package Ricemath_Spectral_Core
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.0.0";

   Max_Text : constant := 80;

   type Text is record
      Length : Natural range 0 .. Max_Text := 0;
      Data   : String (1 .. Max_Text) := [others => ' '];
   end record;

   function To_Text (S : String) return Text
   with Pre => S'Length <= Max_Text;

   function Image (T : Text) return String
   with Post => Image'Result'Length = T.Length;

   type Status_Kind is (Ok, Invalid_Input, Length, Overflow, Write);

   type Error (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok =>
            null;

         when Invalid_Input =>
            Name   : Text;
            Reason : Text;

         when Length =>
            Length_Name : Text;
            Expected    : Natural;
            Found       : Natural;

         when Overflow =>
            Function_Name : Text;

         when Write =>
            null;
      end case;
   end record;

   --  The Rust Display text of an error; "" for Ok.
   function Message (E : Error) return String
   with SPARK_Mode => Off;  --  string concatenation has no bound proof

   type Real_Kind is
     (Dct1,
      Dct2,
      Dct3,
      Dct4,
      Dst1,
      Dst2,
      Dst3,
      Dst4,
      Dct5,
      Dct6,
      Dct7,
      Dct8,
      Dst5,
      Dst6,
      Dst7,
      Dst8);

   type Direction is (Forward, Inverse);

   type Norm is (Backward, Ortho, Forward);

   type Walsh_Order is (Natural_Order, Sequency);

   type Axis_Class is (No_Transform, Fourier, Real_Transform);

   type Axis_Kind (Class : Axis_Class := No_Transform) is record
      case Class is
         when No_Transform =>
            null;

         when Fourier =>
            Dir : Direction := Forward;

         when Real_Transform =>
            Kind : Real_Kind := Dct1;
      end case;
   end record;

end Ricemath_Spectral_Core;
