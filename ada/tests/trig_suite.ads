--  Tests of the Hartley, MDCT and Walsh-Hadamard package: ports of the
--  tests of tests/trig.rs. No fixture rows exist for these functions, so
--  the reference is the defining sum, as in the Rust tests.

with AUnit.Test_Suites;

package Trig_Suite is

   function Suite return AUnit.Test_Suites.Access_Test_Suite;

end Trig_Suite;
