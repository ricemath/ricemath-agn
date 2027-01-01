with Ada.Command_Line;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Interfaces;
with Ricemath_Agn; use Ricemath_Agn;
with Ricemath_Agn.Batch;
with Ricemath_Agn.Bolometric;
with Ricemath_Agn.Diagnostics;
with Ricemath_Agn.Settings;
with Ricemath_Agn.Virial;

--  Given generated plain_api.tsv rows, when array calls run, then their
--  values/classes match the oracle, bounds are independent, and later rows
--  survive a bad middle row. Empty and mismatched arrays are also checked.
procedure Test_Replay_Batch is
   package B renames Ricemath_Agn.Batch;
   package Cfg renames Ricemath_Agn.Settings;
   package V renames Ricemath_Agn.Virial;
   package D renames Ricemath_Agn.Diagnostics;
   use type Interfaces.Unsigned_64;
   use type Interfaces.Integer_64;
   use type Cfg.Error_Kind;
   use type D.Emission_Line_Class;
   Failed : Boolean := False;
   Seen : Natural := 0;
   Max_Relative_Error : Real := 0.0;
   Tab : constant Character := Character'Val (9);

   procedure Check (Condition : Boolean; Message : String) is
   begin
      if not Condition then
         Failed := True;
         Ada.Text_IO.Put_Line ("FAIL " & Message);
      end if;
   end Check;

   function Part (Text : String; N : Positive; Sep : Character) return String is
      First : Integer := Text'First;
      Field : Positive := 1;
   begin
      for I in Text'Range loop
         if Text (I) = Sep then
            if Field = N then
               return Ada.Strings.Fixed.Trim (Text (First .. I - 1), Ada.Strings.Both);
            end if;
            Field := Field + 1;
            First := I + 1;
         end if;
      end loop;
      return (if Field = N then
                Ada.Strings.Fixed.Trim (Text (First .. Text'Last), Ada.Strings.Both) else "");
   end Part;

   procedure Replay (Row : String) is
      Call : constant String := Part (Row, 1, Tab);
      Open : constant Natural := Ada.Strings.Fixed.Index (Call, "(");
      Name : constant String := Call (Call'First .. Open - 1);
      Args : constant String := Call (Open + 1 .. Call'Last - 1);
      Want : constant String := Part (Row, 2, Tab);
      X : B.Real_Array (3 .. 5);
      Y : B.Real_Array (6 .. 8);
      Values : B.Result_Array (10 .. 12);
      Classes : B.Class_Result_Array (10 .. 12);
      Summary : B.Batch_Status;
      S : Cfg.Settings := Cfg.Default_Settings;
      Is_Class : constant Boolean := Name in "nii_class" | "sii_class" | "oi_class";

      function Num (I : Positive) return Real is (Real'Value (Part (Args, I, ',')));

      function Run return B.Batch_Status is
      begin
         if Name = "eddington_ratio" then
            return B.Eddington_Ratio_Batch (X, Y, Values, S);
         elsif Name = "bolometric_luminosity_continuum_erg_s" then
            return B.Bolometric_Luminosity_Continuum_Erg_S_Batch
              (Ricemath_Agn.Bolometric.Angstrom_5100, X, Values, S);
         elsif Name = "virial_log_mass_msun" then
            return B.Virial_Log_Mass_Msun_Batch (V.Virial_Set_Of (S, V.H_Beta), X, Y, Values);
         elsif Name = "single_epoch_log_mass_msun" then
            return B.Single_Epoch_Log_Mass_Msun_Batch
              ((if Part (Args, 1, ',') = "BroadLine::HAlpha" then V.H_Alpha
                elsif Part (Args, 1, ',') = "BroadLine::MgII" then V.Mg_II
                elsif Part (Args, 1, ',') = "BroadLine::CIV" then V.C_IV
                else V.H_Beta), X, Y, Values, S);
         elsif Name = "nii_class" then
            return B.Nii_Class_Batch (X, Y, Classes, S);
         elsif Name = "sii_class" then
            return B.Sii_Class_Batch (X, Y, Classes, S);
         elsif Name = "oi_class" then
            return B.Oi_Class_Batch (X, Y, Classes, S);
         elsif Name = "double_power_law_per_dex" then
            return B.Double_Power_Law_Per_Dex_Batch
              (Num (2), Num (3), Num (4), Num (5), X, Values);
         elsif Name = "double_power_law_per_mag" then
            return B.Double_Power_Law_Per_Mag_Batch
              (Num (2), Num (3), Num (4), Num (5), X, Values);
         else
            return B.Bolometric_Lf_Per_Dex_Mpc3_Batch (X, Y, Values, S);
         end if;
      end Run;

      procedure Compare (I : Positive) is
      begin
         if Is_Class then
            Check (Classes (I).Status = Ok and then
                     Classes (I).Class = D.Emission_Line_Class'Value
                       (Want (Want'First + 3 .. Want'Last - 1)), Name & " class replay");
         else
            declare
               Expected : constant Real := Real'Value (Want (Want'First + 3 .. Want'Last - 1));
            begin
               Max_Relative_Error := Real'Max
                 (Max_Relative_Error, abs ((Values (I).Value - Expected) / Expected));
               Check (Values (I).Status = Ok and then Is_Finite (Values (I).Value)
                      and then abs (Values (I).Value - Expected) <=
                        4096.0 * Long_Float'Model_Epsilon * abs Expected, Name & " value replay");
            end;
         end if;
      end Compare;
   begin
      if Name not in "eddington_ratio" | "bolometric_luminosity_continuum_erg_s"
        | "virial_log_mass_msun" | "single_epoch_log_mass_msun" | "nii_class"
        | "sii_class" | "oi_class" | "double_power_law_per_dex"
        | "double_power_law_per_mag" | "bolometric_lf_per_dex_mpc3"
      then
         return;
      end if;
      Seen := Seen + 1;
      if Name in "virial_log_mass_msun" | "single_epoch_log_mass_msun" then
         X := [others => Num (2)];
         Y := [others => Num (3)];
      elsif Name = "bolometric_luminosity_continuum_erg_s" then
         X := [others => Num (2)];
         Y := [others => 0.0];
      else
         X := [others => Num (1)];
         Y := [others => Num (2)];
      end if;
      Summary := Run;
      Check (Summary.Status = Ok, Name & " summary");
      Compare (Values'First);
      Compare (Values'Last);
      X (X'First + 1) := Plus_Infinity;
      Summary := Run;
      Check (Summary.Status = Out_Of_Range and then Summary.Failed_Index = 1,
             Name & " first error offset: " & Summary.Status'Image
             & Summary.Failed_Index'Image & " " & Str (Summary.Argument));
      Check ((if Is_Class then Classes (11).Status else Values (11).Status) = Out_Of_Range,
             Name & " per-row error");
      Compare (Values'First);
      Compare (Values'Last);
      --  The same call must use its supplied settings.
      if Name = "eddington_ratio" then
         declare
            Before_Value : constant Real := Values (10).Value;
            R : constant Cfg.Config_Result := Cfg.Set_Fraction (S, "electron_mean_molecular_weight", 2, 1);
         begin
            Check (Cfg.Is_Ok (R), "custom settings");
            Summary := Run;
            Check (Summary.Status = Out_Of_Range and then Values (10).Value /= Before_Value,
                   "custom settings rows evaluated");
         end;
      end if;
   end Replay;

   File : Ada.Text_IO.File_Type;
begin
   Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../../tests/data/plain_api.tsv");
   while not Ada.Text_IO.End_Of_File (File) loop
      Replay (Ada.Text_IO.Get_Line (File));
   end loop;
   Ada.Text_IO.Close (File);
   Check (Seen >= 10, "all ten batch functions replayed");
   declare
      Empty : B.Real_Array (1 .. 0);
      No_Values : B.Result_Array (1 .. 0);
      Values : B.Result_Array (1 .. 1) := [others => Success (Real'Last)];
      Summary : B.Batch_Status;
   begin
      Summary := B.Eddington_Ratio_Batch (Empty, Empty, No_Values);
      Check (Summary.Status = Ok, "empty batch");
      Summary := B.Eddington_Ratio_Batch (Empty, Empty, Values);
      Check (Summary.Status = Out_Of_Range and then Str (Summary.Argument) = "length"
             and then Values (1).Value = Real'Last, "mismatched batch leaves output unchanged");
   end;
   --  Given the fraction oracle rows, when Set_Fraction runs, then the value
   --  agrees and fingerprint round trips; rejected changes preserve both.
   Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../../spec/config_cases.tsv");
   while not Ada.Text_IO.End_Of_File (File) loop
      declare
         Row : constant String := Ada.Text_IO.Get_Line (File);
         Id : constant String := Part (Row, 1, Tab);
      begin
         if Id in "f01" | "f02" | "f11" then
            declare
               Config : constant String := Part (Row, 3, Tab);
               Colon : constant Natural := Ada.Strings.Fixed.Index (Config, ": ", Ada.Strings.Backward);
               Fraction : constant String := Config (Colon + 2 .. Config'Last - 2);
               Expect : constant String := Part (Row, 5, Tab);
               Equal : constant Natural := Ada.Strings.Fixed.Index (Expect, "=");
               Key : constant String := Config
                 (Ada.Strings.Fixed.Index (Config, "\n  ") + 4 .. Colon - 1);
               S : Cfg.Settings := Cfg.Default_Settings;
               Copy : Cfg.Settings;
               R : Cfg.Config_Result;
               Before : constant Interfaces.Unsigned_64 := Cfg.Fingerprint (S);
            begin
               R := Cfg.Set_Fraction
                 (S, Key, Interfaces.Integer_64'Value (Part (Fraction, 1, '/')),
                  Interfaces.Integer_64'Value (Part (Fraction, 2, '/')));
               if Id = "f11" then
                  Check (R.Kind = Cfg.Out_Of_Range and then Cfg.Fingerprint (S) = Before,
                         "fraction range rejection is transactional");
               else
                  Check (Cfg.Is_Ok (R) and then Cfg.Get (S, Key).Value.V =
                         Real'Value (Part (Expect (Equal + 1 .. Expect'Last), 1, ' '))
                         and then Cfg.Get (S, Key).Value.SD = 0.0, "fraction oracle " & Id);
                  Check (Cfg.Fingerprint (S) /= Before, "changed settings change fingerprint");
                  Cfg.From_Yaml (Cfg.Yaml (S), Copy, R);
                  Check (Cfg.Is_Ok (R) and then Cfg.Fingerprint (Copy) = Cfg.Fingerprint (S),
                         "fingerprint round trip " & Id);
               end if;
               Before_Zero : declare
                  Hash : constant Interfaces.Unsigned_64 := Cfg.Fingerprint (S);
               begin
                  R := Cfg.Set_Fraction (S, Key, 1, 0);
                  Check (R.Kind = Cfg.Bad_Number and then Cfg.Fingerprint (S) = Hash,
                         "zero denominator rejection is transactional");
                  R := Cfg.Set_Fraction (S, "unknown", 1, 1);
                  Check (R.Kind = Cfg.Unknown_Key and then Cfg.Fingerprint (S) = Hash,
                         "unknown key rejection is transactional");
                  R := Cfg.Set_Fraction (S, Key, 1, -1);
                  Check (R.Kind = Cfg.Bad_Number and then Cfg.Fingerprint (S) = Hash,
                         "negative denominator rejection is transactional");
                  R := Cfg.Set_Fraction (S, Key, Interfaces.Integer_64'First, 1);
                  Check (R.Kind = Cfg.Bad_Number and then Cfg.Fingerprint (S) = Hash,
                         "minimum integer rejection has no overflow");
                  R := Cfg.Set_Fraction (S, Key, 1, 2 ** 53 + 1);
                  Check (R.Kind = Cfg.Bad_Number and then Cfg.Fingerprint (S) = Hash,
                         "inexact denominator rejection is transactional");
               end Before_Zero;
            end;
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   if Failed then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   else
      Ada.Text_IO.Put_Line ("Ada batch and settings replay passed:" & Seen'Image & " rows");
      Ada.Text_IO.Put_Line ("Maximum relative value error:" & Max_Relative_Error'Image);
   end if;
end Test_Replay_Batch;
