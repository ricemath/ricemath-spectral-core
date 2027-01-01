with Ada.Strings.Unbounded;
with AUnit.Assertions;       use AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Fixture_Reader;         use Fixture_Reader;
with Replay;
with Ricemath_Spectral_Core; use Ricemath_Spectral_Core;
with Ricemath_Spectral_Core.Generic_Dft;
with Ricemath_Spectral_Core.Generic_Float;
with Ricemath_Spectral_Core.Generic_Types;
with Ricemath_Spectral_Core.Generic_Uncertainty;

package body Spectral_Suite is

   Fixture_Path : constant String := "tests/fixtures/values.tsv";

   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;

   function Dir_Of (Name : String) return Direction
   is (if Name = "forward" then Forward else Inverse);

   function Norm_Of (Name : String) return Norm
   is (if Name = "backward"
       then Backward
       elsif Name = "ortho"
       then Ortho
       else Norm'(Forward));

   generic
      type Real is digits <>;
      Label : String;
      Polar_Factor : Long_Float;  --  the relative bound of the polar replay
   package Tests is
      procedure Test_Dft_Replay (T : in out Fixture);
      procedure Test_Dft_U_Replay (T : in out Fixture);
      procedure Test_Polar_Replay (T : in out Fixture);
      procedure Test_Input_Rules (T : in out Fixture);
      procedure Test_Polar_Errors (T : in out Fixture);
      procedure Test_Examples (T : in out Fixture);
   end Tests;

   package body Tests is

      package Ty is new Ricemath_Spectral_Core.Generic_Types (Real);
      package Fl is new Ricemath_Spectral_Core.Generic_Float (Real);
      package D is new Ricemath_Spectral_Core.Generic_Dft (Real, Ty, Fl);
      package U is new
        Ricemath_Spectral_Core.Generic_Uncertainty (Real, Ty, Fl);
      package R is new Replay (Real);

      use type D.Complex_Array;
      use type Ty.Complex_Variance;

      One : constant Ty.Complex := (Re => 1.0, Im => 0.0);

      function Complexes (Text : String) return D.Complex_Array is
         V : constant Float_Array := Floats (Text, ',');
         C : D.Complex_Array (1 .. V'Length / 2);
      begin
         for I in C'Range loop
            C (I) :=
              (Re => Fl.From_F64 (V (V'First + 2 * (I - 1))),
               Im => Fl.From_F64 (V (V'First + 2 * (I - 1) + 1)));
         end loop;
         return C;
      end Complexes;

      function Flat (A : D.Complex_Array) return Float_Array is
         F : Float_Array (1 .. 2 * A'Length);
      begin
         for I in A'Range loop
            F (2 * (I - A'First) + 1) := Fl.To_F64 (A (I).Re);
            F (2 * (I - A'First) + 2) := Fl.To_F64 (A (I).Im);
         end loop;
         return F;
      end Flat;

      function Rows
        (Table : Fixture_Reader.Table; Name : String) return Natural
      is
         Count : Natural := 0;
      begin
         for I in 1 .. Natural (Table.Rows.Length) loop
            if Field (Table, I, "function") = Name then
               Count := Count + 1;
            end if;
         end loop;
         return Count;
      end Rows;

      procedure Test_Dft_Replay (T : in out Fixture) is
         pragma Unreferenced (T);
         Tab   : constant Fixture_Reader.Table := Read (Fixture_Path);
         Count : constant Natural := Rows (Tab, "dft");
         Seen  : Natural := 0;
      begin
         Assert (Count > 0, Label & ": dft rows exist");
         for I in 1 .. Natural (Tab.Rows.Length) loop
            if Field (Tab, I, "function") = "dft" then
               declare
                  Args   : constant Field_Vectors.Vector :=
                    Split (Field (Tab, I, "args"), ';');
                  X      : constant D.Complex_Array :=
                    Complexes (Ada.Strings.Unbounded.To_String (Args (3)));
                  Result : D.Complex_Array (X'Range);
                  Err    : Error;
                  Note   : constant String := Label & " dft row" & I'Image;
               begin
                  D.Dft_Direct
                    (X,
                     Dir_Of (Ada.Strings.Unbounded.To_String (Args (1))),
                     Norm_Of (Ada.Strings.Unbounded.To_String (Args (2))),
                     Result,
                     Err);
                  if Field (Tab, I, "error") /= "" then
                     Assert (Err.Kind /= Ok, Note & ": error expected");
                  else
                     Assert (Err.Kind = Ok, Note & ": " & Message (Err));
                     Assert
                       (R.Compare
                          (Flat (Result),
                           Floats (Field (Tab, I, "value"), ','),
                           R.Scale_Limit
                             (8.0, To_Float (Field (Tab, I, "scale"))))
                        = "",
                        Note & ": outside the limit");
                  end if;
                  Seen := Seen + 1;
               end;
            end if;
         end loop;
         Assert (Seen = Count, Label & ": all dft rows run");
      end Test_Dft_Replay;

      procedure Test_Dft_U_Replay (T : in out Fixture) is
         pragma Unreferenced (T);
         Tab   : constant Fixture_Reader.Table := Read (Fixture_Path);
         Count : constant Natural := Rows (Tab, "dft_u");
      begin
         Assert (Count > 0, Label & ": dft_u rows exist");
         for I in 1 .. Natural (Tab.Rows.Length) loop
            if Field (Tab, I, "function") = "dft_u" then
               declare
                  Args   : constant Field_Vectors.Vector :=
                    Split (Field (Tab, I, "args"), ';');
                  Sd     : constant D.Complex_Array :=
                    Complexes (Ada.Strings.Unbounded.To_String (Args (2)));
                  N      : constant Natural := Sd'Length;
                  X      : constant D.Complex_Array (1 .. N) :=
                    [others => One];
                  Result : D.Complex_Array (1 .. N);
                  Plain  : D.Complex_Array (1 .. N);
                  Var    : D.Variance_Array (1 .. N);
                  Way    : constant Direction :=
                    Dir_Of (Ada.Strings.Unbounded.To_String (Args (1)));
                  Err    : Error;
                  Got    : Float_Array (1 .. 3 * N);
                  Nr     : constant Real := Fl.From_F64 (Long_Float (N));
                  Note   : constant String := Label & " dft_u row" & I'Image;
               begin
                  D.Dft_Direct_U (X, Sd, Way, Backward, Result, Var, Err);
                  Assert (Err.Kind = Ok, Note & ": " & Message (Err));
                  for K in 1 .. N loop
                     declare
                        V : Ty.Complex_Variance := Var (K);
                     begin
                        if Way = Inverse then
                           --  The rows have no factor; the inverse has 1 / n,
                           --  so its square goes back out.
                           V.Re := V.Re * Nr * Nr;
                           V.Im := V.Im * Nr * Nr;
                           V.Covariance := V.Covariance * Nr * Nr;
                        end if;
                        Got (3 * K - 2) := Fl.To_F64 (V.Re);
                        Got (3 * K - 1) := Fl.To_F64 (V.Im);
                        Got (3 * K) := Fl.To_F64 (V.Covariance);
                     end;
                  end loop;
                  Assert
                    (R.Compare
                       (Got,
                        Floats (Field (Tab, I, "value"), ','),
                        R.Scale_Limit
                          (16.0, To_Float (Field (Tab, I, "scale"))))
                     = "",
                     Note & ": outside the limit");
                  D.Dft_Direct (X, Way, Backward, Plain, Err);
                  Assert (Result = Plain, Note & ": out equals dft_direct");
               end;
            end if;
         end loop;
      end Test_Dft_U_Replay;

      procedure Test_Polar_Replay (T : in out Fixture) is
         pragma Unreferenced (T);
         Tab   : constant Fixture_Reader.Table := Read (Fixture_Path);
         Count : constant Natural := Rows (Tab, "polar");
      begin
         Assert (Count = 12, Label & ": 12 polar rows");
         for I in 1 .. Natural (Tab.Rows.Length) loop
            if Field (Tab, I, "function") = "polar" then
               declare
                  V    : constant Float_Array :=
                    Floats (Field (Tab, I, "args"), ';');
                  E    : constant Float_Array :=
                    Floats (Field (Tab, I, "value"), ',');
                  P    : Ty.Polar;
                  Err  : Error;
                  Note : constant String := Label & " polar row" & I'Image;
               begin
                  U.Polar
                    ((Re => Fl.From_F64 (V (1)), Im => Fl.From_F64 (V (2))),
                     (Re         => Fl.From_F64 (V (3)),
                      Im         => Fl.From_F64 (V (4)),
                      Covariance => Fl.From_F64 (V (5))),
                     P,
                     Err);
                  Assert (Err.Kind = Ok, Note & ": " & Message (Err));
                  declare
                     G : constant Float_Array :=
                       [Fl.To_F64 (P.Amplitude),
                        Fl.To_F64 (P.Amplitude_Std_Dev),
                        Fl.To_F64 (P.Phase),
                        Fl.To_F64 (P.Phase_Std_Dev)];
                  begin
                     for K in G'Range loop
                        Assert
                          (R.Close
                             (G (K), E (K), R.Rel_Limit (Polar_Factor, E (K))),
                           Note & ": value" & K'Image);
                     end loop;
                  end;
               end;
            end if;
         end loop;
      end Test_Polar_Replay;

      procedure Test_Input_Rules (T : in out Fixture) is
         pragma Unreferenced (T);
         Two  : constant D.Complex_Array (1 .. 2) := [others => One];
         Out2 : D.Complex_Array (1 .. 2);
         Var2 : D.Variance_Array (1 .. 2);
         None : D.Complex_Array (1 .. 0);
         Nan  : constant Real := Fl.Not_A_Number;
         Err  : Error;
      begin
         D.Dft_Direct (None, Forward, Backward, Out2 (1 .. 0), Err);
         Assert (Err.Kind = Length, "empty x");
         D.Dft_Direct (Two, Forward, Backward, Out2 (1 .. 1), Err);
         Assert (Err.Kind = Length, "short out");
         Assert (Message (Err) = "out: length 1, expected 2", "out text");
         D.Dft_Direct
           (D.Complex_Array'(1 .. 2 => (Re => Nan, Im => 0.0)),
            Forward,
            Backward,
            Out2,
            Err);
         Assert (Err.Kind = Invalid_Input, "nan x");
         declare
            Bad : constant array (1 .. 3) of Real := [-1.0, Nan, Fl.Infinity];
         begin
            for S of Bad loop
               D.Dft_Direct_U
                 (Two,
                  [1 => (Re => 0.0, Im => S)],
                  Forward,
                  Backward,
                  Out2,
                  Var2,
                  Err);
               Assert
                 (Err.Kind = Invalid_Input
                  and then Image (Err.Name) = "std_dev",
                  "bad std_dev");
            end loop;
         end;
         declare
            Long3 : constant D.Complex_Array (1 .. 3) :=
              [others => (Re => 0.0, Im => 0.0)];
         begin
            D.Dft_Direct_U (Two, Long3, Forward, Backward, Out2, Var2, Err);
            Assert
              (Err.Kind = Length and then Image (Err.Length_Name) = "std_dev",
               "long std_dev");
            D.Dft_Direct_U
              (Two, Long3 (1 .. 1), Forward, Backward, Out2, Var2, Err);
            Assert (Err.Kind = Ok, "one std_dev for all");
            Assert
              (Var2 (1) = Ty.Variance_Zero
               and then Var2 (2) = Ty.Variance_Zero,
               "zero variance");
         end;
         D.Dft_Direct_U
           (Two, [1 => One], Forward, Backward, Out2, Var2 (1 .. 1), Err);
         Assert
           (Err.Kind = Length and then Image (Err.Length_Name) = "variance",
            "short variance");
      end Test_Input_Rules;

      procedure Test_Polar_Errors (T : in out Fixture) is
         pragma Unreferenced (T);
         One_V : constant Ty.Complex_Variance :=
           (Re => 1.0, Im => 1.0, Covariance => 0.0);
         P     : Ty.Polar;
         Err   : Error;
      begin
         U.Polar ((Re => 0.5, Im => 0.5), One_V, P, Err);
         Assert (Err.Kind = Invalid_Input, "zero within uncertainty");
         Assert
           (Message (Err) = "value: is zero within its uncertainty",
            "zero text");
         U.Polar (Ty.Complex_Zero, Ty.Variance_Zero, P, Err);
         Assert (Err.Kind = Invalid_Input, "zero value");
         U.Polar ((Re => Fl.Not_A_Number, Im => 0.0), One_V, P, Err);
         Assert (Err.Kind = Invalid_Input, "nan value");
         Assert (Image (Err.Name) = "value", "nan name");
         U.Polar
           ((Re => 5.0, Im => 0.0),
            (Re => -1.0, Im => 1.0, Covariance => 0.0),
            P,
            Err);
         Assert (Err.Kind = Invalid_Input, "negative variance");
         Assert (Image (Err.Name) = "variance", "variance name");
      end Test_Polar_Errors;

      procedure Test_Examples (T : in out Fixture) is
         pragma Unreferenced (T);
         Var : constant Ty.Complex_Variance :=
           (Re => 0.01, Im => 0.01, Covariance => 0.0);
         P   : Ty.Polar;
         Err : Error;
         X   : constant D.Complex_Array (1 .. 2) :=
           [(Re => 1.0, Im => 0.0), (Re => 2.0, Im => 0.0)];
         Sd  : constant D.Complex_Array (1 .. 2) :=
           [(Re => 3.0, Im => 0.0), (Re => 4.0, Im => 0.0)];
         O   : D.Complex_Array (1 .. 2);
         V   : D.Variance_Array (1 .. 2);
      begin
         U.Polar ((Re => 3.0, Im => 4.0), Var, P, Err);
         Assert (Err.Kind = Ok, "polar example");
         Assert (abs (P.Amplitude - 5.0) < 1.0E-5, "amplitude 5");
         Assert (abs (P.Amplitude_Std_Dev - 0.1) < 1.0E-5, "std dev 0.1");
         U.Polar ((Re => 0.01, Im => 0.0), Var, P, Err);
         Assert (Err.Kind /= Ok, "polar example error");
         D.Dft_Direct (X, Forward, Backward, O, Err);
         Assert (Err.Kind = Ok and then O (1).Re = 3.0, "dft example");
         D.Dft_Direct_U (X, Sd, Forward, Backward, O, V, Err);
         Assert (Err.Kind = Ok and then V (1).Re = 25.0, "dft_u example");
      end Test_Examples;

   end Tests;

   package F32 is new Tests (Float, "f32", 32.0 * Long_Float (Float'Epsilon));
   package F64 is new Tests (Long_Float, "f64", 1.0E-14);

   package Caller is new AUnit.Test_Caller (Fixture);

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test
        (Caller.Create ("f64 dft replay", F64.Test_Dft_Replay'Access));
      S.Add_Test
        (Caller.Create ("f64 dft_u replay", F64.Test_Dft_U_Replay'Access));
      S.Add_Test
        (Caller.Create ("f64 polar replay", F64.Test_Polar_Replay'Access));
      S.Add_Test
        (Caller.Create ("f64 input rules", F64.Test_Input_Rules'Access));
      S.Add_Test
        (Caller.Create ("f64 polar errors", F64.Test_Polar_Errors'Access));
      S.Add_Test (Caller.Create ("f64 examples", F64.Test_Examples'Access));
      S.Add_Test
        (Caller.Create ("f32 dft replay", F32.Test_Dft_Replay'Access));
      S.Add_Test
        (Caller.Create ("f32 dft_u replay", F32.Test_Dft_U_Replay'Access));
      S.Add_Test
        (Caller.Create ("f32 polar replay", F32.Test_Polar_Replay'Access));
      S.Add_Test
        (Caller.Create ("f32 input rules", F32.Test_Input_Rules'Access));
      S.Add_Test
        (Caller.Create ("f32 polar errors", F32.Test_Polar_Errors'Access));
      S.Add_Test (Caller.Create ("f32 examples", F32.Test_Examples'Access));
      return S;
   end Suite;

end Spectral_Suite;
