with Ada.Numerics;

package body Ricemath_Spectral_Core.Generic_Mixed is

   subtype Wide is Long_Long_Integer;

   Max_Fourier : constant Wide := 2**32 - 1;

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

   procedure Check_Min
     (Name : String; Expected, Found : Natural; Err : in out Error);
   procedure Check_Min
     (Name : String; Expected, Found : Natural; Err : in out Error) is
   begin
      if Err.Kind = Ok and then Found < Expected then
         Err := Length_Error (Name, Expected, Found);
      end if;
   end Check_Min;

   procedure Check_Finite (X : D.Complex_Array; Err : in out Error);
   procedure Check_Finite (X : D.Complex_Array; Err : in out Error) is
   begin
      if Err.Kind /= Ok then
         return;
      end if;
      for V of X loop
         if not (Fl.Is_Finite (V.Re) and then Fl.Is_Finite (V.Im)) then
            Err := Invalid ("x", "must be finite");
            return;
         end if;
      end loop;
   end Check_Finite;

   function Add (L, R : Types.Complex) return Types.Complex
   is (Re => L.Re + R.Re, Im => L.Im + R.Im);

   --  The product of the lengths of the axes after Axis.
   function Stride (Shape : A.Index_Array; Axis : Natural) return Natural;
   function Stride (Shape : A.Index_Array; Axis : Natural) return Natural is
      Result : Natural := 1;
   begin
      for I in Axis + 1 .. Shape'Length - 1 loop
         Result := Result * Shape (Shape'First + I);
      end loop;
      return Result;
   end Stride;

   --  The number of axes that have a kind.
   function Axis_Count
     (Shape : A.Index_Array; Kinds : Kind_Array) return Natural
   is (Natural'Min (Shape'Length, Kinds'Length));

   function Work_Len (N : Natural; Kind : Axis_Kind) return Natural
   is (case Kind.Class is
         when No_Transform   => 0,
         when Fourier        => F.Fft_Scratch_Len (N),
         when Real_Transform => C.Real_Scratch_Len (N, Kind.Kind));

   function Transform_Axes_Scratch_Len
     (Shape : A.Index_Array; Kinds : Kind_Array) return Natural
   is
      Best : Wide := 0;
   begin
      for I in 0 .. Axis_Count (Shape, Kinds) - 1 loop
         declare
            N    : constant Natural := Shape (Shape'First + I);
            Kind : constant Axis_Kind := Kinds (Kinds'First + I);
         begin
            if Kind.Class /= No_Transform then
               Best :=
                 Wide'Max (Best, Wide (N) * 4 + Wide (Work_Len (N, Kind)));
            end if;
         end;
      end loop;
      return Saturate (Best);
   end Transform_Axes_Scratch_Len;

   --  The checks of a real kind on an axis of length N.
   procedure Check_Real_Length
     (N : Natural; Kind : Real_Kind; Err : out Error);
   procedure Check_Real_Length (N : Natural; Kind : Real_Kind; Err : out Error)
   is
      Minimum : constant Natural := (if Kind = Dct1 then 2 else 1);
   begin
      Err := Ok_Value;
      if C.Is_Extended (Kind) then
         Err :=
           Invalid
             ("kinds",
              "cosine and sine types V to VIII are not supported on axes");
      elsif N < Minimum then
         Err := Length_Error ("shape", Minimum, N);
      elsif Wide (C.Denominator (N, Kind)) * 2 > Max_Fourier then
         Err := Invalid ("shape", "Fourier length must fit in 32 bits");
      end if;
   end Check_Real_Length;

   --  Checks the shape and the kinds; Total is the number of items.
   procedure Check_Layout
     (Shape : A.Index_Array;
      Kinds : Kind_Array;
      Total : out Natural;
      Err   : out Error);
   procedure Check_Layout
     (Shape : A.Index_Array;
      Kinds : Kind_Array;
      Total : out Natural;
      Err   : out Error)
   is
      Product : Wide := 1;
   begin
      Total := 0;
      Err := Ok_Value;
      if Shape'Length /= Kinds'Length then
         Err := Length_Error ("kinds", Shape'Length, Kinds'Length);
         return;
      end if;
      for I in 0 .. Shape'Length - 1 loop
         declare
            N    : constant Natural := Shape (Shape'First + I);
            Kind : constant Axis_Kind := Kinds (Kinds'First + I);
         begin
            if N = 0 then
               Err :=
                 Invalid ("shape", "each length must be from 1 to 2^32 - 1");
               return;
            end if;
            if Kind.Class = Real_Transform then
               Check_Real_Length (N, Kind.Kind, Err);
               if Err.Kind /= Ok then
                  return;
               end if;
            end if;
            Product := Product * Wide (N);
            if Product > Wide (Natural'Last) then
               Err := (Kind => Overflow, Function_Name => To_Text ("shape"));
               return;
            end if;
         end;
      end loop;
      Total := Natural (Product);
   end Check_Layout;

   --  The real transform of N items that Get gives, to Put, with the
   --  operations of Real_Transform. Work is the scratch of the transform.
   procedure Real_With
     (N    : Natural;
      Kind : Real_Kind;
      Nrm  : Norm;
      Get  : not null access function (J : Natural) return Real;
      Put  : not null access procedure (I : Natural; V : Real);
      Work : in out D.Complex_Array;
      Err  : out Error);
   procedure Real_With
     (N    : Natural;
      Kind : Real_Kind;
      Nrm  : Norm;
      Get  : not null access function (J : Natural) return Real;
      Put  : not null access procedure (I : Natural; V : Real);
      Work : in out D.Complex_Array;
      Err  : out Error)
   is
      Den    : constant Natural := C.Denominator (N, Kind);
      Len    : constant Natural := 2 * Den;
      S0     : constant Natural := Work'First;
      Offset : Natural;
      B, Ao  : Real;
      Ang    : Real;
   begin
      Err := Ok_Value;
      if Wide (Work'Length) < Wide (Len) * 2 then
         Err := Length_Error ("scratch", C.Real_Scratch_Len (N, Kind), 0);
         return;
      end if;
      C.Offsets (Kind, Ao, B, Offset);
      Ang := Fl.From_F64 (Ada.Numerics.Pi) / D.Real_Of (Den);
      declare
         Input    : D.Complex_Array renames Work (S0 .. S0 + Len - 1);
         Spectrum : D.Complex_Array renames
           Work (S0 + Len .. S0 + 2 * Len - 1);
         Rest     : D.Complex_Array renames Work (S0 + 2 * Len .. Work'Last);
      begin
         Input := [others => Types.Complex_Zero];
         for J in 0 .. N - 1 loop
            Input (S0 + J) :=
              D.Mul
                ((Re => Get (J) * C.Weight (N, J, Kind, Nrm), Im => 0.0),
                 C.Turn (Ang * D.Real_Of (J) * B));
         end loop;
         F.Fft (Input, Forward, Backward, Spectrum, Rest, Err);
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
                    C.Turn (Ang * Ao * (D.Real_Of (Q) + B)));
            begin
               Put
                 (K,
                  Fl.From_F64 (2.0)
                  * (if C.Is_Sine (Kind) then -V.Im else V.Re)
                  * C.Scale (N, K, Kind, Nrm));
            end;
         end loop;
      end;
   end Real_With;

   --  The transform of one line of Line into Result, by the kind.
   procedure Transform_Line
     (N      : Natural;
      Kind   : Axis_Kind;
      Nrm    : Norm;
      Line   : D.Complex_Array;
      Result : in out D.Complex_Array;
      Work   : in out D.Complex_Array;
      Err    : out Error);
   procedure Transform_Line
     (N      : Natural;
      Kind   : Axis_Kind;
      Nrm    : Norm;
      Line   : D.Complex_Array;
      Result : in out D.Complex_Array;
      Work   : in out D.Complex_Array;
      Err    : out Error)
   is
      L0 : constant Natural := Line'First;
      R0 : constant Natural := Result'First;

      function Get_Re (J : Natural) return Real
      is (Line (L0 + J).Re);

      function Get_Im (J : Natural) return Real
      is (Line (L0 + J).Im);

      procedure Put_Re (I : Natural; V : Real);
      procedure Put_Re (I : Natural; V : Real) is
      begin
         Result (R0 + I).Re := V;
      end Put_Re;

      procedure Put_Im (I : Natural; V : Real);
      procedure Put_Im (I : Natural; V : Real) is
      begin
         Result (R0 + I).Im := V;
      end Put_Im;
   begin
      Err := Ok_Value;
      case Kind.Class is
         when No_Transform   =>
            null;

         when Fourier        =>
            F.Fft (Line, Kind.Dir, Nrm, Result, Work, Err);

         when Real_Transform =>
            Real_With
              (N, Kind.Kind, Nrm, Get_Re'Access, Put_Re'Access, Work, Err);
            if Err.Kind = Ok then
               Real_With
                 (N, Kind.Kind, Nrm, Get_Im'Access, Put_Im'Access, Work, Err);
            end if;
      end case;
   end Transform_Line;

   --  The transform along each axis, in place.
   procedure Along
     (Data    : in out D.Complex_Array;
      Shape   : A.Index_Array;
      Kinds   : Kind_Array;
      Nrm     : Norm;
      Scratch : in out D.Complex_Array;
      Err     : out Error);
   procedure Along
     (Data    : in out D.Complex_Array;
      Shape   : A.Index_Array;
      Kinds   : Kind_Array;
      Nrm     : Norm;
      Scratch : in out D.Complex_Array;
      Err     : out Error)
   is
      S0 : constant Natural := Scratch'First;
   begin
      Err := Ok_Value;
      for Axis in 0 .. Axis_Count (Shape, Kinds) - 1 loop
         declare
            N    : constant Natural := Shape (Shape'First + Axis);
            Kind : constant Axis_Kind := Kinds (Kinds'First + Axis);
            Step : constant Natural := Stride (Shape, Axis);
         begin
            if Kind.Class /= No_Transform then
               if Wide (Scratch'Length) < Wide (N) * 4 then
                  Err :=
                    Length_Error
                      ("scratch",
                       Transform_Axes_Scratch_Len (Shape, Kinds),
                       Scratch'Length);
                  return;
               end if;
               declare
                  Line   : D.Complex_Array renames Scratch (S0 .. S0 + N - 1);
                  Result : D.Complex_Array renames
                    Scratch (S0 + N .. S0 + 2 * N - 1);
                  Work   : D.Complex_Array renames
                    Scratch (S0 + 4 * N .. Scratch'Last);
               begin
                  for Start in 0 .. Data'Length - 1 loop
                     if (Start / Step) mod N = 0 then
                        for I in 0 .. N - 1 loop
                           Line (S0 + I) :=
                             Data (Data'First + Start + I * Step);
                        end loop;
                        Transform_Line (N, Kind, Nrm, Line, Result, Work, Err);
                        if Err.Kind /= Ok then
                           return;
                        end if;
                        for I in 0 .. N - 1 loop
                           Data (Data'First + Start + I * Step) :=
                             Result (S0 + N + I);
                        end loop;
                     end if;
                  end loop;
               end;
            end if;
         end;
      end loop;
   end Along;

   procedure Check_Common
     (X       : D.Complex_Array;
      Shape   : A.Index_Array;
      Kinds   : Kind_Array;
      Scratch : D.Complex_Array;
      Err     : in out Error);
   procedure Check_Common
     (X       : D.Complex_Array;
      Shape   : A.Index_Array;
      Kinds   : Kind_Array;
      Scratch : D.Complex_Array;
      Err     : in out Error) is
   begin
      Check_Min
        ("scratch",
         Transform_Axes_Scratch_Len (Shape, Kinds),
         Scratch'Length,
         Err);
      Check_Finite (X, Err);
   end Check_Common;

   procedure Transform_Axes
     (X       : D.Complex_Array;
      Shape   : A.Index_Array;
      Kinds   : Kind_Array;
      Nrm     : Norm;
      Output  : in out D.Complex_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error)
   is
      Total : Natural;
   begin
      Check_Layout (Shape, Kinds, Total, Err);
      Check_Exact ("x", Total, X'Length, Err);
      Check_Exact ("out", Total, Output'Length, Err);
      Check_Common (X, Shape, Kinds, Scratch, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      Output := X;
      Along (Output, Shape, Kinds, Nrm, Scratch, Err);
   end Transform_Axes;

   --  The square sums of one Fourier axis for the input at index J.
   procedure Fourier_Square
     (J, N  : Natural;
      Dir   : Direction;
      Nrm   : Norm;
      S     : Real;
      Dv    : Types.Complex;
      S_Out : in out D.Complex_Array;
      D_Out : in out D.Complex_Array);
   procedure Fourier_Square
     (J, N  : Natural;
      Dir   : Direction;
      Nrm   : Norm;
      S     : Real;
      Dv    : Types.Complex;
      S_Out : in out D.Complex_Array;
      D_Out : in out D.Complex_Array)
   is
      Fac : constant Real := D.Factor (N, Dir, Nrm);
      F2  : constant Real := Fac * Fac;
   begin
      for Kx in 0 .. N - 1 loop
         declare
            M : constant Natural :=
              Natural (Wide (J) * Wide (Kx) mod Wide (N));
            W : constant Types.Complex := D.Unit ((M + M) mod N, N, Dir);
            I : constant Natural := S_Out'First + Kx;
            H : constant Natural := D_Out'First + Kx;
         begin
            S_Out (I).Re := S_Out (I).Re + F2 * S;
            D_Out (H) :=
              Add (D_Out (H), D.Mul (D.Mul (W, Dv), (Re => F2, Im => 0.0)));
         end;
      end loop;
   end Fourier_Square;

   --  The square sums of one real axis for the input at index J.
   procedure Real_Square
     (J, N  : Natural;
      Kind  : Real_Kind;
      Nrm   : Norm;
      S     : Real;
      Dv    : Types.Complex;
      S_Out : in out D.Complex_Array;
      D_Out : in out D.Complex_Array;
      Work  : in out D.Complex_Array;
      Err   : out Error);
   procedure Real_Square
     (J, N  : Natural;
      Kind  : Real_Kind;
      Nrm   : Norm;
      S     : Real;
      Dv    : Types.Complex;
      S_Out : in out D.Complex_Array;
      D_Out : in out D.Complex_Array;
      Work  : in out D.Complex_Array;
      Err   : out Error)
   is
      function Unit_At (I : Natural) return Real
      is (if I = J then 1.0 else 0.0);

      procedure Add_Square (I : Natural; V : Real);
      procedure Add_Square (I : Natural; V : Real) is
         Square : constant Real := V * V;
         P      : constant Natural := S_Out'First + I;
         Q      : constant Natural := D_Out'First + I;
      begin
         S_Out (P).Re := S_Out (P).Re + Square * S;
         D_Out (Q) :=
           Add (D_Out (Q), (Re => Square * Dv.Re, Im => Square * Dv.Im));
      end Add_Square;
   begin
      Real_With (N, Kind, Nrm, Unit_At'Access, Add_Square'Access, Work, Err);
   end Real_Square;

   --  One line of squares: S_In and D_In in, S_Out and D_Out out.
   procedure Square_Line
     (N     : Natural;
      Kind  : Axis_Kind;
      Nrm   : Norm;
      S_In  : D.Complex_Array;
      D_In  : D.Complex_Array;
      S_Out : in out D.Complex_Array;
      D_Out : in out D.Complex_Array;
      Work  : in out D.Complex_Array;
      Err   : out Error);
   procedure Square_Line
     (N     : Natural;
      Kind  : Axis_Kind;
      Nrm   : Norm;
      S_In  : D.Complex_Array;
      D_In  : D.Complex_Array;
      S_Out : in out D.Complex_Array;
      D_Out : in out D.Complex_Array;
      Work  : in out D.Complex_Array;
      Err   : out Error) is
   begin
      Err := Ok_Value;
      S_Out := [others => Types.Complex_Zero];
      D_Out := [others => Types.Complex_Zero];
      for J in 0 .. N - 1 loop
         declare
            S  : constant Real := S_In (S_In'First + J).Re;
            Dv : constant Types.Complex := D_In (D_In'First + J);
         begin
            case Kind.Class is
               when No_Transform   =>
                  null;

               when Fourier        =>
                  Fourier_Square (J, N, Kind.Dir, Nrm, S, Dv, S_Out, D_Out);

               when Real_Transform =>
                  Real_Square
                    (J, N, Kind.Kind, Nrm, S, Dv, S_Out, D_Out, Work, Err);
                  if Err.Kind /= Ok then
                     return;
                  end if;
            end case;
         end;
      end loop;
   end Square_Line;

   --  The sums of squares along each axis, in place: Re holds S, Im holds
   --  Re D, Covariance holds Im D.
   procedure Squares_Along
     (Data    : in out D.Variance_Array;
      Shape   : A.Index_Array;
      Kinds   : Kind_Array;
      Nrm     : Norm;
      Scratch : in out D.Complex_Array;
      Err     : out Error);
   procedure Squares_Along
     (Data    : in out D.Variance_Array;
      Shape   : A.Index_Array;
      Kinds   : Kind_Array;
      Nrm     : Norm;
      Scratch : in out D.Complex_Array;
      Err     : out Error)
   is
      S0 : constant Natural := Scratch'First;
   begin
      Err := Ok_Value;
      for Axis in 0 .. Axis_Count (Shape, Kinds) - 1 loop
         declare
            N    : constant Natural := Shape (Shape'First + Axis);
            Kind : constant Axis_Kind := Kinds (Kinds'First + Axis);
            Step : constant Natural := Stride (Shape, Axis);
         begin
            if Kind.Class /= No_Transform then
               if Wide (Scratch'Length) < Wide (N) * 4 then
                  Err :=
                    Length_Error
                      ("scratch",
                       Transform_Axes_Scratch_Len (Shape, Kinds),
                       Scratch'Length);
                  return;
               end if;
               declare
                  S_In  : D.Complex_Array renames Scratch (S0 .. S0 + N - 1);
                  D_In  : D.Complex_Array renames
                    Scratch (S0 + N .. S0 + 2 * N - 1);
                  S_Out : D.Complex_Array renames
                    Scratch (S0 + 2 * N .. S0 + 3 * N - 1);
                  D_Out : D.Complex_Array renames
                    Scratch (S0 + 3 * N .. S0 + 4 * N - 1);
                  Work  : D.Complex_Array renames
                    Scratch (S0 + 4 * N .. Scratch'Last);
               begin
                  for Start in 0 .. Data'Length - 1 loop
                     if (Start / Step) mod N = 0 then
                        for I in 0 .. N - 1 loop
                           declare
                              V : constant Types.Complex_Variance :=
                                Data (Data'First + Start + I * Step);
                           begin
                              S_In (S0 + I) := (Re => V.Re, Im => 0.0);
                              D_In (S0 + N + I) :=
                                (Re => V.Im, Im => V.Covariance);
                           end;
                        end loop;
                        Square_Line
                          (N, Kind, Nrm, S_In, D_In, S_Out, D_Out, Work, Err);
                        if Err.Kind /= Ok then
                           return;
                        end if;
                        for I in 0 .. N - 1 loop
                           Data (Data'First + Start + I * Step) :=
                             (Re         => S_Out (S0 + 2 * N + I).Re,
                              Im         => D_Out (S0 + 3 * N + I).Re,
                              Covariance => D_Out (S0 + 3 * N + I).Im);
                        end loop;
                     end if;
                  end loop;
               end;
            end if;
         end;
      end loop;
   end Squares_Along;

   procedure Transform_Axes_U
     (X        : D.Complex_Array;
      Std_Dev  : D.Complex_Array;
      Shape    : A.Index_Array;
      Kinds    : Kind_Array;
      Nrm      : Norm;
      Output   : in out D.Complex_Array;
      Variance : in out D.Variance_Array;
      Scratch  : in out D.Complex_Array;
      Err      : out Error)
   is
      Total : Natural;
      Half  : constant Real := Fl.From_F64 (0.5);

      function Part (V : Real) return Real
      is (if V > 0.0 then V * Half else 0.0);
   begin
      Check_Layout (Shape, Kinds, Total, Err);
      Check_Exact ("x", Total, X'Length, Err);
      Check_Exact ("out", Total, Output'Length, Err);
      if Err.Kind = Ok then
         D.Check_Std_Dev (Std_Dev, Total, Err);
      end if;
      Check_Exact ("variance", Total, Variance'Length, Err);
      Check_Common (X, Shape, Kinds, Scratch, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      for J in 0 .. Total - 1 loop
         declare
            S : constant Types.Complex :=
              (if J < Std_Dev'Length
               then Std_Dev (Std_Dev'First + J)
               else Std_Dev (Std_Dev'First));
            P : constant Real := S.Re * S.Re;
            Q : constant Real := S.Im * S.Im;
         begin
            Variance (Variance'First + J) :=
              (Re => P + Q, Im => P - Q, Covariance => 0.0);
         end;
      end loop;
      Squares_Along (Variance, Shape, Kinds, Nrm, Scratch, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      for V of Variance loop
         V :=
           (Re         => Part (V.Re + V.Im),
            Im         => Part (V.Re - V.Im),
            Covariance => V.Covariance * Half);
      end loop;
      Transform_Axes (X, Shape, Kinds, Nrm, Output, Scratch, Err);
   end Transform_Axes_U;

   -------------------------------------------------------------------
   --  Batches of rows of unequal length.
   -------------------------------------------------------------------

   --  The length of row I.
   function Row_Len (Offsets : A.Index_Array; I : Natural) return Natural
   is (Offsets (Offsets'First + I + 1) - Offsets (Offsets'First + I));

   --  Checks the offsets; Longest is the length of the longest row.
   procedure Check_Offsets
     (Offsets : A.Index_Array;
      Total   : Natural;
      Longest : out Natural;
      Err     : out Error);
   procedure Check_Offsets
     (Offsets : A.Index_Array;
      Total   : Natural;
      Longest : out Natural;
      Err     : out Error) is
   begin
      Longest := 0;
      Err := Ok_Value;
      if Offsets'Length = 0 or else Offsets (Offsets'First) /= 0 then
         Err := Invalid ("offsets", "must start with 0");
         return;
      elsif Offsets (Offsets'Last) /= Total then
         Err := Invalid ("offsets", "the last offset must be the length of x");
         return;
      end if;
      for I in 0 .. Offsets'Length - 2 loop
         if Offsets (Offsets'First + I + 1) < Offsets (Offsets'First + I) then
            Err := Invalid ("offsets", "must not fall");
            return;
         elsif Wide (Row_Len (Offsets, I)) > Max_Fourier then
            Err := Invalid ("offsets", "a row is longer than 2^32 - 1");
            return;
         end if;
         Longest := Natural'Max (Longest, Row_Len (Offsets, I));
      end loop;
   end Check_Offsets;

   function Fft_Batch_Scratch_Len (Offsets : A.Index_Array) return Natural is
      Best : Natural := 0;
   begin
      for I in 0 .. Offsets'Length - 2 loop
         if Offsets (Offsets'First + I + 1) > Offsets (Offsets'First + I) then
            Best :=
              Natural'Max (Best, F.Fft_Scratch_Len (Row_Len (Offsets, I)));
         end if;
      end loop;
      return Best;
   end Fft_Batch_Scratch_Len;

   procedure Check_Batch_Scratch
     (Offsets : A.Index_Array;
      Longest : Natural;
      Scratch : D.Complex_Array;
      Err     : in out Error);
   procedure Check_Batch_Scratch
     (Offsets : A.Index_Array;
      Longest : Natural;
      Scratch : D.Complex_Array;
      Err     : in out Error) is
   begin
      Check_Min
        ("scratch",
         (if Longest = 0 then 0 else Fft_Batch_Scratch_Len (Offsets)),
         Scratch'Length,
         Err);
   end Check_Batch_Scratch;

   procedure Fft_Batch
     (X       : D.Complex_Array;
      Offsets : A.Index_Array;
      Dir     : Direction;
      Nrm     : Norm;
      Output  : in out D.Complex_Array;
      Scratch : in out D.Complex_Array;
      Err     : out Error)
   is
      Longest : Natural;
   begin
      Check_Offsets (Offsets, X'Length, Longest, Err);
      Check_Exact ("out", X'Length, Output'Length, Err);
      Check_Batch_Scratch (Offsets, Longest, Scratch, Err);
      Check_Finite (X, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      for I in 0 .. Offsets'Length - 2 loop
         declare
            A0 : constant Natural := Offsets (Offsets'First + I);
            Rn : constant Natural := Row_Len (Offsets, I);
         begin
            if Rn > 0 then
               F.Fft
                 (X (X'First + A0 .. X'First + A0 + Rn - 1),
                  Dir,
                  Nrm,
                  Output (Output'First + A0 .. Output'First + A0 + Rn - 1),
                  Scratch,
                  Err);
               if Err.Kind /= Ok then
                  return;
               end if;
            end if;
         end;
      end loop;
   end Fft_Batch;

   procedure Fft_Batch_U
     (X        : D.Complex_Array;
      Std_Dev  : D.Complex_Array;
      Offsets  : A.Index_Array;
      Dir      : Direction;
      Nrm      : Norm;
      Output   : in out D.Complex_Array;
      Variance : in out D.Variance_Array;
      Scratch  : in out D.Complex_Array;
      Err      : out Error)
   is
      Longest : Natural;
   begin
      Check_Offsets (Offsets, X'Length, Longest, Err);
      Check_Exact ("out", X'Length, Output'Length, Err);
      if Err.Kind = Ok then
         D.Check_Std_Dev (Std_Dev, X'Length, Err);
      end if;
      Check_Exact ("variance", X'Length, Variance'Length, Err);
      Check_Batch_Scratch (Offsets, Longest, Scratch, Err);
      Check_Finite (X, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      for I in 0 .. Offsets'Length - 2 loop
         declare
            A0 : constant Natural := Offsets (Offsets'First + I);
            Rn : constant Natural := Row_Len (Offsets, I);
            S0 : constant Natural := Std_Dev'First;
            Lo : constant Integer := (if Std_Dev'Length = 1 then 0 else A0);
            Hi : constant Integer :=
              (if Std_Dev'Length = 1 then 0 else A0 + Rn - 1);
         begin
            if Rn > 0 then
               F.Fft_U
                 (X (X'First + A0 .. X'First + A0 + Rn - 1),
                  Std_Dev (S0 + Lo .. S0 + Hi),
                  Dir,
                  Nrm,
                  Output (Output'First + A0 .. Output'First + A0 + Rn - 1),
                  Variance
                    (Variance'First + A0 .. Variance'First + A0 + Rn - 1),
                  Scratch,
                  Err);
               if Err.Kind /= Ok then
                  return;
               end if;
            end if;
         end;
      end loop;
   end Fft_Batch_U;

end Ricemath_Spectral_Core.Generic_Mixed;
