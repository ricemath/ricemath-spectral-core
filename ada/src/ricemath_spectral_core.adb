package body Ricemath_Spectral_Core
  with SPARK_Mode => On
is

   function To_Text (S : String) return Text is
      Result : Text;
   begin
      Result.Length := S'Length;
      Result.Data (1 .. S'Length) := S;
      return Result;
   end To_Text;

   function Image (T : Text) return String is
   begin
      return T.Data (1 .. T.Length);
   end Image;

   function Number (N : Natural) return String
   with Post => Number'Result'Length in 1 .. 10;

   function Number (N : Natural) return String is
      Digits_Text : String (1 .. 10) := [others => '0'];
      Pos         : Positive := 10;
      V           : Natural := N;
   begin
      for Step in 1 .. 10 loop
         pragma Loop_Invariant (Pos = 11 - Step);
         Digits_Text (Pos) := Character'Val (48 + V mod 10);
         V := V / 10;
         exit when V = 0 or else Pos = 1;
         Pos := Pos - 1;
      end loop;
      return Digits_Text (Pos .. 10);
   end Number;

   function Message (E : Error) return String with SPARK_Mode => Off is
   begin
      case E.Kind is
         when Ok            =>
            return "";

         when Invalid_Input =>
            return Image (E.Name) & ": " & Image (E.Reason);

         when Length        =>
            return
              Image (E.Length_Name)
              & ": length "
              & Number (E.Found)
              & ", expected "
              & Number (E.Expected);

         when Overflow      =>
            return Image (E.Function_Name) & ": the value does not fit";

         when Write         =>
            return "the writer reported an error";
      end case;
   end Message;

end Ricemath_Spectral_Core;
