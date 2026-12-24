with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with AUnit.Assertions;       use AUnit.Assertions;
with Ricemath_Spectral_Core; use Ricemath_Spectral_Core;
with Ricemath_Spectral_Core.Generic_Types;
with Cosine_Suite;
with Doc_Suite;
with Fourier_Suite;
with Spectral_Suite;
with Trig_Suite;

package body Core_Suite is

   package F is new Ricemath_Spectral_Core.Generic_Types (Float);
   package L is new Ricemath_Spectral_Core.Generic_Types (Long_Float);

   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;

   procedure Test_Version (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Assert
        (Image (To_Text (Version)) = "0.1.0", "Version equals Cargo.toml");
   end Test_Version;

   procedure Test_Texts (T : in out Fixture) is
      pragma Unreferenced (T);
      Invalid : constant Error :=
        (Kind   => Invalid_Input,
         Name   => To_Text ("n"),
         Reason => To_Text ("must be at least 2"));
      Len     : constant Error :=
        (Kind        => Length,
         Length_Name => To_Text ("x"),
         Expected    => 8,
         Found       => 3);
      Over    : constant Error :=
        (Kind => Overflow, Function_Name => To_Text ("f"));
   begin
      Assert (Message (Invalid) = "n: must be at least 2", "invalid");
      Assert (Message (Len) = "x: length 3, expected 8", "length");
      Assert
        (Message ((Kind => Overflow, Function_Name => To_Text ("f")))
         = "f: the value does not fit",
         "overflow");
      Assert (Message (Over) = "f: the value does not fit", "overflow 2");
      Assert
        (Message ((Kind => Write)) = "the writer reported an error", "write");
   end Test_Texts;

   procedure Test_Constants (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Assert (F.Complex_Zero.Re = 0.0 and F.Complex_Zero.Im = 0.0, "F zero");
      Assert (L.Complex_Zero.Re = 0.0 and L.Complex_Zero.Im = 0.0, "L zero");
      Assert
        (F.Variance_Zero.Re = 0.0
         and F.Variance_Zero.Im = 0.0
         and F.Variance_Zero.Covariance = 0.0,
         "F variance zero");
      Assert
        (L.Variance_Zero.Re = 0.0
         and L.Variance_Zero.Im = 0.0
         and L.Variance_Zero.Covariance = 0.0,
         "L variance zero");
   end Test_Constants;

   package Caller is new AUnit.Test_Caller (Fixture);

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (Caller.Create ("Version", Test_Version'Access));
      S.Add_Test (Caller.Create ("Error texts", Test_Texts'Access));
      S.Add_Test (Caller.Create ("Constants", Test_Constants'Access));
      S.Add_Test (Spectral_Suite.Suite);
      S.Add_Test (Fourier_Suite.Suite);
      S.Add_Test (Trig_Suite.Suite);
      S.Add_Test (Cosine_Suite.Suite);
      S.Add_Test (Doc_Suite.Suite);
      return S;
   end Suite;

end Core_Suite;
