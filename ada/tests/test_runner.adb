with AUnit.Reporter.Text;
with AUnit.Run;
with Core_Suite;

procedure Test_Runner is
   procedure Run is new AUnit.Run.Test_Runner (Core_Suite.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Run (Reporter);
end Test_Runner;
