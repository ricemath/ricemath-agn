with Ada.Command_Line;
with Ada.Text_IO;
with Ricemath_Agn;           use Ricemath_Agn;
with Ricemath_Agn.Eddington;
with Ricemath_Agn.Eddington.Forms;
with Ricemath_Agn.Radio;
with Ricemath_Agn.Radio.Forms;
with Ricemath_Agn.Scaling;
with Ricemath_Agn.Scaling.Forms;
with Ricemath_Agn.Settings;
with Ricemath_Agn.Uncertain;
with Ricemath_Agn.Xray;
with Ricemath_Agn.Xray.Forms;

--  Replays tests/data/{eddington,thin_disc,thin_disc_dimensionless,
--  xray_radio,scaling}.tsv (read in place) for every function of the modules
--  Eddington, Xray, Radio and Scaling: the plain value (1e-12 relative), and the gradient
--  and the standard deviation of the _Propagate form (1e-9, as the Rust
--  tests). Each function also has one invalid input that checks the status
--  and the argument name.
procedure Test_Replay_Forms is
   package Cfg renames Ricemath_Agn.Settings;
   package Unc renames Ricemath_Agn.Uncertain;
   package Ed renames Ricemath_Agn.Eddington;
   package Edf renames Ricemath_Agn.Eddington.Forms;
   package Xr renames Ricemath_Agn.Xray;
   package Xrf renames Ricemath_Agn.Xray.Forms;
   package Rd renames Ricemath_Agn.Radio;
   package Rdf renames Ricemath_Agn.Radio.Forms;
   package Sc renames Ricemath_Agn.Scaling;
   package Scf renames Ricemath_Agn.Scaling.Forms;

   --  The calibration set of the row (host_log_mass_msun, log_cavity_power_erg_s).
   Row_Key : Text := U ("-");

   Tab    : constant Character := Character'Val (9);
   Failed : Boolean := False;
   Count  : Natural := 0;

   procedure Fail (Message : String) is
   begin
      Failed := True;
      Ada.Text_IO.Put_Line ("FAIL " & Message);
   end Fail;

   function Field (Line : String; N : Positive; Sep : Character := Tab)
      return String
   is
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
   end Field;

   function List (Text : String) return Unc.Real_Array is
      N : Natural := 1;
   begin
      for C of Text loop
         if C = ';' then
            N := N + 1;
         end if;
      end loop;
      return V : Unc.Real_Array (1 .. N) do
         for I in V'Range loop
            V (I) := Real'Value (Field (Text, I, ';'));
         end loop;
      end return;
   end List;

   --  The plain call by name.
   pragma Annotate (Gnatcheck, Exempt_On, "Metrics_Cyclomatic_Complexity",
                    "The plain replay dispatcher retains one branch for each supported function.");
   function Plain (Name : String; V : Unc.Real_Array; S : Cfg.Settings)
      return Result is
     (if Name = "eddington_luminosity_erg_s" then
         Ed.Eddington_Luminosity_Erg_S (V (1), S)
      elsif Name = "eddington_luminosity_opacity_erg_s" then
         Ed.Eddington_Luminosity_Opacity_Erg_S (V (1), V (2), S)
      elsif Name = "electron_scattering_opacity_cm2_g" then
         Ed.Electron_Scattering_Opacity_Cm2_G (V (1), S)
      elsif Name = "eddington_ratio" then Ed.Eddington_Ratio (V (1), V (2), S)
      elsif Name = "accretion_rate_msun_yr" then
         Ed.Accretion_Rate_Msun_Yr (V (1), S)
      elsif Name = "eddington_accretion_rate_msun_yr" then
         Ed.Eddington_Accretion_Rate_Msun_Yr (V (1), S)
      elsif Name = "salpeter_time_yr" then Ed.Salpeter_Time_Yr (V (1), S)
      elsif Name = "mass_after_growth_msun" then
         Ed.Mass_After_Growth_Msun (V (1), V (2), V (3), S)
      elsif Name = "accretion_rate_thin_disc_msun_yr" then
         Ed.Accretion_Rate_Thin_Disc_Msun_Yr (V (1), V (2), V (3), S)
      elsif Name = "dimensionless_accretion_rate_thin_disc" then
         Ed.Dimensionless_Accretion_Rate_Thin_Disc (V (1), V (2), V (3), S)
      elsif Name = "power_law_band_ratio" then
         Xr.Power_Law_Band_Ratio (V (1), V (2), V (3), V (4), V (5))
      elsif Name = "xray_luminosity_erg_s" then
         Xr.Xray_Luminosity_Erg_S (V (1), V (2), V (3), V (4), S)
      elsif Name = "log_luminosity_2_10_kev_from_mir_erg_s" then
         Xr.Log_Luminosity_2_10_Kev_From_Mir_Erg_S (V (1), S)
      elsif Name = "radio_luminosity_w_hz" then
         Rd.Radio_Luminosity_W_Hz (V (1), V (2), V (3), V (4), S)
      elsif Name = "radio_loudness" then
         Rd.Radio_Loudness (V (1), V (2), V (3), V (4), V (5), S)
      elsif Name = "log_radio_core_luminosity_erg_s" then
         Rd.Log_Radio_Core_Luminosity_Erg_S (V (1), V (2), S)
      elsif Name = "log_mass_msun_from_fundamental_plane" then
         Rd.Log_Mass_Msun_From_Fundamental_Plane (V (1), V (2), S)
      elsif Name = "log_cavity_power_erg_s" then
         Rd.Log_Cavity_Power_Erg_S (Str (Row_Key), V (1))
      elsif Name = "host_log_mass_msun" then
         Sc.Host_Log_Mass_Msun (Str (Row_Key), V (1))
      elsif Name = "sphere_of_influence_radius_pc" then
         Sc.Sphere_Of_Influence_Radius_Pc (V (1), V (2), S)
      elsif Name = "sphere_of_influence_angle_arcsec" then
         Sc.Sphere_Of_Influence_Angle_Arcsec (V (1), V (2), V (3), S)
      elsif Name = "log_mass_msun_from_velocity_dispersion" then
         Sc.Log_Mass_Msun_From_Velocity_Dispersion (V (1), S)
      elsif Name = "log_mass_msun_from_bulge_mass" then
         Sc.Log_Mass_Msun_From_Bulge_Mass (V (1), S)
      elsif Name = "log_mass_msun_from_bulge_luminosity_k" then
         Sc.Log_Mass_Msun_From_Bulge_Luminosity_K (V (1), S)
      elsif Name = "log_mass_msun_from_bulge_luminosity_v" then
         Sc.Log_Mass_Msun_From_Bulge_Luminosity_V (V (1), S)
      else Sc.Log_Mass_Msun_From_Stellar_Mass (V (1), S));
   pragma Annotate (Gnatcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   --  The _Propagate call by name.
   pragma Annotate (Gnatcheck, Exempt_On, "Metrics_Cyclomatic_Complexity",
                    "The uncertainty replay dispatcher retains one branch for each supported function.");
   function Prop
     (Name : String; V, SD : Unc.Real_Array; S : Cfg.Settings)
      return Unc.Uncertain_Result is
     (if Name = "eddington_luminosity_erg_s" then
         Edf.Eddington_Luminosity_Erg_S_Propagate (V, SD, S => S)
      elsif Name = "eddington_luminosity_opacity_erg_s" then
         Edf.Eddington_Luminosity_Opacity_Erg_S_Propagate (V, SD, S => S)
      elsif Name = "electron_scattering_opacity_cm2_g" then
         Edf.Electron_Scattering_Opacity_Cm2_G_Propagate (V, SD, S => S)
      elsif Name = "eddington_ratio" then
         Edf.Eddington_Ratio_Propagate (V, SD, S => S)
      elsif Name = "accretion_rate_msun_yr" then
         Edf.Accretion_Rate_Msun_Yr_Propagate (V, SD, S => S)
      elsif Name = "eddington_accretion_rate_msun_yr" then
         Edf.Eddington_Accretion_Rate_Msun_Yr_Propagate (V, SD, S => S)
      elsif Name = "salpeter_time_yr" then
         Edf.Salpeter_Time_Yr_Propagate (V, SD, S => S)
      elsif Name = "mass_after_growth_msun" then
         Edf.Mass_After_Growth_Msun_Propagate (V, SD, S => S)
      elsif Name = "accretion_rate_thin_disc_msun_yr" then
         Edf.Accretion_Rate_Thin_Disc_Msun_Yr_Propagate (V, SD, S => S)
      elsif Name = "dimensionless_accretion_rate_thin_disc" then
         Edf.Dimensionless_Accretion_Rate_Thin_Disc_Propagate (V, SD, S => S)
      elsif Name = "power_law_band_ratio" then
         Xrf.Power_Law_Band_Ratio_Propagate (V, SD)
      elsif Name = "xray_luminosity_erg_s" then
         Xrf.Xray_Luminosity_Erg_S_Propagate (V, SD, S => S)
      elsif Name = "log_luminosity_2_10_kev_from_mir_erg_s" then
         Xrf.Log_Luminosity_2_10_Kev_From_Mir_Erg_S_Propagate (V, SD, S => S)
      elsif Name = "radio_luminosity_w_hz" then
         Rdf.Radio_Luminosity_W_Hz_Propagate (V, SD, S => S)
      elsif Name = "radio_loudness" then
         Rdf.Radio_Loudness_Propagate (V, SD, S => S)
      elsif Name = "log_radio_core_luminosity_erg_s" then
         Rdf.Log_Radio_Core_Luminosity_Erg_S_Propagate (V, SD, S => S)
      elsif Name = "log_mass_msun_from_fundamental_plane" then
         Rdf.Log_Mass_Msun_From_Fundamental_Plane_Propagate (V, SD, S => S)
      elsif Name = "log_cavity_power_erg_s" then
         Rd.Log_Cavity_Power_Erg_S_Propagate (Str (Row_Key), V, SD)
      elsif Name = "host_log_mass_msun" then
         Sc.Host_Log_Mass_Msun_Propagate (Str (Row_Key), V, SD)
      elsif Name = "sphere_of_influence_radius_pc" then
         Scf.Sphere_Of_Influence_Radius_Pc_Propagate (V, SD, S => S)
      elsif Name = "sphere_of_influence_angle_arcsec" then
         Scf.Sphere_Of_Influence_Angle_Arcsec_Propagate (V, SD, S => S)
      elsif Name = "log_mass_msun_from_velocity_dispersion" then
         Scf.Log_Mass_Msun_From_Velocity_Dispersion_Propagate (V, SD, S => S)
      elsif Name = "log_mass_msun_from_bulge_mass" then
         Scf.Log_Mass_Msun_From_Bulge_Mass_Propagate (V, SD, S => S)
      elsif Name = "log_mass_msun_from_bulge_luminosity_k" then
         Scf.Log_Mass_Msun_From_Bulge_Luminosity_K_Propagate (V, SD, S => S)
      elsif Name = "log_mass_msun_from_bulge_luminosity_v" then
         Scf.Log_Mass_Msun_From_Bulge_Luminosity_V_Propagate (V, SD, S => S)
      else Scf.Log_Mass_Msun_From_Stellar_Mass_Propagate (V, SD, S => S));
   pragma Annotate (Gnatcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   procedure Set_Num (S : in out Cfg.Settings; Key : String; V, SD : Real) is
      Dummy : constant Cfg.Config_Result := Cfg.Set (S, Key, (V, SD));
   begin
      if not Cfg.Is_Ok (Dummy) then
         Fail ("setting " & Key);
      end if;
   end Set_Num;

   function Near (Got, Want, Tol, Floor : Real) return Boolean is
     (abs (Got - Want) <= Tol * Real'Max (abs Want, Floor));

   procedure Replay
     (Id, Name : String; V : Unc.Real_Array; S : Cfg.Settings;
      Want, Grad, SD : String)
   is
      Zero : constant Unc.Real_Array (V'Range) := [others => 0.0];
      R    : constant Result := Plain (Name, V, S);
      P    : constant Unc.Uncertain_Result := Prop (Name, V, Zero, S);
      G    : constant Unc.Real_Array := List (Grad);
   begin
      Count := Count + 1;
      if not Is_Ok (R) or else not Unc.Is_Ok (P) then
         Fail (Id & " " & Name & ": " & Str (R.Reason) & Str (P.Reason));
         return;
      end if;
      if abs (R.Value - Real'Value (Want)) > 1.0e-12 * abs Real'Value (Want)
      then
         Fail (Id & " " & Name & " value" & R.Value'Image);
      end if;
      if not Near (P.Std_Dev, Real'Value (SD), 1.0e-9, 1.0e-3) then
         Fail (Id & " " & Name & " std_dev" & P.Std_Dev'Image);
      end if;
      for I in G'Range loop
         if not Near (P.Gradient (I), G (I), 1.0e-9, 1.0e-3) then
            Fail (Id & " " & Name & " gradient" & I'Image);
         end if;
      end loop;
   end Replay;

   function Is_Ours (Name : String) return Boolean is
     (Name in "eddington_luminosity_erg_s" | "eddington_luminosity_opacity_erg_s"
        | "electron_scattering_opacity_cm2_g" | "eddington_ratio"
        | "accretion_rate_msun_yr" | "eddington_accretion_rate_msun_yr"
        | "salpeter_time_yr" | "mass_after_growth_msun"
        | "accretion_rate_thin_disc_msun_yr"
        | "dimensionless_accretion_rate_thin_disc" | "power_law_band_ratio"
        | "xray_luminosity_erg_s"
        | "log_luminosity_2_10_kev_from_mir_erg_s"
        | "radio_luminosity_w_hz" | "radio_loudness"
        | "log_radio_core_luminosity_erg_s"
        | "log_mass_msun_from_fundamental_plane" | "log_cavity_power_erg_s"
        | "host_log_mass_msun" | "sphere_of_influence_radius_pc"
        | "sphere_of_influence_angle_arcsec");

   procedure Each_Line (Path : String; Row : not null access procedure (Line : String)) is
      File  : Ada.Text_IO.File_Type;
      First : Boolean := True;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if First then
               First := False;
            elsif Line'Length > 0 then
               Row (Line);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
   end Each_Line;

   procedure Eddington_Row (Line : String) is
      Name : constant String := Field (Line, 2);
      S    : Cfg.Settings := Cfg.Default_Settings;
      Set  : constant Unc.Real_Array := List (Field (Line, 3));
   begin
      if Is_Ours (Name) then
         Set_Num (S, "electron_mean_molecular_weight", Set (1), 0.1);
         Set_Num (S, "radiative_efficiency", Set (2), 0.02);
         Set_Num (S, "eddington_rate_efficiency", Set (3), 0.03);
         Replay (Field (Line, 1), Name, List (Field (Line, 4)), S,
                 Field (Line, 5), Field (Line, 6), Field (Line, 7));
      end if;
   end Eddington_Row;

   procedure Thin_Row (Line : String) is
      S : Cfg.Settings := Cfg.Default_Settings;
   begin
      Set_Num (S, "thin_disc_rate.coefficient", 2.6, 0.2);
      Set_Num (S, "thin_disc_rate.luminosity_exponent", 1.5, 0.05);
      Set_Num (S, "thin_disc_rate.mass_exponent", -1.0, 0.03);
      Set_Num (S, "thin_disc_rate.reference_luminosity", 1.0e45, 1.0e44);
      Set_Num (S, "thin_disc_rate.reference_mass", 1.0e8, 1.0e7);
      Replay (Field (Line, 1), "accretion_rate_thin_disc_msun_yr",
              [Real'Value (Field (Line, 2)), Real'Value (Field (Line, 3)),
               Real'Value (Field (Line, 4))], S,
              Field (Line, 5), Field (Line, 6), Field (Line, 7));
   end Thin_Row;

   procedure Dimensionless_Row (Line : String) is
      S : Cfg.Settings := Cfg.Default_Settings;
   begin
      Set_Num (S, "thin_disc_dimensionless_rate.coefficient", 20.1, 1.5);
      Set_Num (S, "thin_disc_dimensionless_rate.luminosity_exponent", 1.5, 0.05);
      Set_Num (S, "thin_disc_dimensionless_rate.mass_exponent", -2.0, 0.03);
      Set_Num (S, "thin_disc_dimensionless_rate.reference_luminosity", 1.0e44, 1.0e43);
      Set_Num (S, "thin_disc_dimensionless_rate.reference_mass", 1.0e7, 1.0e6);
      Replay (Field (Line, 1), "dimensionless_accretion_rate_thin_disc",
              [Real'Value (Field (Line, 2)), Real'Value (Field (Line, 3)),
               Real'Value (Field (Line, 4))], S,
              Field (Line, 5), Field (Line, 6), Field (Line, 7));
   end Dimensionless_Row;

   procedure Xray_Row (Line : String) is
      Name : constant String := Field (Line, 1);
      S    : Cfg.Settings := Cfg.Default_Settings;
   begin
      if Is_Ours (Name) then
         Row_Key := U (Field (Line, 2));
         if Name = "log_luminosity_2_10_kev_from_mir_erg_s"
           and then Field (Line, 2) /= "-"
         then
            declare
               Dummy : constant Cfg.Config_Result :=
                 Cfg.Set_Named (S, "xray_mir", Field (Line, 2));
            begin
               if not Cfg.Is_Ok (Dummy) then
                  Fail ("set " & Field (Line, 2));
               end if;
            end;
         end if;
         Replay (Name, Name, List (Field (Line, 3)), S,
                 Field (Line, 4), Field (Line, 5), Field (Line, 6));
      end if;
   end Xray_Row;

   --  Each default-set function equals the form with its set key.
   procedure Default_Sets_Are_Their_Keys is
      S : constant Cfg.Settings := Cfg.Default_Settings;
      procedure Same (Name, Key : String; X : Real) is
         A : constant Result := Plain (Name, [X], S);
         B : constant Result := Sc.Host_Log_Mass_Msun (Key, X);
         P : constant Unc.Uncertain_Result := Prop (Name, [X], [0.1 * X], S);
         Q : constant Unc.Uncertain_Result :=
           Sc.Host_Log_Mass_Msun_Propagate (Key, [X], [0.1 * X]);
      begin
         Count := Count + 1;
         if not Is_Ok (A) or else not Is_Ok (B) or else A.Value /= B.Value
           or else P.Std_Dev /= Q.Std_Dev
         then
            Fail ("default set of " & Name);
         end if;
      end Same;
   begin
      Row_Key := U ("-");
      Same ("log_mass_msun_from_velocity_dispersion", "kh13_msigma", 180.0);
      Same ("log_mass_msun_from_bulge_mass", "kh13_mbulge", 3.0e10);
      Same ("log_mass_msun_from_bulge_luminosity_k", "kh13_mlk", 4.0e10);
      Same ("log_mass_msun_from_bulge_luminosity_v", "mm13_ml_early", 5.0e10);
      Same ("log_mass_msun_from_stellar_mass", "rv15_mbh_mstar_agn", 6.0e10);
   end Default_Sets_Are_Their_Keys;

   --  The set arguments, the _With and the _Budget forms of radio and scaling.
   procedure Set_Forms is
      S  : constant Cfg.Settings := Cfg.Default_Settings;
      A  : constant Result := Rdf.Radio_Loudness_With (S, 0.01, 5.0, 0.0, -0.5, 0.001);
      B  : constant Result := Rd.Radio_Loudness (0.01, 5.0, 0.0, -0.5, 0.001);
      Bs : constant Result := Sc.Host_Log_Mass_Msun ("no_such_set", 200.0);
      Cs : constant Unc.Uncertain_Result :=
        Rd.Log_Cavity_Power_Erg_S_U ("no_such_set", Unc.Exact (40.0));
      Hb : constant Unc.Budget_Result :=
        Sc.Host_Log_Mass_Msun_Budget ("kh13_msigma", (200.0, 10.0));
      Cb : constant Unc.Budget_Result :=
        Rd.Log_Cavity_Power_Erg_S_Budget ("cavagnolo10_14", (40.0, 0.1));
      Rb : constant Unc.Budget_Result :=
        Rdf.Log_Radio_Core_Luminosity_Erg_S_Budget (Unc.Exact (40.0), (8.0, 0.1));
      Mb : constant Unc.Budget_Result :=
        Rdf.Log_Mass_Msun_From_Fundamental_Plane_Budget (Unc.Exact (38.0), (40.0, 0.1));
      Bad : constant Unc.Budget_Result :=
        Sc.Host_Log_Mass_Msun_Budget ("kh13_msigma", Unc.Exact (-3.0));
      Sw : constant Result := Scf.Sphere_Of_Influence_Radius_Pc_With (S, 1.0e8, 200.0);
      Sp : constant Result := Sc.Sphere_Of_Influence_Radius_Pc (1.0e8, 200.0);

      function Parts_Ok (Bd : Unc.Budget_Result) return Boolean is
        (Bd.Status = Ok and then Bd.From_Inputs > 0.0
         and then Bd.Total >= Bd.Scatter
         and then abs (Bd.Total * Bd.Total - Bd.From_Inputs * Bd.From_Inputs
                       - Bd.From_Settings * Bd.From_Settings
                       - Bd.Scatter * Bd.Scatter) <= 1.0e-9 * Bd.Total * Bd.Total);
   begin
      Count := Count + 1;
      if A.Value /= B.Value or else Sw.Value /= Sp.Value then
         Fail ("the _With form differs from the plain form");
      end if;
      if Bs.Status /= Out_Of_Range or else Str (Bs.Argument) /= "set"
        or else Cs.Status /= Out_Of_Range or else Str (Cs.Argument) /= "set"
      then
         Fail ("an unknown set key is not named");
      end if;
      if not Parts_Ok (Hb) or else not Parts_Ok (Cb) or else not Parts_Ok (Rb)
        or else not Parts_Ok (Mb)
      then
         Fail ("budget parts of radio and scaling");
      end if;
      if Bad.Status /= Out_Of_Range or else Str (Bad.Argument) /= "host_property" then
         Fail ("budget of a bad host property");
      end if;
   end Set_Forms;

   --  One invalid input for each function: status and argument name.
   procedure Invalid (Name, Argument : String; V : Unc.Real_Array) is
      S  : constant Cfg.Settings := Cfg.Default_Settings;
      R  : constant Result := Plain (Name, V, S);
      P  : constant Unc.Uncertain_Result :=
        Prop (Name, V, [1 .. V'Length => 0.0], S);
      Bad_SD : Unc.Real_Array (1 .. V'Length) := [others => 0.0];
   begin
      if R.Status /= Out_Of_Range or else Str (R.Argument) /= Argument then
         Fail ("invalid input of " & Name);
      end if;
      if P.Status /= Out_Of_Range or else Str (P.Argument) /= Argument then
         Fail ("invalid input of " & Name & " (propagate)");
      end if;
      Bad_SD (1) := -1.0;
      declare
         Q : constant Unc.Uncertain_Result := Prop (Name, V, Bad_SD, S);
      begin
         null;
         if Q.Status /= Out_Of_Range and then Q.Status /= Bad_Std_Dev then
            Fail ("bad std_dev of " & Name);
         end if;
      end;
   end Invalid;

   procedure Bad_Std_Dev_Is_Named is
      Good : constant Unc.Real_Array := [1.0e8];
      Q    : constant Unc.Uncertain_Result :=
        Edf.Eddington_Luminosity_Erg_S_Propagate (Good, [-1.0]);
      C    : constant Unc.Uncertain_Result :=
        Edf.Eddington_Ratio_Propagate
          ([1.0e45, 1.0e7], [0.0, 0.0],
           Correlation => [[1.0, 0.5], [0.4, 1.0]]);
   begin
      if Q.Status /= Bad_Std_Dev or else Str (Q.Argument) /= "mass_msun" then
         Fail ("bad std_dev is not named");
      end if;
      if C.Status /= Bad_Correlation then
         Fail ("bad correlation is not found");
      end if;
   end Bad_Std_Dev_Is_Named;

   procedure With_And_Budget is
      S : constant Cfg.Settings := Cfg.Default_Settings;
      A : constant Result := Edf.Eddington_Ratio_With (S, 1.0e45, 1.0e7);
      B : constant Result := Ed.Eddington_Ratio (1.0e45, 1.0e7);
      Bd : constant Unc.Budget_Result :=
        Edf.Accretion_Rate_Thin_Disc_Msun_Yr_Budget
          (Unc.Exact (1.0e45), (1.0e8, 1.0e7), Unc.Exact (1.0));
      Bad : constant Unc.Budget_Result :=
        Edf.Dimensionless_Accretion_Rate_Thin_Disc_Budget
          (Unc.Exact (1.0e44), Unc.Exact (-1.0), Unc.Exact (1.0));
   begin
      if A.Value /= B.Value then
         Fail ("the _With form differs from the plain form");
      end if;
      if Bd.Status /= Ok or else Bd.Total < Bd.From_Inputs
        or else abs (Bd.Total * Bd.Total - Bd.From_Inputs * Bd.From_Inputs
                     - Bd.From_Settings * Bd.From_Settings
                     - Bd.Scatter * Bd.Scatter) > 1.0e-9 * Bd.Total * Bd.Total
        or else Bd.From_Inputs <= 0.0
      then
         Fail ("budget parts");
      end if;
      if Bad.Status /= Out_Of_Range or else Str (Bad.Argument) /= "mass_msun" then
         Fail ("budget of a bad input");
      end if;
   end With_And_Budget;
begin
   Each_Line ("../../tests/data/eddington.tsv", Eddington_Row'Access);
   Each_Line ("../../tests/data/thin_disc.tsv", Thin_Row'Access);
   Each_Line ("../../tests/data/thin_disc_dimensionless.tsv", Dimensionless_Row'Access);
   Each_Line ("../../tests/data/xray_radio.tsv", Xray_Row'Access);
   Each_Line ("../../tests/data/scaling.tsv", Xray_Row'Access);
   if Count < 40 then
      Fail ("too few rows replayed:" & Count'Image);
   end if;
   Invalid ("eddington_luminosity_erg_s", "mass_msun", [-1.0]);
   Invalid ("eddington_luminosity_opacity_erg_s", "opacity_cm2_g", [1.0, 0.0]);
   Invalid ("electron_scattering_opacity_cm2_g", "hydrogen_mass_fraction", [1.5]);
   Invalid ("eddington_ratio", "mass_msun", [1.0e45, 0.0]);
   Invalid ("accretion_rate_msun_yr", "luminosity_bol_erg_s", [0.0]);
   Invalid ("eddington_accretion_rate_msun_yr", "mass_msun", [-5.0]);
   Invalid ("salpeter_time_yr", "eddington_ratio", [0.0]);
   Invalid ("mass_after_growth_msun", "time_yr", [1.0e6, 1.0, -1.0]);
   Invalid ("accretion_rate_thin_disc_msun_yr", "cos_inclination", [1.0e45, 1.0e8, 1.5]);
   Invalid ("dimensionless_accretion_rate_thin_disc", "mass_msun", [1.0e44, -1.0, 0.5]);
   Invalid ("power_law_band_ratio", "from_high_kev", [1.8, 2.0, 1.0, 0.5, 2.0]);
   Invalid ("xray_luminosity_erg_s", "luminosity_distance_mpc", [1.0e-12, -1.0, 0.1, 1.8]);
   Invalid ("log_luminosity_2_10_kev_from_mir_erg_s", "log_luminosity_12um_erg_s", [Plus_Infinity]);
   Row_Key := U ("kh13_msigma");
   Invalid ("host_log_mass_msun", "host_property", [-3.0]);
   Row_Key := U ("cavagnolo10_14");
   Invalid ("log_cavity_power_erg_s", "log_radio_luminosity_erg_s", [Plus_Infinity]);
   Row_Key := U ("-");
   Invalid ("radio_luminosity_w_hz", "luminosity_distance_mpc", [1.0, -1.0, 0.1, -0.7]);
   Invalid ("radio_loudness", "frequency_ghz", [0.01, 0.0, 0.1, -0.7, 0.001]);
   Invalid ("log_radio_core_luminosity_erg_s", "log_mass_msun", [40.0, Plus_Infinity]);
   Invalid ("log_mass_msun_from_fundamental_plane", "log_radio_core_luminosity_erg_s",
            [Plus_Infinity, 40.0]);
   Invalid ("log_mass_msun_from_velocity_dispersion", "velocity_dispersion_km_s", [-1.0]);
   Invalid ("log_mass_msun_from_bulge_mass", "bulge_mass_msun", [0.0]);
   Invalid ("log_mass_msun_from_bulge_luminosity_k", "luminosity_k_lsun", [-1.0]);
   Invalid ("log_mass_msun_from_bulge_luminosity_v", "luminosity_v_lsun", [-1.0]);
   Invalid ("log_mass_msun_from_stellar_mass", "stellar_mass_msun", [-1.0]);
   Invalid ("sphere_of_influence_radius_pc", "mass_msun", [-1.0, 200.0]);
   Invalid ("sphere_of_influence_angle_arcsec", "mass_msun", [-1.0, 200.0, 10.0]);
   Default_Sets_Are_Their_Keys;
   Set_Forms;
   Bad_Std_Dev_Is_Named;
   With_And_Budget;
   if Failed then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   else
      Ada.Text_IO.Put_Line ("replay forms ok:" & Count'Image & " rows");
   end if;
end Test_Replay_Forms;
