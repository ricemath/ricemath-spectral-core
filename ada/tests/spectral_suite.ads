--  Tests of the packages for uncertainty and dft: fixture replay and the
--  ports of tests/polar.rs and tests/dft.rs.

with AUnit.Test_Suites;

package Spectral_Suite is

   function Suite return AUnit.Test_Suites.Access_Test_Suite;

end Spectral_Suite;
