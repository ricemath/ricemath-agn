with Settings_Tests;

package body All_Tests is

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Settings_Tests.New_Test);
      return Result;
   end Suite;

end All_Tests;
