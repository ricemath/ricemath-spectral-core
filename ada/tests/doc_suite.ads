with AUnit.Test_Suites;

--  Tests of docs/ada.md and ada/alire.toml: every public function has a
--  section, and the quick start code and text equal the real ones.

package Doc_Suite is

   function Suite return AUnit.Test_Suites.Access_Test_Suite;

end Doc_Suite;
