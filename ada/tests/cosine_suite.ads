--  Tests of the packages for the cosine and sine transforms and for mixed
--  axes: fixture replay and the ports of tests/cosine.rs and tests/mixed.rs.

with AUnit.Test_Suites;

package Cosine_Suite is

   function Suite return AUnit.Test_Suites.Access_Test_Suite;

end Cosine_Suite;
