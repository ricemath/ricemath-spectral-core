with Ada.Numerics;

package body Ricemath_Spectral_Core.Generic_Trig is

   subtype Wide is Long_Long_Integer;

   Pi_64 : constant Long_Float := Ada.Numerics.Pi;

   Ok_Value : constant Error := (Kind => Ok);

   function Length_Error
     (Name : String; Expected, Found : Natural) return Error
   is (Kind        => Length,
       Length_Name => To_Text (Name),
       Expected    => Expected,
       Found       => Found);

   function Invalid (Name, Reason : String) return Error
   is (Kind   => Invalid_Input,
       Name   => To_Text (Name),
       Reason => To_Text (Reason));

   procedure Check_Exact
     (Name : String; Expected, Found : Natural; Err : in out Error);
   procedure Check_Exact
     (Name : String; Expected, Found : Natural; Err : in out Error) is
   begin
      if Err.Kind = Ok and then Expected /= Found then
         Err := Length_Error (Name, Expected, Found);
      end if;
   end Check_Exact;

   procedure Check_Finite
     (Name : String; X : F.Real_Array; Err : in out Error);
   procedure Check_Finite (Name : String; X : F.Real_Array; Err : in out Error)
   is
   begin
      if Err.Kind /= Ok then
         return;
      end if;
      for V of X loop
         if not Fl.Is_Finite (V) then
            Err := Invalid (Name, "must be finite");
            return;
         end if;
      end loop;
   end Check_Finite;

   procedure Check_Std_Dev
     (Values : F.Real_Array; N : Natural; Err : in out Error);
   procedure Check_Std_Dev
     (Values : F.Real_Array; N : Natural; Err : in out Error) is
   begin
      if Err.Kind /= Ok then
         return;
      end if;
      if Values'Length /= N and then Values'Length /= 1 then
         Err := Length_Error ("std_dev", N, Values'Length);
         return;
      end if;
      for S of Values loop
         if not (Fl.Is_Finite (S) and then S >= 0.0) then
            Err := Invalid ("std_dev", "must be finite and not negative");
            return;
         end if;
      end loop;
   end Check_Std_Dev;

   procedure Check_Trig
     (X : F.Real_Array; Out_Len : Natural; Err : in out Error);
   procedure Check_Trig
     (X : F.Real_Array; Out_Len : Natural; Err : in out Error) is
   begin
      if X'Length = 0 then
         Err := Length_Error ("x", 1, 0);
         return;
      end if;
      Check_Exact ("out", X'Length, Out_Len, Err);
      Check_Finite ("x", X, Err);
   end Check_Trig;

   --  The scale of one direction for the Hartley and Walsh transforms.
   function Scale (N : Natural; Nrm : Norm; Inverse : Boolean) return Real;
   function Scale (N : Natural; Nrm : Norm; Inverse : Boolean) return Real is
   begin
      case Nrm is
         when Ortho    =>
            return 1.0 / Fl.Sqrt (Real (Wide (N)));

         when Backward =>
            return (if Inverse then 1.0 / Real (Wide (N)) else 1.0);

         when Forward  =>
            return (if Inverse then 1.0 else 1.0 / Real (Wide (N)));
      end case;
   end Scale;

   procedure Hartley_Core
     (X       : F.Real_Array;
      Std_Dev : F.Real_Array;
      Use_Sd  : Boolean;
      Nrm     : Norm;
      Inverse : Boolean;
      Output  : in out F.Real_Array);
   procedure Hartley_Core
     (X       : F.Real_Array;
      Std_Dev : F.Real_Array;
      Use_Sd  : Boolean;
      Nrm     : Norm;
      Inverse : Boolean;
      Output  : in out F.Real_Array)
   is
      N  : constant Natural := X'Length;
      Sc : constant Real := Scale (N, Nrm, Inverse);
   begin
      for K in 0 .. N - 1 loop
         declare
            Sum, Var, S, C, T, Dv : Real := 0.0;
         begin
            for J in 0 .. N - 1 loop
               T :=
                 Fl.From_F64 (Pi_64)
                 * Real (2 * (Wide (J) * Wide (K) mod Wide (N)))
                 / Real (Wide (N));
               Fl.Sin_Cos (T, S, C);
               Sum := Sum + X (X'First + J) * (C + S);
               if Use_Sd then
                  Dv :=
                    (if J < Std_Dev'Length
                     then Std_Dev (Std_Dev'First + J)
                     else Std_Dev (Std_Dev'First))
                    * (C + S);
                  Var := Var + Dv * Dv;
               end if;
            end loop;
            Output (Output'First + K) :=
              (if Use_Sd then Fl.Sqrt (Var) else Sum) * Sc;
         end;
      end loop;
   end Hartley_Core;

   procedure Hartley
     (X      : F.Real_Array;
      Nrm    : Norm;
      Output : in out F.Real_Array;
      Err    : out Error) is
   begin
      Err := Ok_Value;
      Check_Trig (X, Output'Length, Err);
      if Err.Kind = Ok then
         Hartley_Core (X, X, False, Nrm, False, Output);
      end if;
   end Hartley;

   procedure Inverse_Hartley
     (X      : F.Real_Array;
      Nrm    : Norm;
      Output : in out F.Real_Array;
      Err    : out Error) is
   begin
      Err := Ok_Value;
      Check_Trig (X, Output'Length, Err);
      if Err.Kind = Ok then
         Hartley_Core (X, X, False, Nrm, True, Output);
      end if;
   end Inverse_Hartley;

   procedure Hartley_U
     (X       : F.Real_Array;
      Std_Dev : F.Real_Array;
      Nrm     : Norm;
      Output  : in out F.Real_Array;
      Std_Out : in out F.Real_Array;
      Err     : out Error) is
   begin
      Err := Ok_Value;
      Check_Std_Dev (Std_Dev, X'Length, Err);
      Check_Exact ("std_out", X'Length, Std_Out'Length, Err);
      if Err.Kind = Ok then
         Check_Trig (X, Output'Length, Err);
      end if;
      if Err.Kind = Ok then
         Hartley_Core (X, X, False, Nrm, False, Output);
         Hartley_Core (X, Std_Dev, True, Nrm, False, Std_Out);
      end if;
   end Hartley_U;

   --  pi r / (2 m) for r = u v mod 4 m.
   procedure Angle (U, V, M : Natural; Result : out Real; Err : in out Error);
   procedure Angle (U, V, M : Natural; Result : out Real; Err : in out Error)
   is
   begin
      Result := 0.0;
      if Err.Kind /= Ok then
         return;
      end if;
      if U > 0 and then Wide (V) > Wide'Last / Wide (U) then
         Err := (Kind => Overflow, Function_Name => To_Text ("trig"));
         return;
      end if;
      Result :=
        Fl.From_F64 (Pi_64)
        * Real (Wide (U) * Wide (V) mod (4 * Wide (M)))
        / Real (2 * Wide (M));
   end Angle;

   procedure Check_Mdct
     (N2      : Natural;
      Window  : F.Real_Array;
      X       : F.Real_Array;
      Out_Len : Natural;
      Out_Req : Natural;
      Err     : in out Error);
   procedure Check_Mdct
     (N2      : Natural;
      Window  : F.Real_Array;
      X       : F.Real_Array;
      Out_Len : Natural;
      Out_Req : Natural;
      Err     : in out Error) is
   begin
      if N2 = 0 or else N2 mod 2 /= 0 then
         Err := Invalid ("x", "length must be even and not zero");
         return;
      end if;
      Check_Exact ("window", N2, Window'Length, Err);
      Check_Exact ("out", Out_Req, Out_Len, Err);
      Check_Finite ("x", X, Err);
      Check_Finite ("window", Window, Err);
   end Check_Mdct;

   procedure Mdct
     (X      : F.Real_Array;
      Window : F.Real_Array;
      Output : in out F.Real_Array;
      Err    : out Error)
   is
      N : constant Natural := X'Length / 2;
   begin
      Err := Ok_Value;
      Check_Mdct (X'Length, Window, X, Output'Length, N, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      declare
         Result : F.Real_Array (1 .. N);
         Sum, T : Real;
      begin
         for K in 0 .. N - 1 loop
            Sum := 0.0;
            for I in 0 .. 2 * N - 1 loop
               Angle (2 * I + 1 + N, 2 * K + 1, 2 * N, T, Err);
               if Err.Kind /= Ok then
                  return;
               end if;
               Sum :=
                 Sum
                 + X (X'First + I) * Window (Window'First + I) * Fl.Cos (T);
            end loop;
            Result (K + 1) := Sum;
         end loop;
         Output := Result;
      end;
   end Mdct;

   procedure Imdct
     (X      : F.Real_Array;
      Window : F.Real_Array;
      Output : in out F.Real_Array;
      Err    : out Error)
   is
      N : constant Natural := X'Length;
   begin
      Err := Ok_Value;
      Check_Mdct (2 * N, Window, X, Output'Length, 2 * N, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      declare
         Scl    : constant Real := Fl.From_F64 (2.0) / Real (Wide (N));
         Result : F.Real_Array (1 .. 2 * N);
         Sum, T : Real;
      begin
         for I in 0 .. 2 * N - 1 loop
            Sum := 0.0;
            for K in 0 .. N - 1 loop
               Angle (2 * I + 1 + N, 2 * K + 1, 2 * N, T, Err);
               if Err.Kind /= Ok then
                  return;
               end if;
               Sum := Sum + X (X'First + K) * Fl.Cos (T);
            end loop;
            Result (I + 1) := Sum * Window (Window'First + I) * Scl;
         end loop;
         Output := Result;
      end;
   end Imdct;

   --  The row of the Walsh matrix in natural order for output position S.
   function Row
     (S : Natural; Bits : Natural; Inverse : Boolean) return Natural;
   function Row
     (S : Natural; Bits : Natural; Inverse : Boolean) return Natural
   is
      function Rev (V : Natural) return Natural;
      function Rev (V : Natural) return Natural is
         R : Natural := 0;
         T : Natural := V;
      begin
         for B in 1 .. Bits loop
            R := R * 2 + T mod 2;
            T := T / 2;
         end loop;
         return R;
      end Rev;
   begin
      if Inverse then
         declare
            G  : Natural := Rev (S);
            Sh : Natural := G / 2;
         begin
            while Sh /= 0 loop
               --  G := G xor Sh, bit by bit
               declare
                  A : Natural := G;
                  B : Natural := Sh;
                  R : Natural := 0;
                  P : Natural := 1;
               begin
                  while A /= 0 or else B /= 0 loop
                     if (A mod 2) /= (B mod 2) then
                        R := R + P;
                     end if;
                     A := A / 2;
                     B := B / 2;
                     P := P * 2;
                  end loop;
                  G := R;
               end;
               Sh := Sh / 2;
            end loop;
            return G;
         end;
      else
         declare
            A : Natural := S;
            B : Natural := S / 2;
            R : Natural := 0;
            P : Natural := 1;
         begin
            while A /= 0 or else B /= 0 loop
               if (A mod 2) /= (B mod 2) then
                  R := R + P;
               end if;
               A := A / 2;
               B := B / 2;
               P := P * 2;
            end loop;
            return Rev (R);
         end;
      end if;
   end Row;

   --  Gathers Out (s) := Out (Row (s)) with a copy.
   procedure Permute
     (Data : in out F.Real_Array; Bits : Natural; Inverse : Boolean);
   procedure Permute
     (Data : in out F.Real_Array; Bits : Natural; Inverse : Boolean)
   is
      Copy : constant F.Real_Array := Data;
   begin
      for S in 0 .. Data'Length - 1 loop
         Data (Data'First + S) :=
           Copy (Copy'First + Row (S, Bits, Inverse));
      end loop;
   end Permute;

   procedure Wht_Run
     (X       : F.Real_Array;
      Order   : Walsh_Order;
      Nrm     : Norm;
      Inverse : Boolean;
      Output  : in out F.Real_Array;
      Err     : out Error);
   procedure Wht_Run
     (X       : F.Real_Array;
      Order   : Walsh_Order;
      Nrm     : Norm;
      Inverse : Boolean;
      Output  : in out F.Real_Array;
      Err     : out Error)
   is
      N : constant Natural := X'Length;
   begin
      Err := Ok_Value;
      Check_Trig (X, Output'Length, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      declare
         Bits : Natural := 0;
         P    : Natural := 1;
      begin
         while P < N loop
            P := P * 2;
            Bits := Bits + 1;
         end loop;
         if P /= N then
            Err := Invalid ("x", "length must be a power of two");
            return;
         end if;
         declare
            Work : F.Real_Array (1 .. N) := X;
            H    : Natural := 1;
            Sc   : constant Real := Scale (N, Nrm, Inverse);
         begin
            if Order = Sequency and then Inverse then
               Permute (Work, Bits, True);
            end if;
            while H < N loop
               for Start in 0 .. N / (2 * H) - 1 loop
                  for J in 0 .. H - 1 loop
                     declare
                        Lo : constant Positive := Start * 2 * H + J + 1;
                        Hi : constant Positive := Lo + H;
                        A  : constant Real := Work (Lo);
                        B  : constant Real := Work (Hi);
                     begin
                        Work (Lo) := A + B;
                        Work (Hi) := A - B;
                     end;
                  end loop;
               end loop;
               H := H * 2;
            end loop;
            if Order = Sequency and then not Inverse then
               Permute (Work, Bits, False);
            end if;
            for I in Work'Range loop
               Output (Output'First + I - 1) := Work (I) * Sc;
            end loop;
         end;
      end;
   end Wht_Run;

   procedure Walsh_Hadamard
     (X      : F.Real_Array;
      Order  : Walsh_Order;
      Nrm    : Norm;
      Output : in out F.Real_Array;
      Err    : out Error) is
   begin
      Wht_Run (X, Order, Nrm, False, Output, Err);
   end Walsh_Hadamard;

   procedure Inverse_Walsh_Hadamard
     (X      : F.Real_Array;
      Order  : Walsh_Order;
      Nrm    : Norm;
      Output : in out F.Real_Array;
      Err    : out Error) is
   begin
      Wht_Run (X, Order, Nrm, True, Output, Err);
   end Inverse_Walsh_Hadamard;

end Ricemath_Spectral_Core.Generic_Trig;
