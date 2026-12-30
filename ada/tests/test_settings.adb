with Ada.Command_Line;
with All_Tests;
with AUnit.Reporter.Text;
with AUnit.Options;
with AUnit.Run;

--  Runs the AUnit tests of the settings and the result record.
--  The exit status is 1 when a test fails.
procedure Test_Settings is
   use type AUnit.Status;
   function Run_Status is new AUnit.Run.Test_Runner_With_Status (All_Tests.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   --  The listing of passed tests prints source locations, which overflows the stack
   --  in this AUnit version; failures are still reported.
   Options  : constant AUnit.Options.AUnit_Options :=
     (Global_Timer => False, Test_Case_Timer => False, Report_Successes => False,
      Filter => null);
begin
   if Run_Status (Reporter, Options) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Settings;
