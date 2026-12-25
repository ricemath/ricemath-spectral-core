package body Ricemath_Spectral_Core.Generic_Kernel is

   subtype Wide is Long_Long_Integer;

   Zero : constant Types.Complex := Types.Complex_Zero;

   function Add (A, B : Types.Complex) return Types.Complex
   is (Re => A.Re + B.Re, Im => A.Im + B.Im);

   function Root (Index, N : Natural; Dir : Direction) return Types.Complex is
      Side : constant Real := (if Dir = Forward then -1.0 else 1.0);
      Four : constant Wide := Wide (Index) * 4;
   begin
      if Index = 0 then
         return (Re => 1.0, Im => 0.0);
      elsif Wide (Index) * 2 = Wide (N) then
         return (Re => -1.0, Im => 0.0);
      elsif Four = Wide (N) then
         return (Re => 0.0, Im => Side);
      elsif Four / 3 = Wide (N) and then Four mod 3 = 0 then
         return (Re => 0.0, Im => -Side);
      end if;
      return D.Unit (Index, N, Dir);
   end Root;

   Primes : constant array (1 .. 3) of Positive := [2, 3, 5];

   function Is_Smooth (N : Natural) return Boolean is
      Rest : Natural := N;
   begin
      for P of Primes loop
         while Rest > 1 and then Rest mod P = 0 loop
            Rest := Rest / P;
         end loop;
      end loop;
      return Rest <= 1;
   end Is_Smooth;

   function Radix (N : Natural) return Positive
   is (if N mod 2 = 0
       then 2
       elsif N mod 3 = 0
       then 3
       elsif N mod 5 = 0
       then 5
       else 1);

   procedure Bluestein_Len (N : Natural; M : out Natural; Fits : out Boolean)
   is
      Need : constant Wide := Wide (N) * 2 - 1;
      Pow  : Wide := 1;
   begin
      while Pow < Need loop
         Pow := Pow * 2;
      end loop;
      Fits := N >= 1 and then Pow <= 2**30;
      M := (if Fits then Natural (Pow) else 0);
   end Bluestein_Len;

   function Work_Len (N : Natural) return Natural is
      M    : Natural;
      Fits : Boolean;
   begin
      Bluestein_Len (N, M, Fits);
      if not Fits or else Wide (M) * 4 > Wide (Natural'Last) then
         return Natural'Last;
      end if;
      return M * 4;
   end Work_Len;

   procedure Fill_Roots (Table : in out D.Complex_Array; Dir : Direction) is
   begin
      for I in Table'Range loop
         Table (I) := Root (I - Table'First, Table'Length, Dir);
      end loop;
   end Fill_Roots;

   --  Combines R transforms of length M in Output into one of length R * M.
   procedure Combine
     (Output : in out D.Complex_Array;
      M, R   : Positive;
      Table  : D.Complex_Array;
      Step   : Positive);
   procedure Combine
     (Output : in out D.Complex_Array;
      M, R   : Positive;
      Table  : D.Complex_Array;
      Step   : Positive)
   is
      function At_Index (Index : Natural) return Types.Complex
      is (Table (Table'First + Index));
   begin
      for K in 0 .. M - 1 loop
         declare
            T : array (0 .. 4) of Types.Complex := [others => Zero];
         begin
            for J in 0 .. R - 1 loop
               T (J) :=
                 D.Mul
                   (Output (Output'First + J * M + K),
                    At_Index (J * K * Step));
            end loop;
            for Q in 0 .. R - 1 loop
               declare
                  Sum : Types.Complex := Zero;
               begin
                  for J in 0 .. R - 1 loop
                     Sum :=
                       Add
                         (Sum,
                          D.Mul
                            (T (J), At_Index (((J * Q) mod R) * M * Step)));
                  end loop;
                  Output (Output'First + Q * M + K) := Sum;
               end;
            end loop;
         end;
      end loop;
   end Combine;

   procedure Smooth
     (Get    : not null access function (I : Natural) return Types.Complex;
      N      : Positive;
      Output : in out D.Complex_Array;
      Table  : D.Complex_Array)
   is
      --  Iterative decimation in time: the leaves are placed first,
      --  then each level combines its blocks, from the deepest up.
      Max_Depth : constant := 64;
      type Nat_Array is array (0 .. Max_Depth) of Positive;
      Size      : Nat_Array := [others => 1];
      Rad       : Nat_Array := [others => 1];
      Stp       : Nat_Array := [others => 1];
      Depth     : Natural := 0;
      Cur       : Positive := N;
   begin
      while Radix (Cur) > 1 loop
         Size (Depth) := Cur;
         Rad (Depth) := Radix (Cur);
         Stp (Depth + 1) := Stp (Depth) * Rad (Depth);
         Cur := Cur / Rad (Depth);
         Depth := Depth + 1;
      end loop;
      for P in 0 .. N - 1 loop
         declare
            Rest   : Natural := P;
            Offset : Natural := 0;
         begin
            for L in 0 .. Depth - 1 loop
               declare
                  M : constant Natural := Size (L) / Rad (L);
               begin
                  Offset := Offset + (Rest / M) * Stp (L);
                  Rest := Rest mod M;
               end;
            end loop;
            Output (Output'First + P) := Get (Offset);
         end;
      end loop;
      for L in reverse 0 .. Depth - 1 loop
         for B in 0 .. N / Size (L) - 1 loop
            Combine
              (Output
                 (Output'First
                  + B * Size (L)
                  .. Output'First + (B + 1) * Size (L) - 1),
               Size (L) / Rad (L),
               Rad (L),
               Table,
               Stp (L));
         end loop;
      end loop;
   end Smooth;

   --  e**(-+i pi j**2 / n): the chirp of sample J.
   function Chirp (J, N : Natural; Dir : Direction) return Types.Complex
   is (Root (Natural ((Wide (J) * Wide (J)) mod (2 * Wide (N))), 2 * N, Dir));

   function Flip (Dir : Direction) return Direction
   is (if Dir = Forward then Inverse else Forward);

   procedure Bluestein
     (Get    : not null access function (I : Natural) return Types.Complex;
      N      : Positive;
      Dir    : Direction;
      Output : in out D.Complex_Array;
      Work   : in out D.Complex_Array;
      Short  : out Boolean)
   is
      M    : Natural;
      Fits : Boolean;
   begin
      Bluestein_Len (N, M, Fits);
      Short := not Fits or else Wide (Work'Length) < Wide (M) * 4;
      if Short then
         return;
      end if;
      declare
         W0    : constant Natural := Work'First;
         P     : D.Complex_Array renames Work (W0 .. W0 + M - 1);
         Q     : D.Complex_Array renames Work (W0 + M .. W0 + 2 * M - 1);
         R     : D.Complex_Array renames Work (W0 + 2 * M .. W0 + 3 * M - 1);
         Table : D.Complex_Array renames Work (W0 + 3 * M .. W0 + 4 * M - 1);

         function Get_P (I : Natural) return Types.Complex
         is (if I < M then P (P'First + I) else Zero);

         function Get_Q (I : Natural) return Types.Complex
         is (if I < M then Q (Q'First + I) else Zero);

         Scale : constant Types.Complex :=
           (Re => 1.0 / D.Real_Of (M), Im => 0.0);
      begin
         for J in 0 .. M - 1 loop
            P (P'First + J) :=
              (if J < N then D.Mul (Get (J), Chirp (J, N, Dir)) else Zero);
         end loop;
         Fill_Roots (Table, Dir);
         Smooth (Get_P'Access, M, Q, Table);
         P := [others => Zero];
         for J in 0 .. N - 1 loop
            declare
               C : constant Types.Complex := Chirp (J, N, Dir);
               V : constant Types.Complex := (Re => C.Re, Im => -C.Im);
            begin
               P (P'First + J) := V;
               P (P'First + (M - J) mod M) := V;
            end;
         end loop;
         Smooth (Get_P'Access, M, R, Table);
         for I in 0 .. M - 1 loop
            Q (Q'First + I) := D.Mul (Q (Q'First + I), R (R'First + I));
         end loop;
         Fill_Roots (Table, Flip (Dir));
         Smooth (Get_Q'Access, M, P, Table);
         for K in 0 .. Output'Length - 1 loop
            exit when K >= M;
            Output (Output'First + K) :=
              D.Mul (D.Mul (P (P'First + K), Scale), Chirp (K, N, Dir));
         end loop;
      end;
   end Bluestein;

end Ricemath_Spectral_Core.Generic_Kernel;
