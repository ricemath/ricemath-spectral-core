--  Tests of the packages for fourier and axes: fixture replay and the
--  ports of tests/fourier.rs and tests/axes.rs.

with AUnit.Test_Suites;

package Fourier_Suite is

   function Suite return AUnit.Test_Suites.Access_Test_Suite;

end Fourier_Suite;
