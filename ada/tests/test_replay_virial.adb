with Ada.Command_Line;
with Ada.Text_IO;
with Ricemath_Agn;           use Ricemath_Agn;
with Ricemath_Agn.Settings;
with Ricemath_Agn.Uncertain;
with Ricemath_Agn.Virial;

--  Replays tests/data/virial.tsv (read in place) for the functions of the
--  module virial, at the tolerances of tests/virial.rs: value 1e-12, gradient
--  and settings deviation 1e-9 (relative). Then one invalid input for each
--  function: the status and the argument name.
procedure Test_Replay_Virial is
   package Unc renames Ricemath_Agn.Uncertain;
   package V renames Ricemath_Agn.Virial;
   package Cfg renames Ricemath_Agn.Settings;

   Tab    : constant Character := Character'Val (9);
   Failed : Boolean := False;
   Count  : Natural := 0;

   function Part (Line : String; N : Positive; Sep : Character) return String is
      Start : Positive := Line'First;
      Index : Natural := 1;
   begin
      for I in Line'Range loop
         if Line (I) = Sep then
            if Index = N then
               return Line (Start .. I - 1);
            end if;
            Index := Index + 1;
            Start := I + 1;
         end if;
      end loop;
      return (if Index = N then Line (Start .. Line'Last) else "");
   end Part;

   function Field (Line : String; N : Positive) return String is
     (Part (Line, N, Tab));
   function Num (Text : String) return Real is (Real'Value (Text));

   procedure Fail (Message : String) is
   begin
      Failed := True;
      Ada.Text_IO.Put_Line ("FAIL " & Message);
   end Fail;

   procedure Close (Id : String; Got, Want, Tol : Real) is
   begin
      if abs (Got - Want) > Tol * abs (Want) then
         Fail (Id & " got" & Got'Image & " want" & Want'Image);
      end if;
      Count := Count + 1;
   end Close;

   function M (Value, Sd : Real) return Cfg.Measured is ((Value, Sd));

   --  The sets of the oracle with a standard deviation on every coefficient
   --  (the same as custom_virial and custom_radius of tests/virial.rs).
   function Custom_Virial return V.Virial_Calibration is
      Base : V.Virial_Calibration := V.Named_Virial_Set ("vp06_hbeta_fwhm_l5100").Set;
   begin
      Base.Zero_Point := M (1.5, 0.1);
      Base.Coefficient := M (3.0, 0.2);
      Base.Log_Virial_Factor := M (0.3, 0.05);
      Base.Luminosity_Exponent := M (0.6, 0.03);
      Base.Width_Exponent := M (1.7, 0.04);
      Base.Reference_Luminosity_Erg_S := M (1.0e44, 1.0e43);
      Base.Reference_Width_Km_S := M (1000.0, 100.0);
      return Base;
   end Custom_Virial;

   function Custom_Radius return V.Radius_Luminosity is
      Base : V.Radius_Luminosity := V.Named_Radius_Set ("bentz13_rl_all").Set;
   begin
      Base.Zero_Point := M (0.8, 0.1);
      Base.Coefficient := M (2.0, 0.1);
      Base.Luminosity_Exponent := M (0.7, 0.02);
      Base.Reference_Luminosity_Erg_S := M (1.0e43, 1.0e42);
      Base.Radius_Unit_Light_Days := M (1.5, 0.1);
      return Base;
   end Custom_Radius;

   function Virial_Set (Key : String) return V.Virial_Calibration is
     (if Key = "custom" then Custom_Virial else V.Named_Virial_Set (Key).Set);
   function Radius_Set (Key : String) return V.Radius_Luminosity is
     (if Key = "custom" then Custom_Radius else V.Named_Radius_Set (Key).Set);

   procedure Check_Row (Line : String) is
      Name : constant String := Field (Line, 1);
      Key  : constant String := Field (Line, 2);
      Args : constant String := Field (Line, 3);
      Want : constant Real := Num (Field (Line, 4));
      Grad : constant String := Field (Line, 5);
      Sd   : constant Real := Num (Field (Line, 6));
      A1   : constant Real := Num (Part (Args, 1, ';'));
      A2   : constant Real :=
        (if Part (Args, 2, ';') = "" then 0.0 else Num (Part (Args, 2, ';')));
      Id   : constant String := Name & " " & Key & " " & Args;
      P    : Unc.Uncertain_Result;
      Plain : Result;
      Set_Sd : Real := 0.0;
   begin
      if Name = "virial_product_msun" then
         P := V.Virial_Product_Msun_Propagate ([A1, A2], [0.0, 0.0]);
         Plain := V.Virial_Product_Msun (A1, A2);
      elsif Name = "reverberation_log_mass_msun" then
         declare
            Kind : constant V.Line_Width_Kind :=
              (if Key = "fwhm" then V.Fwhm else V.Line_Dispersion);
         begin
            P := V.Reverberation_Log_Mass_Msun_Propagate (Kind, [A1, A2], [0.0, 0.0]);
            Plain := V.Reverberation_Log_Mass_Msun (Kind, A1, A2);
            Set_Sd := P.Std_Dev;
         end;
      elsif Name = "virial_log_mass_msun" then
         declare
            Set : constant V.Virial_Calibration := Virial_Set (Key);
            B   : constant Unc.Budget_Result :=
              V.Virial_Log_Mass_Msun_Budget (Set, Unc.Exact (A1), Unc.Exact (A2));
         begin
            P := V.Virial_Log_Mass_Msun_Propagate (Set, [A1, A2], [0.0, 0.0]);
            Plain := V.Virial_Log_Mass_Msun (Set, A1, A2);
            if B.Status /= Ok or else B.From_Inputs /= 0.0 then
               Fail (Id & ": budget");
            end if;
            Set_Sd := B.From_Settings;
         end;
      else
         declare
            Set : constant V.Radius_Luminosity := Radius_Set (Key);
         begin
            P := V.Radius_Luminosity_Log_Radius_Light_Days_Propagate
              (Set, [A1], [0.0]);
            Plain := V.Radius_Luminosity_Log_Radius_Light_Days (Set, A1);
            Set_Sd := P.Std_Dev;
         end;
      end if;
      if not Unc.Is_Ok (P) or else not Is_Ok (Plain) then
         Fail (Id & ": status");
         return;
      end if;
      if Plain.Value /= P.Value then
         Fail (Id & ": plain and propagate differ");
      end if;
      Close (Id, P.Value, Want, 1.0e-12);
      for I in 1 .. P.Count loop
         Close (Id & " gradient", P.Gradient (I),
                Num (Part (Grad, I, ';')), 1.0e-9);
      end loop;
      if Sd = 0.0 then
         if Set_Sd /= 0.0 then
            Fail (Id & ": settings sd not 0");
         end if;
      else
         Close (Id & " settings sd", Set_Sd, Sd, 1.0e-9);
      end if;
   end Check_Row;

   procedure Expect (Id : String; R : Result; Arg : String) is
   begin
      if R.Status /= Out_Of_Range or else Str (R.Argument) /= Arg then
         Fail ("invalid input " & Id & ": " & Str (R.Argument));
      end if;
   end Expect;

   procedure Expect_U (Id : String; R : Unc.Uncertain_Result; Arg : String) is
   begin
      if R.Status /= Out_Of_Range or else Str (R.Argument) /= Arg then
         Fail ("invalid input " & Id & " (u): " & Str (R.Argument));
      end if;
   end Expect_U;

   File  : Ada.Text_IO.File_Type;
   First : Boolean := True;
begin
   Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../../tests/data/virial.tsv");
   while not Ada.Text_IO.End_Of_File (File) loop
      declare
         Line : constant String := Ada.Text_IO.Get_Line (File);
      begin
         if First then
            First := False;
         elsif Line'Length > 0 then
            Check_Row (Line);
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   if Count = 0 then
      Fail ("no row replayed");
   end if;

   --  One invalid input for each function: status and argument name.
   declare
      Hb    : constant V.Virial_Calibration :=
        V.Named_Virial_Set ("vp06_hbeta_fwhm_l5100").Set;
      Rl    : constant V.Radius_Luminosity :=
        V.Named_Radius_Set ("bentz13_rl_all").Set;
      Bad   : V.Virial_Calibration := Hb;
      Bad_R : V.Radius_Luminosity := Rl;
      Neg   : constant Unc.Measured := Unc.Exact (-1.0);
      Wide  : constant Unc.Measured := Unc.Exact (1000.0);
      Bs    : Cfg.Settings := Cfg.Default_Settings;
      Done  : Cfg.Config_Result;
   begin
      Bad.Coefficient := M (-1.0, 0.0);
      Bad_R.Coefficient := M (-1.0, 0.0);
      Expect ("rest_frame_lag_days", V.Rest_Frame_Lag_Days (-1.0, 0.5), "lag_observed_days");
      Expect ("rest_frame_lag_days z", V.Rest_Frame_Lag_Days (1.0, -0.5), "redshift");
      Expect_U ("rest_frame_lag_days", V.Rest_Frame_Lag_Days_U (Neg, Wide), "lag_observed_days");
      Expect ("virial_product_msun", V.Virial_Product_Msun (0.0, 1000.0), "lag_days");
      Expect ("virial_product_msun_with", V.Virial_Product_Msun_With (Bs, 1.0, -1.0), "line_width_km_s");
      Expect_U ("virial_product_msun", V.Virial_Product_Msun_U (Neg, Wide), "lag_days");
      Expect ("reverberation_log_mass_msun",
              V.Reverberation_Log_Mass_Msun (V.Fwhm, -1.0, 1000.0), "lag_days");
      Expect_U ("reverberation_log_mass_msun",
                V.Reverberation_Log_Mass_Msun_U (V.Fwhm, Neg, Wide), "lag_days");
      Expect ("virial_log_mass_msun", V.Virial_Log_Mass_Msun (Hb, -1.0, 1.0e44), "line_width_km_s");
      Expect ("virial_log_mass_msun set", V.Virial_Log_Mass_Msun (Bad, 1000.0, 1.0e44), "set");
      Expect_U ("virial_log_mass_msun", V.Virial_Log_Mass_Msun_U (Hb, Wide, Neg), "luminosity_erg_s");
      Expect ("single_epoch_log_mass_msun",
              V.Single_Epoch_Log_Mass_Msun (V.H_Beta, 1000.0, 0.0), "luminosity_erg_s");
      Expect_U ("single_epoch_log_mass_msun",
                V.Single_Epoch_Log_Mass_Msun_U (V.Mg_II, Neg, Wide), "line_width_km_s");
      Expect ("radius_luminosity_log_radius_light_days",
              V.Radius_Luminosity_Log_Radius_Light_Days (Rl, -1.0), "luminosity_erg_s");
      Expect ("radius_luminosity set",
              V.Radius_Luminosity_Log_Radius_Light_Days (Bad_R, 1.0e44), "set");
      Expect_U ("radius_luminosity_log_radius_light_days",
                V.Radius_Luminosity_Log_Radius_Light_Days_U (Rl, Neg), "luminosity_erg_s");
      Expect ("hbeta_log_radius_light_days", V.Hbeta_Log_Radius_Light_Days (0.0), "luminosity_erg_s");
      Expect_U ("hbeta_log_radius_light_days",
                V.Hbeta_Log_Radius_Light_Days_U (Neg), "luminosity_erg_s");
      if V.Named_Virial_Set ("no_such_set").Found then
         Fail ("unknown set found");
      end if;
      --  The settings forms: the default sets of the fields.
      declare
         A : constant Result := V.Single_Epoch_Log_Mass_Msun_With (Bs, V.H_Beta, 4000.0, 1.0e44);
         B : constant Result := V.Virial_Log_Mass_Msun (Hb, 4000.0, 1.0e44);
         H : constant Result := V.Hbeta_Log_Radius_Light_Days_With (Bs, 1.0e44);
         R : constant Result := V.Radius_Luminosity_Log_Radius_Light_Days (Rl, 1.0e44);
         P : constant Unc.Uncertain_Result :=
           V.Virial_Log_Mass_Msun_U (Hb, Unc.Exact (4000.0), Unc.Exact (1.0e44));
         Q : constant Unc.Uncertain_Result :=
           V.Rest_Frame_Lag_Days_U ((30.0, 3.0), Unc.Exact (0.5));
      begin
         if not Is_Ok (A) or else A.Value /= B.Value or else H.Value /= R.Value then
            Fail ("the setting forms differ from the set forms");
         end if;
         Close ("virial_log_mass_msun_u", P.Value, B.Value, 1.0e-15);
         Close ("rest_frame_lag_days_u sd", Q.Std_Dev, 2.0, 1.0e-12);
      end;
      --  A changed virial factor changes the width kind that it names.
      Done := Cfg.Set (Bs, "log_virial_factor_fwhm", (0.5, 0.0));
      if not Cfg.Is_Ok (Done) then
         Fail ("set the virial factor");
      else
         declare
            F : constant Result := V.Reverberation_Log_Mass_Msun_With (Bs, V.Fwhm, 10.0, 1000.0);
            D : constant Result := V.Reverberation_Log_Mass_Msun_With
              (Bs, V.Line_Dispersion, 10.0, 1000.0);
         begin
            Close ("virial factor", F.Value - D.Value, 0.5 - 0.65, 1.0e-9);
         end;
      end if;
   end;
   Ada.Text_IO.Put_Line ("replay virial ok:" & Count'Image & " checks");
   if Failed then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Replay_Virial;
