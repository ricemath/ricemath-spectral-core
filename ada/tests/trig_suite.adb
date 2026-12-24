with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
with AUnit.Assertions;       use AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Ricemath_Spectral_Core; use Ricemath_Spectral_Core;
with Ricemath_Spectral_Core.Generic_Dft;
with Ricemath_Spectral_Core.Generic_Float;
with Ricemath_Spectral_Core.Generic_Fourier;
with Ricemath_Spectral_Core.Generic_Kernel;
with Ricemath_Spectral_Core.Generic_Trig;
with Ricemath_Spectral_Core.Generic_Types;

package body Trig_Suite is

   package Lf renames Ada.Numerics.Long_Elementary_Functions;

   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;

   type Norm_List is array (Positive range <>) of Norm;

   All_Norms : constant Norm_List := [Backward, Norm'(Forward), Ortho];

   generic
      type Real is digits <>;
      Label : String;
   package Tests is
      procedure Test_Hartley (T : in out Fixture);
      procedure Test_Walsh (T : in out Fixture);
      procedure Test_Mdct (T : in out Fixture);
      procedure Test_Errors (T : in out Fixture);
   end Tests;

   package body Tests is

      package Ty is new Ricemath_Spectral_Core.Generic_Types (Real);
      package Fl is new Ricemath_Spectral_Core.Generic_Float (Real);
      package D is new Ricemath_Spectral_Core.Generic_Dft (Real, Ty, Fl);
      package K is new Ricemath_Spectral_Core.Generic_Kernel (Real, Ty, Fl, D);
      package F is new
        Ricemath_Spectral_Core.Generic_Fourier (Real, Ty, Fl, D, K);
      package Tr is new
        Ricemath_Spectral_Core.Generic_Trig (Real, Ty, Fl, D, K, F);

      Tol : constant Long_Float := 64.0 * Long_Float (Real'Epsilon);

      function Sig (N : Positive) return F.Real_Array is
         R : F.Real_Array (1 .. N);
      begin
         for I in R'Range loop
            R (I) :=
              Fl.From_F64
                (Lf.Sin (0.7 * Long_Float (I)) + 0.25 * Long_Float (I mod 3));
         end loop;
         return R;
      end Sig;

      procedure Close (A, B : F.Real_Array; Limit : Long_Float; What : String)
      is
      begin
         Assert (A'Length = B'Length, What & ": length");
         for I in 0 .. A'Length - 1 loop
            Assert
              (abs (Fl.To_F64 (A (A'First + I)) - Fl.To_F64 (B (B'First + I)))
               <= Limit * 8.0,
               What & " at" & Natural'Image (I) & " " & Label);
         end loop;
      end Close;

      procedure Test_Hartley (T : in out Fixture) is
         pragma Unreferenced (T);
         N      : constant := 7;
         X      : constant F.Real_Array := Sig (N);
         Y, Z   : F.Real_Array (1 .. N);
         Want   : F.Real_Array (1 .. N);
         O      : F.Real_Array (1 .. N);
         Err    : Error;
         S1, S2 : F.Real_Array (1 .. 2);
         Sd     : constant F.Real_Array := [Fl.From_F64 (0.5)];
      begin
         Tr.Hartley (X, Backward, Y, Err);
         Assert (Err.Kind = Ok, "hartley ok");
         for K in 0 .. N - 1 loop
            declare
               Sum : Long_Float := 0.0;
               A   : Long_Float;
            begin
               for J in 0 .. N - 1 loop
                  A :=
                    2.0
                    * Ada.Numerics.Pi
                    * Long_Float (J * K)
                    / Long_Float (N);
                  Sum :=
                    Sum + Fl.To_F64 (X (J + 1)) * (Lf.Cos (A) + Lf.Sin (A));
               end loop;
               Want (K + 1) := Fl.From_F64 (Sum);
            end;
         end loop;
         Close (Y, Want, Tol, "hartley definition");
         for Nrm of All_Norms loop
            Tr.Hartley (X, Nrm, Y, Err);
            Tr.Inverse_Hartley (Y, Nrm, Z, Err);
            Assert (Err.Kind = Ok, "inverse ok");
            Close (Z, X, Tol, "hartley round trip");
         end loop;
         Tr.Hartley (X, Ortho, O, Err);
         declare
            Ex, Eo : Long_Float := 0.0;
         begin
            for I in 1 .. N loop
               Ex := Ex + Fl.To_F64 (X (I))**2;
               Eo := Eo + Fl.To_F64 (O (I))**2;
            end loop;
            Assert (abs (Ex - Eo) <= 1.0e-4 * Ex, "ortho energy");
         end;
         Tr.Hartley_U
           ([Fl.From_F64 (1.0), Fl.From_F64 (2.0)], Sd, Backward, S1, S2, Err);
         Assert (Err.Kind = Ok, "hartley_u ok");
         --  y (0) = 3, std (0) = 0.5 sqrt 2; y (1) = -1, std (1) = 0.5 sqrt 2.
         Assert (abs (Fl.To_F64 (S1 (1)) - 3.0) <= Tol * 8.0, "u value 0");
         Assert (abs (Fl.To_F64 (S1 (2)) + 1.0) <= Tol * 8.0, "u value 1");
         Assert
           (abs (Fl.To_F64 (S2 (1)) - 0.5 * Lf.Sqrt (2.0)) <= Tol * 8.0,
            "u std 0");
         Assert
           (abs (Fl.To_F64 (S2 (2)) - 0.5 * Lf.Sqrt (2.0)) <= Tol * 8.0,
            "u std 1");
      end Test_Hartley;

      procedure Test_Walsh (T : in out Fixture) is
         pragma Unreferenced (T);
         X   : constant F.Real_Array :=
           [Fl.From_F64 (1.0),
            Fl.From_F64 (2.0),
            Fl.From_F64 (3.0),
            Fl.From_F64 (4.0)];
         Nat : F.Real_Array (1 .. 4);
         Seq : F.Real_Array (1 .. 4);
         Err : Error;
      begin
         Tr.Walsh_Hadamard (X, Natural_Order, Backward, Nat, Err);
         Assert (Err.Kind = Ok, "natural ok");
         Tr.Walsh_Hadamard (X, Sequency, Backward, Seq, Err);
         Close
           (Nat,
            [Fl.From_F64 (10.0),
             Fl.From_F64 (-2.0),
             Fl.From_F64 (-4.0),
             Fl.From_F64 (0.0)],
            Tol,
            "natural rows");
         Close
           (Seq,
            [Fl.From_F64 (10.0),
             Fl.From_F64 (-4.0),
             Fl.From_F64 (0.0),
             Fl.From_F64 (-2.0)],
            Tol,
            "sequency rows");
         for Order in Walsh_Order loop
            for Exp in 0 .. 6 loop
               declare
                  N       : constant Positive := 2**Exp;
                  V       : constant F.Real_Array := Sig (N);
                  Y, Z, O : F.Real_Array (1 .. N);
                  Ex, Eo  : Long_Float := 0.0;
               begin
                  for Nrm of All_Norms loop
                     Tr.Walsh_Hadamard (V, Order, Nrm, Y, Err);
                     Tr.Inverse_Walsh_Hadamard (Y, Order, Nrm, Z, Err);
                     Assert (Err.Kind = Ok, "walsh inverse ok");
                     Close (Z, V, Tol * Long_Float (N), "walsh round trip");
                  end loop;
                  Tr.Walsh_Hadamard (V, Order, Ortho, O, Err);
                  for I in 1 .. N loop
                     Ex := Ex + Fl.To_F64 (V (I))**2;
                     Eo := Eo + Fl.To_F64 (O (I))**2;
                  end loop;
                  Assert (abs (Ex - Eo) <= 1.0e-4 * Ex, "walsh energy");
               end;
            end loop;
         end loop;
      end Test_Walsh;

      procedure Test_Mdct (T : in out Fixture) is
         pragma Unreferenced (T);
         N     : constant := 8;
         Total : constant := 5 * N;
         Sg    : constant F.Real_Array := Sig (Total);
         W     : F.Real_Array (1 .. 2 * N);
         Acc   : F.Real_Array (1 .. Total) := [others => 0.0];
         Err   : Error;
      begin
         for I in W'Range loop
            W (I) :=
              Fl.From_F64
                (Lf.Sin
                   (Ada.Numerics.Pi
                    * (Long_Float (I - 1) + 0.5)
                    / Long_Float (2 * N)));
         end loop;
         for B in 0 .. 3 loop
            declare
               Block : constant F.Real_Array :=
                 Sg (B * N + 1 .. B * N + 2 * N);
               C     : F.Real_Array (1 .. N);
               Y     : F.Real_Array (1 .. 2 * N);
            begin
               Tr.Mdct (Block, W, C, Err);
               Assert (Err.Kind = Ok, "mdct ok");
               if B = 0 then
                  for K in 0 .. N - 1 loop
                     declare
                        Sum : Long_Float := 0.0;
                     begin
                        for I in 0 .. 2 * N - 1 loop
                           Sum :=
                             Sum
                             + Fl.To_F64 (W (I + 1))
                               * Fl.To_F64 (Block (I + 1))
                               * Lf.Cos
                                   (Ada.Numerics.Pi
                                    / Long_Float (N)
                                    * (Long_Float (I)
                                       + 0.5
                                       + Long_Float (N) / 2.0)
                                    * (Long_Float (K) + 0.5));
                        end loop;
                        Assert
                          (abs (Fl.To_F64 (C (K + 1)) - Sum) <= Tol * 16.0,
                           "mdct definition " & Label);
                     end;
                  end loop;
               end if;
               Tr.Imdct (C, W, Y, Err);
               Assert (Err.Kind = Ok, "imdct ok");
               for I in 1 .. 2 * N loop
                  Acc (B * N + I) := Acc (B * N + I) + Y (I);
               end loop;
            end;
         end loop;
         Close
           (Acc (N + 1 .. 4 * N),
            Sg (N + 1 .. 4 * N),
            Tol * 4.0,
            "overlap-add");
      end Test_Mdct;

      procedure Test_Errors (T : in out Fixture) is
         pragma Unreferenced (T);
         Empty : constant F.Real_Array (1 .. 0) := [];
         One   : constant F.Real_Array := [1.0, 1.0, 1.0, 1.0];
         W4    : constant F.Real_Array := [1.0, 1.0, 1.0, 1.0];
         Nan   : constant F.Real_Array := [1.0, Fl.Not_A_Number, 1.0, 1.0];
         O4    : F.Real_Array (1 .. 4) := [others => 7.0];
         O3    : F.Real_Array (1 .. 3) := [others => 7.0];
         O2    : F.Real_Array (1 .. 2) := [others => 7.0];
         O0    : F.Real_Array (1 .. 0);
         Err   : Error;
      begin
         Tr.Hartley (Empty, Backward, O0, Err);
         Assert (Err.Kind = Length, "hartley empty");
         Tr.Hartley (Nan, Backward, O4, Err);
         Assert (Err.Kind = Invalid_Input, "hartley not finite");
         Tr.Hartley (One, Backward, O3, Err);
         Assert (Err.Kind = Length, "hartley out length");
         Tr.Walsh_Hadamard ([1.0, 1.0, 1.0], Natural_Order, Backward, O3, Err);
         Assert
           (Err.Kind = Invalid_Input and then Image (Err.Name) = "x",
            "walsh not a power of two");
         Tr.Walsh_Hadamard (One, Natural_Order, Backward, O2, Err);
         Assert (Err.Kind = Length, "walsh out length");
         Tr.Walsh_Hadamard (Empty, Natural_Order, Backward, O0, Err);
         Assert (Err.Kind = Length, "walsh empty");
         Assert (O4 (1) = 7.0 and then O3 (1) = 7.0, "output unchanged");
         Tr.Mdct ([1.0, 1.0, 1.0], [1.0, 1.0, 1.0], O2, Err);
         Assert (Err.Kind = Invalid_Input, "mdct odd length");
         Tr.Mdct (One, [1.0, 1.0], O2, Err);
         Assert
           (Err.Kind = Length and then Image (Err.Length_Name) = "window",
            "mdct window length");
         Tr.Mdct (One, W4, O3, Err);
         Assert
           (Err.Kind = Length and then Image (Err.Length_Name) = "out",
            "mdct out length");
         Tr.Mdct (Nan, W4, O2, Err);
         Assert (Err.Kind = Invalid_Input, "mdct not finite");
         Tr.Mdct (Empty, Empty, O0, Err);
         Assert (Err.Kind = Invalid_Input, "mdct empty");
         Tr.Imdct ([1.0, 2.0], W4, O3, Err);
         Assert (Err.Kind = Length, "imdct out length");
         Tr.Imdct (Empty, Empty, O0, Err);
         Assert (Err.Kind = Invalid_Input, "imdct empty");
      end Test_Errors;
   end Tests;

   package F64 is new Tests (Long_Float, "f64");
   package F32 is new Tests (Float, "f32");

   package Caller is new AUnit.Test_Caller (Fixture);

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (Caller.Create ("f64 hartley", F64.Test_Hartley'Access));
      S.Add_Test (Caller.Create ("f32 hartley", F32.Test_Hartley'Access));
      S.Add_Test (Caller.Create ("f64 walsh", F64.Test_Walsh'Access));
      S.Add_Test (Caller.Create ("f32 walsh", F32.Test_Walsh'Access));
      S.Add_Test (Caller.Create ("f64 mdct", F64.Test_Mdct'Access));
      S.Add_Test (Caller.Create ("f32 mdct", F32.Test_Mdct'Access));
      S.Add_Test (Caller.Create ("f64 trig errors", F64.Test_Errors'Access));
      S.Add_Test (Caller.Create ("f32 trig errors", F32.Test_Errors'Access));
      return S;
   end Suite;

end Trig_Suite;
