with Ada.Numerics;

package body Ricemath_Spectral_Core.Generic_Cosine is

   subtype Wide is Long_Long_Integer;

   --  The Rust constants PI and TAU as f64 values.
   Pi_64  : constant Long_Float := Ada.Numerics.Pi;
   Tau_64 : constant Long_Float := Ada.Numerics.Pi * 2.0;

   Ok_Value : constant Error := (Kind => Ok);

   Half : constant Real := Fl.From_F64 (0.5);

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

   function Saturate (V : Wide) return Natural
   is (if V > Wide (Natural'Last) then Natural'Last else Natural (V));

   procedure Check_Exact
     (Name : String; Expected, Found : Natural; Err : in out Error);
   procedure Check_Exact
     (Name : String; Expected, Found : Natural; Err : in out Error) is
   begin
      if Err.Kind = Ok and then Expected /= Found then
         Err := Length_Error (Name, Expected, Found);
      end if;
   end Check_Exact;

   --  The check of a list of real standard uncertainties.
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

   function Is_Extended (Kind : Real_Kind) return Boolean
   is (Kind in Dct5 | Dct6 | Dct7 | Dct8 | Dst5 | Dst6 | Dst7 | Dst8);

   function Is_Sine (Kind : Real_Kind) return Boolean
   is (Kind in Dst1 | Dst2 | Dst3 | Dst4);

   function Denominator (N : Natural; Kind : Real_Kind) return Natural is
   begin
      case Kind is
         when Dct1   =>
            return (if N > 0 then N - 1 else 0);

         when Dst1   =>
            return Saturate (Wide (N) + 1);

         when others =>
            return N;
      end case;
   end Denominator;

   procedure Offsets (Kind : Real_Kind; A, B : out Real; Offset : out Natural)
   is
   begin
      A := 0.0;
      B := 0.0;
      Offset := 0;
      case Kind is
         when Dct2        =>
            A := Half;

         when Dct3        =>
            B := Half;

         when Dct4 | Dst4 =>
            A := Half;
            B := Half;

         when Dst1        =>
            A := 1.0;
            Offset := 1;

         when Dst2        =>
            A := Half;
            Offset := 1;

         when Dst3        =>
            A := 1.0;
            B := Half;

         when others      =>
            null;  --  type I and, unused here, the types V to VIII
      end case;
   end Offsets;

   function Weight
     (N : Natural; J : Natural; Kind : Real_Kind; Nrm : Norm) return Real
   is
      Endpoint : constant Boolean :=
        (case Kind is
           when Dct1   => J = 0 or else J = N - 1,
           when Dct3   => J = 0,
           when Dst3   => J = N - 1,
           when others => False);
   begin
      if not Endpoint then
         return 1.0;
      elsif Nrm = Ortho then
         return Fl.Sqrt (Half);
      else
         return Half;
      end if;
   end Weight;

   function Scale
     (N : Natural; K : Natural; Kind : Real_Kind; Nrm : Norm) return Real
   is
      Length   : constant Real := 2.0 * D.Real_Of (Denominator (N, Kind));
      Endpoint : constant Boolean :=
        (case Kind is
           when Dct1   => K = 0 or else K = N - 1,
           when Dct2   => K = 0,
           when Dst2   => K = N - 1,
           when others => False);
   begin
      case Nrm is
         when Backward =>
            return 1.0;

         when Forward  =>
            return 1.0 / Length;

         when Ortho    =>
            return
              1.0
              / (Fl.Sqrt (Length)
                 * (if Endpoint then Fl.Sqrt (Fl.From_F64 (2.0)) else 1.0));
      end case;
   end Scale;

   function Turn (Angle : Real) return Types.Complex is
      S, C : Real;
   begin
      Fl.Sin_Cos (Angle, S, C);
      return (Re => C, Im => -S);
   end Turn;

   function Real_Scratch_Len (N : Natural; Kind : Real_Kind) return Natural is
      Len : Wide;
   begin
      if Is_Extended (Kind) then
         return 0;
      end if;
      Len := Wide (Denominator (N, Kind)) * 2;
      return Saturate (Len * 2 + Wide (F.Fft_Scratch_Len (Saturate (Len))));
   end Real_Scratch_Len;

   --  Checks all inputs of a transform of the types I to IV.
   procedure Validate
     (X       : F.Real_Array;
      Kind    : Real_Kind;
      Out_Len : Natural;
      Scr_Len : Natural;
      Err     : out Error);
   procedure Validate
     (X       : F.Real_Array;
      Kind    : Real_Kind;
      Out_Len : Natural;
      Scr_Len : Natural;
      Err     : out Error)
   is
      Minimum  : constant Natural := (if Kind = Dct1 then 2 else 1);
      Length   : constant Wide := Wide (Denominator (X'Length, Kind)) * 2;
      Expected : Natural;
   begin
      Err := Ok_Value;
      if X'Length < Minimum then
         Err := Length_Error ("x", Minimum, X'Length);
      elsif Length > 2**32 - 1 then
         Err := Invalid ("x", "Fourier length must fit in 32 bits");
      end if;
      Check_Exact ("out", X'Length, Out_Len, Err);
      Check_Finite ("x", X, Err);
      if Err.Kind = Ok then
         Expected := Real_Scratch_Len (X'Length, Kind);
         if Scr_Len < Expected then
            Err := Length_Error ("scratch", Expected, Scr_Len);
         end if;
      end if;
   end Validate;

   -------------------------------------------------------------------
   --  The types V to VIII, by the defining sum.
   -------------------------------------------------------------------

   type Boolean_Array_4 is array (1 .. 4) of Boolean;

   type Spec is record
      A, B, Sa, Sb : Natural;
      Sine         : Boolean;
      Long         : Boolean;
      Inverse      : Real_Kind;
      Half         : Boolean_Array_4;
   end record;

   function Make
     (A, B, Sa, Sb : Natural;
      Sine, Long   : Boolean;
      Inverse      : Real_Kind;
      Halves       : Boolean_Array_4) return Spec
   is (A       => A,
       B       => B,
       Sa      => Sa,
       Sb      => Sb,
       Sine    => Sine,
       Long    => Long,
       Inverse => Inverse,
       Half    => Halves);

   function Spec_Of (Kind : Real_Kind) return Spec
   is (case Kind is
         when Dct5   =>
           Make (0, 0, 0, 0, False, False, Dct5, [True, False, True, False]),
         when Dct6   =>
           Make (1, 0, 0, 0, False, False, Dct7, [True, False, False, True]),
         when Dct7   =>
           Make (0, 1, 0, 0, False, False, Dct6, [False, True, True, False]),
         when Dct8   =>
           Make (1, 1, 0, 0, False, True, Dct8, [others => False]),
         when Dst5   => Make (0, 0, 1, 1, True, True, Dst5, [others => False]),
         when Dst6   => Make (1, 0, 0, 1, True, True, Dst7, [others => False]),
         when Dst7   => Make (0, 1, 1, 0, True, True, Dst6, [others => False]),
         when Dst8   =>
           Make (1, 1, 0, 0, True, False, Dst8, [False, True, False, True]),
         when others =>
           Make (0, 0, 0, 0, False, False, Kind, [others => False]));

   --  pi r / (2 m) for the doubled-index product r = u v mod 4 m.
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

   --  The scale of one direction; the product of both is 4 / m.
   function Trig_Scale
     (M : Natural; Nrm : Norm; Inverse : Boolean) return Real;
   function Trig_Scale (M : Natural; Nrm : Norm; Inverse : Boolean) return Real
   is
      F4 : constant Real := Fl.From_F64 (4.0) / Real (Wide (M));
   begin
      case Nrm is
         when Backward =>
            return (if Inverse then F4 else 1.0);

         when Forward  =>
            return (if Inverse then 1.0 else F4);

         when Ortho    =>
            return Fl.Sqrt (F4);
      end case;
   end Trig_Scale;

   --  The weight of index I of N: a half at each marked end point.
   function Edge (N, I : Natural; First, Last : Boolean) return Real;
   function Edge (N, I : Natural; First, Last : Boolean) return Real is
      H : constant Natural :=
        (if I = 0 and then First then 1 else 0)
        + (if I + 1 = N and then Last then 1 else 0);
   begin
      return
        (case H is
           when 0      => 1.0,
           when 1      => Fl.From_F64 (0.5),
           when others => Fl.From_F64 (0.25));
   end Edge;

   procedure Trig_Core
     (X       : F.Real_Array;
      Sd      : F.Real_Array;
      Use_Sd  : Boolean;
      Kind    : Real_Kind;
      Nrm     : Norm;
      Inverse : Boolean;
      Halves  : Boolean_Array_4;
      Output  : in out F.Real_Array;
      Err     : in out Error);
   procedure Trig_Core
     (X       : F.Real_Array;
      Sd      : F.Real_Array;
      Use_Sd  : Boolean;
      Kind    : Real_Kind;
      Nrm     : Norm;
      Inverse : Boolean;
      Halves  : Boolean_Array_4;
      Output  : in out F.Real_Array;
      Err     : in out Error)
   is
      N      : constant Natural := X'Length;
      Sp     : constant Spec := Spec_Of (Kind);
      M      : constant Natural := (if Sp.Long then 2 * N + 1 else 2 * N - 1);
      Iw     : constant Boolean_Array_4 :=
        (if Inverse then Halves else Boolean_Array_4'(others => False));
      Sc     : constant Real := Trig_Scale (M, Nrm, Inverse);
      Sum    : Real;
      Var    : Real;
      T      : Real;
      S, C   : Real;
      Weight : Real;
      Dev    : Real;
   begin
      for K in 0 .. N - 1 loop
         Sum := 0.0;
         Var := 0.0;
         for J in 0 .. N - 1 loop
            Angle
              (2 * J + Sp.A + 2 * Sp.Sa, 2 * K + Sp.B + 2 * Sp.Sb, M, T, Err);
            if Err.Kind /= Ok then
               return;
            end if;
            Fl.Sin_Cos (T, S, C);
            Weight := Edge (N, J, Iw (1), Iw (2));
            C := (if Sp.Sine then S else C) * Weight;
            Sum := Sum + X (X'First + J) * C;
            if Use_Sd then
               Dev :=
                 (if J < Sd'Length then Sd (Sd'First + J) else Sd (Sd'First))
                 * C;
               Var := Var + Dev * Dev;
            end if;
         end loop;
         declare
            O : constant Real :=
              Edge
                (N,
                 K,
                 Inverse and then Halves (3),
                 Inverse and then Halves (4));
         begin
            Output (Output'First + K) :=
              (if Use_Sd then Fl.Sqrt (Var) * O * Sc else Sum * O * Sc);
         end;
      end loop;
   end Trig_Core;

   procedure Trig_Run
     (X       : F.Real_Array;
      Kind    : Real_Kind;
      Nrm     : Norm;
      Inverse : Boolean;
      Output  : in out F.Real_Array;
      Err     : out Error);
   procedure Trig_Run
     (X       : F.Real_Array;
      Kind    : Real_Kind;
      Nrm     : Norm;
      Inverse : Boolean;
      Output  : in out F.Real_Array;
      Err     : out Error)
   is
      Halves : constant Boolean_Array_4 := Spec_Of (Kind).Half;
      Used   : constant Real_Kind :=
        (if Inverse then Spec_Of (Kind).Inverse else Kind);
   begin
      Err := Ok_Value;
      if X'Length = 0 then
         Err := Length_Error ("x", 1, 0);
      end if;
      Check_Exact ("out", X'Length, Output'Length, Err);
      Check_Finite ("x", X, Err);
      if Err.Kind = Ok then
         Trig_Core (X, X, False, Used, Nrm, Inverse, Halves, Output, Err);
      end if;
   end Trig_Run;

   procedure Trig_Run_U
     (X       : F.Real_Array;
      Std_Dev : F.Real_Array;
      Kind    : Real_Kind;
      Nrm     : Norm;
      Output  : in out F.Real_Array;
      Std_Out : in out F.Real_Array;
      Err     : out Error);
   procedure Trig_Run_U
     (X       : F.Real_Array;
      Std_Dev : F.Real_Array;
      Kind    : Real_Kind;
      Nrm     : Norm;
      Output  : in out F.Real_Array;
      Std_Out : in out F.Real_Array;
      Err     : out Error) is
   begin
      Err := Ok_Value;
      Check_Std_Dev (Std_Dev, X'Length, Err);
      Check_Exact ("std_out", X'Length, Std_Out'Length, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      Trig_Run (X, Kind, Nrm, False, Output, Err);
      if Err.Kind = Ok then
         Trig_Core
           (X,
            Std_Dev,
            True,
            Kind,
            Nrm,
            False,
            [others => False],
            Std_Out,
            Err);
      end if;
   end Trig_Run_U;

   -------------------------------------------------------------------
   --  The types I to IV by one Fourier transform.
   -------------------------------------------------------------------

   procedure Real_Transform
     (X       : F.Real_Array;
      Kind    : Real_Kind;
      Nrm     : Norm;
      Output  : in out F.Real_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error)
   is
      N      : constant Natural := X'Length;
      Den    : constant Natural := Denominator (N, Kind);
      S0     : constant Natural := Scratch'First;
      A, B   : Real;
      Offset : Natural;
      Ang    : Real;
   begin
      if Is_Extended (Kind) then
         Trig_Run (X, Kind, Nrm, False, Output, Err);
         return;
      end if;
      Validate (X, Kind, Output'Length, Scratch'Length, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      Offsets (Kind, A, B, Offset);
      Ang := Fl.From_F64 (Pi_64) / D.Real_Of (Den);
      declare
         Len      : constant Natural := 2 * Den;
         Input    : D.Complex_Array renames Scratch (S0 .. S0 + Len - 1);
         Spectrum : D.Complex_Array renames
           Scratch (S0 + Len .. S0 + 2 * Len - 1);
         Work     : D.Complex_Array renames
           Scratch (S0 + 2 * Len .. Scratch'Last);
      begin
         Input := [others => Types.Complex_Zero];
         for J in 0 .. N - 1 loop
            Input (S0 + J) :=
              D.Mul
                ((Re => X (X'First + J) * Weight (N, J, Kind, Nrm), Im => 0.0),
                 Turn (Ang * D.Real_Of (J) * B));
         end loop;
         F.Fft (Input, Forward, Backward, Spectrum, Work, Err);
         if Err.Kind /= Ok then
            return;
         end if;
         for K in 0 .. N - 1 loop
            declare
               Q : constant Natural := K + Offset;
               V : constant Types.Complex :=
                 D.Mul
                   ((if Q < Len
                     then Spectrum (S0 + Len + Q)
                     else Types.Complex_Zero),
                    Turn (Ang * A * (D.Real_Of (Q) + B)));
            begin
               Output (Output'First + K) :=
                 Fl.From_F64 (2.0)
                 * (if Is_Sine (Kind) then -V.Im else V.Re)
                 * Scale (N, K, Kind, Nrm);
            end;
         end loop;
      end;
   end Real_Transform;

   procedure Inverse_Real_Transform
     (X       : F.Real_Array;
      Kind    : Real_Kind;
      Nrm     : Norm;
      Output  : in out F.Real_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error)
   is
      Inverse : constant Real_Kind :=
        (case Kind is
           when Dct2   => Dct3,
           when Dct3   => Dct2,
           when Dst2   => Dst3,
           when Dst3   => Dst2,
           when others => Kind);
      Swapped : constant Norm :=
        (case Nrm is
           when Backward => Forward,
           when Forward  => Backward,
           when Ortho    => Ortho);
   begin
      if Is_Extended (Kind) then
         Trig_Run (X, Kind, Nrm, True, Output, Err);
      else
         Real_Transform (X, Inverse, Swapped, Output, Scratch, Err);
      end if;
   end Inverse_Real_Transform;

   --  The doubled-angle Fourier sum of the weighted sample variances.
   procedure Uncertainty
     (Std_Dev : F.Real_Array;
      Kind    : Real_Kind;
      Nrm     : Norm;
      Std_Out : in out F.Real_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error);
   procedure Uncertainty
     (Std_Dev : F.Real_Array;
      Kind    : Real_Kind;
      Nrm     : Norm;
      Std_Out : in out F.Real_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error)
   is
      N      : constant Natural := Std_Out'Length;
      S0     : constant Natural := Scratch'First;
      A, B   : Real;
      Offset : Natural;
      Ang    : Real;
      Total  : Real := 0.0;
   begin
      Offsets (Kind, A, B, Offset);
      Ang := Fl.From_F64 (Tau_64) / D.Real_Of (Denominator (N, Kind));
      declare
         Len      : constant Natural := 2 * Denominator (N, Kind);
         Input    : D.Complex_Array renames Scratch (S0 .. S0 + Len - 1);
         Spectrum : D.Complex_Array renames
           Scratch (S0 + Len .. S0 + 2 * Len - 1);
         Work     : D.Complex_Array renames
           Scratch (S0 + 2 * Len .. Scratch'Last);
      begin
         Input := [others => Types.Complex_Zero];
         for J in 0 .. N - 1 loop
            declare
               S      : constant Real :=
                 (if J < Std_Dev'Length
                  then Std_Dev (Std_Dev'First + J)
                  else Std_Dev (Std_Dev'First));
               V      : constant Real := S * Weight (N, J, Kind, Nrm);
               Square : constant Real := V * V;
            begin
               Total := Total + Square;
               Input (S0 + J) :=
                 D.Mul
                   ((Re => Square, Im => 0.0), Turn (Ang * D.Real_Of (J) * B));
            end;
         end loop;
         F.Fft (Input, Forward, Backward, Spectrum, Work, Err);
         if Err.Kind /= Ok then
            return;
         end if;
         for K in 0 .. N - 1 loop
            declare
               Q   : constant Natural := K + Offset;
               Idx : constant Natural := (2 * Q) mod Len;
               V   : constant Types.Complex :=
                 D.Mul
                   (Spectrum (S0 + Len + Idx),
                    Turn (Ang * A * (D.Real_Of (Q) + B)));
               Sum : constant Real :=
                 (if Is_Sine (Kind) then Total - V.Re else Total + V.Re);
            begin
               Std_Out (Std_Out'First + K) :=
                 Fl.Sqrt (Fl.From_F64 (2.0) * (if Sum > 0.0 then Sum else 0.0))
                 * Scale (N, K, Kind, Nrm);
            end;
         end loop;
      end;
   end Uncertainty;

   procedure Real_Transform_U
     (X       : F.Real_Array;
      Std_Dev : F.Real_Array;
      Kind    : Real_Kind;
      Nrm     : Norm;
      Output  : in out F.Real_Array;
      Std_Out : in out F.Real_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error) is
   begin
      if Is_Extended (Kind) then
         Trig_Run_U (X, Std_Dev, Kind, Nrm, Output, Std_Out, Err);
         return;
      end if;
      Err := Ok_Value;
      Check_Std_Dev (Std_Dev, X'Length, Err);
      Check_Exact ("std_out", X'Length, Std_Out'Length, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      Real_Transform (X, Kind, Nrm, Output, Scratch, Err);
      if Err.Kind = Ok then
         Uncertainty (Std_Dev, Kind, Nrm, Std_Out, Scratch, Err);
      end if;
   end Real_Transform_U;

end Ricemath_Spectral_Core.Generic_Cosine;
