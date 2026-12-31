with Ada.Characters.Handling;
with Ada.Environment_Variables;
with Ada.Text_IO;
with Ada.Strings.Unbounded;
with AUnit.Assertions;
with Ricemath_Agn;          use Ricemath_Agn;
with Ricemath_Agn.Settings; use Ricemath_Agn.Settings;

package body Settings_Tests is

   use Ada.Strings.Unbounded;
   subtype Config is Ricemath_Agn.Settings.Settings;

   LF : constant Character := Character'Val (10);
   HT : constant Character := Character'Val (9);
   CR : constant Character := Character'Val (13);

   Cases_File : constant String := "../../spec/config_cases.tsv";

   --  The text of a case: \n, \r and \t are the only escapes.
   function Unescape (Item : String) return String is
      Result : Unbounded_String;
      I      : Integer := Item'First;
   begin
      while I <= Item'Last loop
         if Item (I) = '\' and then I < Item'Last then
            case Item (I + 1) is
               when 'n' => Append (Result, LF);
               when 'r' => Append (Result, CR);
               when 't' => Append (Result, HT);
               when others => Append (Result, Item (I .. I + 1));
            end case;
            I := I + 2;
         else
            Append (Result, Item (I));
            I := I + 1;
         end if;
      end loop;
      return To_String (Result);
   end Unescape;

   type Field_Array is array (1 .. 5) of Unbounded_String;

   procedure Split (Line : String; F : out Field_Array; N : out Natural) is
      Start : Integer := Line'First;
   begin
      N := 0;
      for I in Line'First .. Line'Last + 1 loop
         if I > Line'Last or else Line (I) = HT then
            N := N + 1;
            if N <= F'Last then
               F (N) := To_Unbounded_String (Line (Start .. I - 1));
            end if;
            Start := I + 1;
         end if;
      end loop;
   end Split;

   function Kind_Image (K : Error_Kind) return String is (K'Image);

   --  "UnknownKey" and Unknown_Key are the same kind.
   function Same_Kind (Ada_Kind : Error_Kind; Name : String) return Boolean is
      Plain : Unbounded_String;
   begin
      for C of Kind_Image (Ada_Kind) loop
         if C /= '_' then
            Append (Plain, Ada.Characters.Handling.To_Upper (C));
         end if;
      end loop;
      return To_String (Plain) = Ada.Characters.Handling.To_Upper (Name);
   end Same_Kind;

   function Num (Item : String) return Real is (Real'Value (Item));

   --  Each `key=value sd` pair of the checks column; "" is a pass.
   function Check_All (S : Config; Checks : String) return String is
      Pos : Integer := Checks'First;
   begin
      while Pos <= Checks'Last loop
         declare
            Stop : Integer := Pos;
         begin
            while Stop <= Checks'Last and then Checks (Stop) /= ';' loop
               Stop := Stop + 1;
            end loop;
            declare
               Pair  : constant String := Checks (Pos .. Stop - 1);
               Eq    : Integer := Pair'First;
               Space : Integer := Pair'Last;
            begin
               while Pair (Eq) /= '=' loop
                  Eq := Eq + 1;
               end loop;
               while Pair (Space) /= ' ' loop
                  Space := Space - 1;
               end loop;
               declare
                  Key : constant String := Pair (Pair'First .. Eq - 1);
                  G   : constant Get_Result := Get (S, Key);
                  V   : constant Real := Num (Pair (Eq + 1 .. Space - 1));
                  SD  : constant Real := Num (Pair (Space + 1 .. Pair'Last));
               begin
                  if not G.Found or else G.Value.V /= V or else G.Value.SD /= SD
                  then
                     return Key & ": got " & G.Value.V'Image & " "
                       & G.Value.SD'Image & ", want " & Pair;
                  end if;
               end;
            end;
            Pos := Stop + 1;
         end;
      end loop;
      return "";
   end Check_All;

   procedure Replay_Config_Cases (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File  : Ada.Text_IO.File_Type;
      Seen  : Natural := 0;
      Fails : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Cases_File);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            F    : Field_Array;
            N    : Natural;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               Split (Line, F, N);
               Seen := Seen + 1;
               declare
                  Id     : constant String := To_String (F (1));
                  Form   : constant String := To_String (F (2));
                  Cfg_Text : constant String := Unescape (To_String (F (3)));
                  Expect : constant String := To_String (F (4));
                  Checks : constant String :=
                    (if N >= 5 then To_String (F (5)) else "");
                  S      : Config := Default_Settings;
                  R      : constant Config_Result :=
                    (if Form = "yaml" then Apply_Yaml (S, Cfg_Text)
                     else Apply_Env_Text (S, Cfg_Text));
               begin
                  if Expect (Expect'First .. Expect'First + 2) = "ok " then
                     if R.Kind /= None
                       or else R.Count /= Natural'Value (Expect (Expect'First + 3 .. Expect'Last))
                     then
                        Append (Fails, Id & ": got " & R.Kind'Image & R.Count'Image & LF);
                     end if;
                  else
                     declare
                        Sp   : Integer := Expect'First + 6;  --  after "error "
                        Name : Unbounded_String;
                     begin
                        while Expect (Sp) /= ' ' loop
                           Sp := Sp + 1;
                        end loop;
                        Name := To_Unbounded_String (Expect (Expect'First + 6 .. Sp - 1));
                        if not Same_Kind (R.Kind, To_String (Name))
                          or else R.Line /= Natural'Value (Expect (Sp + 1 .. Expect'Last))
                        then
                           Append (Fails, Id & ": got " & R.Kind'Image & R.Line'Image & LF);
                        end if;
                     end;
                  end if;
                  declare
                     Msg : constant String := Check_All (S, Checks);
                  begin
                     if Msg /= "" then
                        Append (Fails, Id & ": " & Msg & LF);
                     end if;
                  end;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      AUnit.Assertions.Assert (Seen > 40, "the case file has fewer cases than expected");
      AUnit.Assertions.Assert (Length (Fails) = 0, To_String (Fails));
   end Replay_Config_Cases;

   --  Given the variable RICEMATH_AGN_*, when settings are read, then it overrides the default.
   procedure Environment_Overrides (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Name : constant String := "RICEMATH_AGN_CONSTANTS__SPEED_OF_LIGHT";
      S    : Config;
      R    : Config_Result;
   begin
      Ada.Environment_Variables.Set (Name, "3e8");
      From_Environment (S, R);
      Ada.Environment_Variables.Clear (Name);
      AUnit.Assertions.Assert (R.Kind = None, "env read failed");
      AUnit.Assertions.Assert
        (Get (S, "constants.speed_of_light").Value.V = 3.0e8, "env value not applied");
      AUnit.Assertions.Assert
        (Get (Default_Settings, "constants.speed_of_light").Value.V = 299792458.0,
         "the default changed");
      R := Apply_Env_Var (S, "PATH", "/usr/bin");
      AUnit.Assertions.Assert (R.Kind = None and then not R.Matched, "a foreign name matched");
   end Environment_Overrides;

   procedure Yaml_Round_Trip (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      S, Back : Config;
      R       : Config_Result;
   begin
      S := Default_Settings;
      From_Yaml (Yaml (S), Back, R);
      AUnit.Assertions.Assert (R.Kind = None, "defaults: yaml did not read back");
      AUnit.Assertions.Assert (Back = S, "defaults: values differ after the round trip");
      R := Set (S, "constants.gravitational_constant", (V => 6.7e-11, SD => 1.0e-14));
      AUnit.Assertions.Assert (R.Kind = None, "set failed");
      R := Set_Named (S, "virial_hbeta", "vp06_hbeta_fwhm_l5100");
      From_Yaml (Yaml (S), Back, R);
      AUnit.Assertions.Assert (R.Kind = None, "changed: yaml did not read back");
      AUnit.Assertions.Assert (Back = S, "changed: values differ after the round trip");
      --  Given an unreadable path, when loading fails, then the output is default settings.
      From_File ("", Back, R);
      AUnit.Assertions.Assert (R.Kind = Io_Error, "an empty path did not give an I/O error");
      AUnit.Assertions.Assert (Back = Default_Settings, "an I/O error left settings unassigned");
   end Yaml_Round_Trip;

   procedure Default_Setting_And_Describe (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      S : Config := Default_Settings;
   begin
      AUnit.Assertions.Assert (Describe'Length > 40, "describe lists too few settings");
      AUnit.Assertions.Assert (Set (S, "constants.speed_of_light", (V => 3.0e8, SD => 0.0)).Kind = None,
                               "set failed");
      Set_Default (S);
      AUnit.Assertions.Assert (Current_Default = S, "set_default did not store");
      Set_Default (Default_Settings);
      AUnit.Assertions.Assert (Current_Default = Default_Settings, "default not restored");
   end Default_Setting_And_Describe;

   --  Given a rejected input, the caller gets the kind and the argument; no exception.
   procedure Invalid_Input_Result (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Not_A_Number : constant Real := Plus_Infinity - Plus_Infinity;
      R    : Result;
   begin
      R := Check_Argument ("mass_msun", 20.0, 0.0, 10.0);
      AUnit.Assertions.Assert
        (R.Status = Out_Of_Range and then Str (R.Argument) = "mass_msun"
         and then Str (R.Reason) = "argument `mass_msun` is outside its range",
         "out of range result is wrong");
      R := Check_Argument ("mass_msun", Not_A_Number, 0.0, 10.0);
      AUnit.Assertions.Assert
        (R.Status = Not_Finite and then Str (R.Argument) = "mass_msun", "NaN was not refused");
      R := Check_Argument ("mass_msun", 5.0, 0.0, 10.0);
      AUnit.Assertions.Assert (Is_Ok (R) and then R.Value = 5.0, "a good value was refused");
      AUnit.Assertions.Assert (Is_Ok (Check_Argument ("epsilon", Epsilon, 0.0, 1.0e-9)), "epsilon is not a model epsilon");
      declare
         S : Config := Default_Settings;
      begin
         AUnit.Assertions.Assert
           (Set (S, "no_such_key", (V => 1.0, SD => 0.0)).Kind = Unknown_Key,
            "an unknown key was accepted");
         AUnit.Assertions.Assert (Validate (S).Status = Ok, "defaults are not valid");
      end;
   end Invalid_Input_Result;

   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Replay_Config_Cases'Access, "settings cases of spec/config_cases.tsv");
      Register_Routine (T, Environment_Overrides'Access, "variable RICEMATH_AGN_* overrides the default");
      Register_Routine (T, Yaml_Round_Trip'Access, "yaml written and read again is equal");
      Register_Routine (T, Default_Setting_And_Describe'Access, "set default and describe");
      Register_Routine (T, Invalid_Input_Result'Access, "invalid input gives a result record");
   end Register_Tests;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Settings");
   end Name;

   function New_Test return AUnit.Test_Cases.Test_Case_Access is
     (new Test);

end Settings_Tests;
