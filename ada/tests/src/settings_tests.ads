with AUnit.Test_Cases;

package Settings_Tests is

   type Test is new AUnit.Test_Cases.Test_Case with null record;

   overriding procedure Register_Tests (T : in out Test);
   overriding function Name (T : Test) return AUnit.Message_String;

   function New_Test return AUnit.Test_Cases.Test_Case_Access;

end Settings_Tests;
