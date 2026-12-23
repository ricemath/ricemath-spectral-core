--  The replay helper: the comparison rules of the Rust replay.

with Fixture_Reader;

generic
   type Real is digits <>;
package Replay is

   --  The limit factor * (1 + |expected|), as in tests/polar.rs.
   function Rel_Limit (Factor, Expected : Long_Float) return Long_Float;

   --  The limit factor * epsilon * scale, as in close() of tests/dft.rs.
   function Scale_Limit (Factor, Scale : Long_Float) return Long_Float;

   --  True when |got - expected| <= limit. A NaN never passes, except
   --  that two NaN values are equal; two equal infinities are equal.
   function Close (Got, Expected, Limit : Long_Float) return Boolean;

   --  The first problem of a row, or "" when all values pass. The limit of
   --  value I is Limit (I).
   function Compare
     (Got, Expected : Fixture_Reader.Float_Array; Limit : Long_Float)
      return String;

end Replay;
