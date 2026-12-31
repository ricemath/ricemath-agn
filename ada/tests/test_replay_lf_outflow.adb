with Ada.Command_Line;
with Ada.Text_IO;
with Ricemath_Agn;           use Ricemath_Agn;
with Ricemath_Agn.Lf;
with Ricemath_Agn.Lf.Forms;
with Ricemath_Agn.Outflow;
with Ricemath_Agn.Outflow.Forms;
with Ricemath_Agn.Settings;
with Ricemath_Agn.Uncertain;

--  Replays tests/data/lf.tsv and tests/data/outflow.tsv (read in place) at the
--  tolerance of the Rust tests (value 1e-12, gradient 1e-9, profile and
--  Gaussian velocities 1e-11), and checks one invalid input for each function.
procedure Test_Replay_Lf_Outflow is
   package Cfg renames Ricemath_Agn.Settings;
   package Unc renames Ricemath_Agn.Uncertain;
   Tab    : constant Character := Character'Val (9);
   Failed : Boolean := False;
   Count  : Natural := 0;

   function Field (Line : String; N : Positive; Sep : Character := Tab) return String is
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

   function Num (Text : String) return Real is (Real'Value (Text));

   function Count_Of (Text : String) return Natural is
      N : Natural := (if Text'Length = 0 then 0 else 1);
   begin
      for C of Text loop
         if C = ';' then
            N := N + 1;
         end if;
      end loop;
      return N;
   end Count_Of;

   function List (Text : String) return Unc.Real_Array is
      R : Unc.Real_Array (1 .. Count_Of (Text));
   begin
      for I in R'Range loop
         R (I) := Num (Field (Text, I, ';'));
      end loop;
      return R;
   end List;

   procedure Note (Id, Message : String) is
   begin
      Failed := True;
      Ada.Text_IO.Put_Line ("FAIL " & Id & ": " & Message);
   end Note;

   procedure Check (Id : String; Got, Want : Real; Tol : Real := 1.0e-12) is
   begin
      if abs (Got - Want) > Tol * abs (Want) then
         Note (Id, "got" & Got'Image & " want" & Want'Image);
      end if;
      Count := Count + 1;
   end Check;

   --  The gradient of the Rust test: 1e-9 of the entry, or 1e-3 of the largest.
   procedure Check_Gradient (Id : String; Got : Unc.Uncertain_Result; Want : Unc.Real_Array) is
      Big : Real := 0.0;
   begin
      for W of Want loop
         Big := Real'Max (Big, abs W);
      end loop;
      for I in Want'Range loop
         if abs (Got.Gradient (I) - Want (I))
           > 1.0e-9 * Real'Max (abs Want (I), Big * 1.0e-3)
         then
            Note (Id, "gradient" & I'Image & Got.Gradient (I)'Image & " want" & Want (I)'Image);
         end if;
      end loop;
      Count := Count + 1;
   end Check_Gradient;

   function Zeros (N : Positive) return Unc.Real_Array is ([1 .. N => 0.0]);

   procedure Check_Result (Id : String; R : Result; Want : Real) is
   begin
      if Is_Ok (R) then
         Check (Id, R.Value, Want);
      else
         Note (Id, Str (R.Reason));
      end if;
   end Check_Result;

   procedure Replay_Lf is
      File : Ada.Text_IO.File_Type;
      First : Boolean := True;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../../tests/data/lf.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Name : constant String := Field (Line, 1);
            A    : constant Unc.Real_Array := (if First then [1 => 0.0] else List (Field (Line, 2)));
            P    : Unc.Uncertain_Result;
            R    : Result;
         begin
            if First then
               First := False;
            elsif Line'Length > 0 then
               if Name = "double_power_law_per_dex" then
                  R := Lf.Double_Power_Law_Per_Dex (A (1), A (2), A (3), A (4), A (5));
                  P := Lf.Forms.Double_Power_Law_Per_Dex_Propagate (A, Zeros (5));
               elsif Name = "double_power_law_per_mag" then
                  R := Lf.Double_Power_Law_Per_Mag (A (1), A (2), A (3), A (4), A (5));
                  P := Lf.Forms.Double_Power_Law_Per_Mag_Propagate (A, Zeros (5));
               elsif Name = "bolometric_lf_per_dex_mpc3" then
                  R := Lf.Bolometric_Lf_Per_Dex_Mpc3 (A (1), A (2));
                  P := Lf.Forms.Bolometric_Lf_Per_Dex_Mpc3_Propagate (A, Zeros (2));
               else
                  R := Lf.Xray_Lf_Per_Dex_Mpc3 (A (1), A (2));
                  P := Lf.Forms.Xray_Lf_Per_Dex_Mpc3_Propagate (A, Zeros (2));
               end if;
               Check_Result (Name, R, Num (Field (Line, 3)));
               if P.Status = Ok then
                  Check_Gradient (Name, P, List (Field (Line, 4)));
                  declare
                     Sd : constant Real := Num (Field (Line, 5));
                  begin
                     if abs (P.Std_Dev - Sd) > 1.0e-8 * abs Sd then
                        Note (Name, "set_sd");
                     end if;
                  end;
               else
                  Note (Name, "propagate: " & Str (P.Reason));
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
   end Replay_Lf;

   procedure Use_Set (S : in out Cfg.Settings; Key, Name : String) is
      D : constant Cfg.Config_Result := Cfg.Set_Named (S, Key, Name);
   begin
      if not Cfg.Is_Ok (D) then
         Note (Name, "the set is not known");
      end if;
   end Use_Set;

   function Ends (S, Suffix : String) return Boolean is
     (S'Length >= Suffix'Length and then S (S'Last - Suffix'Length + 1 .. S'Last) = Suffix);

   pragma Annotate (Gnatcheck, Exempt_On, "Metrics_Cyclomatic_Complexity",
                    "The outflow replay retains the established fixture dispatch and checks.");
   procedure Replay_Outflow is
      File  : Ada.Text_IO.File_Type;
      First : Boolean := True;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../../tests/data/outflow.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Kind : constant String := Field (Line, 1);
            Full : constant String := Field (Line, 2);
            Colon : Natural := 0;
         begin
            for I in Full'Range loop
               if Full (I) = ':' then
                  Colon := I;
               end if;
            end loop;
            if First then
               First := False;
            elsif Kind = "scalar" then
               declare
                  Base : constant String := (if Colon > 0 then Full (Full'First .. Colon - 1) else Full);
                  Key  : constant String := (if Colon > 0 then Full (Colon + 1 .. Full'Last) else "");
                  A    : constant Unc.Real_Array := List (Field (Line, 3));
                  Want : constant Real := Num (Field (Field (Line, 4), 1, ';'));
                  G    : constant Unc.Real_Array := List (Field (Line, 5));
                  S    : Cfg.Settings := Cfg.Default_Settings;
                  Dummy : Cfg.Config_Result;
                  R    : Result;
                  P    : Unc.Uncertain_Result;
               begin
                  if Base = "mass_balmer" then
                     declare
                        Halpha : constant Boolean := Ends (Key, "halpha");
                        L : constant Outflow.Gas_Mass_Line := (if Halpha then Outflow.Halpha else Outflow.Hbeta);
                     begin
                        Use_Set (S, (if Halpha then "gas_mass_halpha" else "gas_mass_hbeta"), Key);
                        R := Outflow.Ionised_Gas_Mass_Balmer_Msun (L, A (1), A (2), S);
                        P := Outflow.Forms.Ionised_Gas_Mass_Balmer_Msun_Propagate (L, A, Zeros (2), S => S);
                     end;
                  elsif Base = "mass_oiii" then
                     Use_Set (S, "gas_mass_oiii", Key);
                     R := Outflow.Ionised_Gas_Mass_Oiii_Msun (A (1), A (2), A (3), S);
                     P := Outflow.Forms.Ionised_Gas_Mass_Oiii_Msun_Propagate (A, Zeros (3), S => S);
                  elsif Base = "max_velocity" then
                     R := Outflow.Outflow_Max_Velocity_Km_S (A (1), A (2));
                     P := Outflow.Forms.Outflow_Max_Velocity_Km_S_Propagate (A, Zeros (2));
                  elsif Base = "rate" then
                     Dummy := Cfg.Set (S, "outflow_geometry_factor", (Num (Key), 0.0));
                     R := Outflow.Mass_Outflow_Rate_Msun_Yr (A (1), A (2), A (3), S);
                     P := Outflow.Forms.Mass_Outflow_Rate_Msun_Yr_Propagate (A, Zeros (3), S => S);
                  elsif Base = "kinetic_power" then
                     R := Outflow.Outflow_Kinetic_Power_Erg_S (A (1), A (2), A (3));
                     P := Outflow.Forms.Outflow_Kinetic_Power_Erg_S_Propagate (A, Zeros (3));
                  else
                     R := Outflow.Outflow_Momentum_Rate_Dyn (A (1), A (2));
                     P := Outflow.Forms.Outflow_Momentum_Rate_Dyn_Propagate (A, Zeros (2));
                  end if;
                  Check_Result (Full, R, Want);
                  if P.Status = Ok then
                     Check_Gradient (Full, P, G);
                  else
                     Note (Full, "propagate: " & Str (P.Reason));
                  end if;
               end;
            elsif Kind = "profile" then
               declare
                  A : constant Unc.Real_Array := List (Field (Line, 3));
                  N : constant Natural := A'Length / 2;
                  W : constant Unc.Real_Array := List (Field (Line, 4));
                  R : constant Outflow.Line_Velocities :=
                    Outflow.Profile_Velocities (A (1 .. N), A (N + 1 .. 2 * N));
               begin
                  if R.Status /= Ok then
                     Note ("profile", Str (R.Reason));
                  else
                     Check ("profile v05", R.V05_Km_S, W (1), 1.0e-11);
                     Check ("profile v10", R.V10_Km_S, W (2), 1.0e-11);
                     Check ("profile v50", R.V50_Km_S, W (3), 1.0e-11);
                     Check ("profile v90", R.V90_Km_S, W (4), 1.0e-11);
                     Check ("profile v95", R.V95_Km_S, W (5), 1.0e-11);
                  end if;
               end;
            elsif Kind = "gauss" then
               declare
                  A : constant Unc.Real_Array := List (Field (Line, 3));
                  W : constant Unc.Real_Array := List (Field (Line, 4));
                  C : Outflow.Gaussian_Components (1 .. A'Length / 3);
               begin
                  for I in C'Range loop
                     C (I) := (A (3 * I - 2), A (3 * I - 1), A (3 * I));
                  end loop;
                  declare
                     R : constant Outflow.Line_Velocities := Outflow.Gaussian_Sum_Velocities (C);
                  begin
                     if R.Status /= Ok then
                        Note ("gauss", Str (R.Reason));
                     else
                        Check ("gauss v05", R.V05_Km_S, W (1), 1.0e-11);
                        Check ("gauss v10", R.V10_Km_S, W (2), 1.0e-11);
                        Check ("gauss v50", R.V50_Km_S, W (3), 1.0e-11);
                        Check ("gauss v90", R.V90_Km_S, W (4), 1.0e-11);
                        Check ("gauss v95", R.V95_Km_S, W (5), 1.0e-11);
                     end if;
                  end;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
   end Replay_Outflow;
   pragma Annotate (Gnatcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   procedure Expect (Id : String; Status : Status_Kind; Arg, Want_Arg : String) is
   begin
      if Status /= Out_Of_Range or else Arg /= Want_Arg then
         Note (Id, "invalid input: argument " & Arg);
      end if;
      Count := Count + 1;
   end Expect;

   procedure Invalid_Inputs is
      Bad : constant Real := -1.0;
      Vol : constant Unc.Real_Array := [1.0, 2.0];
      E   : constant Unc.Real_Array (1 .. 0) := [];
   begin
      declare R : constant Result := Lf.Double_Power_Law_Per_Dex (1.0, 1.0, Bad, 1.0, 2.0); begin
         Expect ("dpl_dex", R.Status, Str (R.Argument), "phi_star"); end;
      declare R : constant Result := Lf.Double_Power_Law_Per_Mag (1.0, 1.0, Bad, 1.0, 2.0); begin
         Expect ("dpl_mag", R.Status, Str (R.Argument), "phi_star_per_mag"); end;
      declare R : constant Lf.Mag_Parameters := Lf.Double_Power_Law_Mag_Parameters (Bad, 1.0, 2.0); begin
         Expect ("mag_parameters", R.Status, Str (R.Argument), "phi_star_per_dex"); end;
      declare R : constant Result := Lf.Bolometric_Lf_Per_Dex_Mpc3 (45.0, Bad); begin
         Expect ("bolometric", R.Status, Str (R.Argument), "redshift"); end;
      declare R : constant Result := Lf.Xray_Lf_Per_Dex_Mpc3 (44.0, Bad); begin
         Expect ("xray_lf", R.Status, Str (R.Argument), "redshift"); end;
      declare R : constant Unc.Uncertain_Result := Lf.One_Over_Va_Density (Vol, 0.0); begin
         Expect ("one_over_va", R.Status, Str (R.Argument), "bin_width"); end;
      declare R : constant Unc.Uncertain_Result := Lf.One_Over_Va_Density (E, 1.0); begin
         Expect ("one_over_va empty", R.Status, Str (R.Argument), "accessible_volumes_mpc3"); end;
      declare R : constant Unc.Uncertain_Result := Lf.Binned_Density (0, Vol, Vol); begin
         Expect ("binned", R.Status, Str (R.Argument), "count"); end;
      declare R : constant Result := Lf.Irac_Agn_Selected (1.0, 2.0, 3.0, Bad); begin
         Expect ("irac", R.Status, Str (R.Argument), "flux_density_ch4"); end;
      declare R : constant Result := Outflow.Outflow_Max_Velocity_Km_S (10.0, Bad); begin
         Expect ("vmax", R.Status, Str (R.Argument), "sigma_km_s"); end;
      declare R : constant Result := Outflow.Ionised_Gas_Mass_Balmer_Msun (Outflow.Hbeta, Bad, 100.0); begin
         Expect ("balmer", R.Status, Str (R.Argument), "luminosity_erg_s"); end;
      declare R : constant Result := Outflow.Ionised_Gas_Mass_Oiii_Msun (1.0e43, Bad, 0.0); begin
         Expect ("oiii", R.Status, Str (R.Argument), "density_cm3"); end;
      declare R : constant Result := Outflow.Mass_Outflow_Rate_Msun_Yr (1.0e9, 100.0, Bad); begin
         Expect ("rate", R.Status, Str (R.Argument), "radius_kpc"); end;
      declare R : constant Result := Outflow.Outflow_Kinetic_Power_Erg_S (Bad, 100.0, 10.0); begin
         Expect ("power", R.Status, Str (R.Argument), "mass_rate_msun_yr"); end;
      declare R : constant Result := Outflow.Outflow_Momentum_Rate_Dyn (1.0, Bad); begin
         Expect ("momentum", R.Status, Str (R.Argument), "velocity_km_s"); end;
      declare R : constant Outflow.Line_Velocities := Outflow.Profile_Velocities ([1.0, 0.0], [1.0, 1.0]); begin
         Expect ("profile", R.Status, Str (R.Argument), "velocity_km_s"); end;
      declare
         C : constant Outflow.Gaussian_Components := [(1.0, 0.0, Bad)];
         R : constant Outflow.Line_Velocities := Outflow.Gaussian_Sum_Velocities (C);
      begin
         Expect ("gauss", R.Status, Str (R.Argument), "sigma_km_s");
      end;
   end Invalid_Inputs;

   procedure Estimators is
      R : constant Unc.Uncertain_Result := Lf.One_Over_Va_Density ([100.0, 200.0, 400.0], 2.0);
      B : constant Unc.Uncertain_Result := Lf.Binned_Density (9, [0.0, 1.0, 2.0], [10.0, 10.0, 10.0]);
      Yes : constant Result := Lf.Irac_Agn_Selected (1.0, 2.0, 4.0, 8.0);
      No  : constant Result := Lf.Irac_Agn_Selected (1.0, 1.0, 1.0, 1.0);
   begin
      Check ("one_over_va value", R.Value, (1.0 / 100.0 + 1.0 / 200.0 + 1.0 / 400.0) / 2.0, 1.0e-14);
      Check ("binned value", B.Value, 9.0 / 20.0, 1.0e-14);
      Check ("binned sd", B.Std_Dev, 3.0 / 20.0, 1.0e-14);
      Check ("irac yes", Yes.Value, 1.0, 1.0e-14);
      Check ("irac no", No.Value + 1.0, 1.0, 1.0e-14);
   end Estimators;
begin
   declare
      R : constant Outflow.Line_Velocities := Outflow.Profile_Velocities
        ([-271.3, 13.7, Real'Last], [0.137, 0.0, 0.713]);
      G : constant Outflow.Line_Velocities := Outflow.Gaussian_Sum_Velocities
        ([(2.713, Real'Last, 271.3)]);
   begin
      if R.Status = Ok then Failed := True; end if;
      if G.Status = Ok then Failed := True; end if;
   end;
   Replay_Lf;
   Replay_Outflow;
   Estimators;
   Invalid_Inputs;
   if Count = 0 or else Failed then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   else
      Ada.Text_IO.Put_Line ("replay lf and outflow ok:" & Count'Image & " checks");
   end if;
end Test_Replay_Lf_Outflow;
