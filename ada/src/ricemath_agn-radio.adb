with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Agn.Exact_Sets;

package body Ricemath_Agn.Radio is

   use Ada.Numerics.Long_Elementary_Functions;

   Pc_Per_Mpc : constant Real := 1.0e6;   --  exact
   Jy_Factor  : constant Real := 1.0e-13; --  exact; two factors give 1 Jy in W/m^2/Hz

   Cavity_Names : constant String :=
     "intercept,slope,log_reference_x,log_reference_y";
   Cavity_Field : constant String := "cavity_power_radio";

   function Sm (S : Cfg; Name : String) return Ricemath_Agn.Settings.Measured is
     (Ricemath_Agn.Settings.Get (S, Name).Value);

   function Core_Lum (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      F      : constant Real := V (1);
      D      : constant Real := V (2);
      Z      : constant Real := V (3);
      A      : constant Real := V (4);
      Parsec : constant Ricemath_Agn.Settings.Measured := Sm (S, "constants.parsec");
      D_M    : constant Real := D * Pc_Per_Mpc * Parsec.V;
      K      : constant Real := (1.0 + Z) ** (-(1.0 + A));
      Value  : constant Real :=
        4.0 * Ada.Numerics.Pi * D_M * D_M * (F * Jy_Factor * Jy_Factor) * K;
      Terms  : Unc.Set_Terms := Unc.No_Terms;
   begin
      Terms (1) := (Parsec.SD, 2.0 * Value / Parsec.V);
      return (Value => Value,
              Grad => [Value / F, 2.0 * Value / D,
                       -(1.0 + A) * Value / (1.0 + Z),
                       -Value * Unc.Log1p (Z), 0.0],
              Sets => Terms);
   end Core_Lum;

   function Core_Loud (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      Sr    : constant Real := V (1);
      Nu    : constant Real := V (2);
      Z     : constant Real := V (3);
      A     : constant Real := V (4);
      S25   : constant Real := V (5);
      Nu_R  : constant Ricemath_Agn.Settings.Measured :=
        Sm (S, "radio_loudness_frequency_ghz");
      Q     : constant Real := Nu_R.V / ((1.0 + Z) * Nu);
      Value : constant Real := Sr * (Q ** A) / S25;
      Terms : Unc.Set_Terms := Unc.No_Terms;
   begin
      Terms (1) := (Nu_R.SD, A * Value / Nu_R.V);
      return (Value => Value,
              Grad => [Value / Sr, -A * Value / Nu, -A * Value / (1.0 + Z),
                       Value * Log (Q), -Value / S25],
              Sets => Terms);
   end Core_Loud;

   --  Value of a plane of the field Field: ry + intercept + m1 d1 + m2 d2.
   function Plane (S : Cfg; Field : String; V : Unc.Real_Array) return Unc.Core is
      function C (N : String) return Ricemath_Agn.Settings.Measured is
        (Sm (S, Field & "." & N));
      I  : constant Ricemath_Agn.Settings.Measured := C ("intercept");
      M1 : constant Ricemath_Agn.Settings.Measured := C ("slope_1");
      M2 : constant Ricemath_Agn.Settings.Measured := C ("slope_2");
      R1 : constant Ricemath_Agn.Settings.Measured := C ("log_reference_1");
      R2 : constant Ricemath_Agn.Settings.Measured := C ("log_reference_2");
      Ry : constant Ricemath_Agn.Settings.Measured := C ("log_reference_y");
      D1 : constant Real := V (1) - R1.V;
      D2 : constant Real := V (2) - R2.V;
      Terms : Unc.Set_Terms := Unc.No_Terms;
   begin
      Terms (1) := (I.SD, 1.0);
      Terms (2) := (M1.SD, D1);
      Terms (3) := (M2.SD, D2);
      Terms (4) := (R1.SD, -M1.V);
      Terms (5) := (R2.SD, -M2.V);
      Terms (6) := (Ry.SD, 1.0);
      return (Value => Ry.V + I.V + M1.V * D1 + M2.V * D2,
              Grad => [M1.V, M2.V, others => 0.0], Sets => Terms);
   end Plane;

   function Core_Core (S : Cfg; V : Unc.Real_Array) return Unc.Core is
     (Plane (S, "fundamental_plane_radio", V));

   function Core_Mass (S : Cfg; V : Unc.Real_Array) return Unc.Core is
     (Plane (S, "fundamental_plane_mass", V));

   function Core_Cavity (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      I     : constant Ricemath_Agn.Settings.Measured := Sm (S, Cavity_Field & ".intercept");
      M     : constant Ricemath_Agn.Settings.Measured := Sm (S, Cavity_Field & ".slope");
      Rx    : constant Ricemath_Agn.Settings.Measured := Sm (S, Cavity_Field & ".log_reference_x");
      Ry    : constant Ricemath_Agn.Settings.Measured := Sm (S, Cavity_Field & ".log_reference_y");
      Dx    : constant Real := V (1) - Rx.V;
      Terms : Unc.Set_Terms := Unc.No_Terms;
   begin
      Terms (1) := (I.SD, 1.0);
      Terms (2) := (M.SD, Dx);
      Terms (3) := (Rx.SD, -M.V);
      Terms (4) := (Ry.SD, 1.0);
      return (Value => Ry.V + I.V + M.V * Dx,
              Grad => [1 => M.V, others => 0.0], Sets => Terms);
   end Core_Cavity;

   function Lim_Lum return Unc.Limit_Array is
     ([Unc.Above_Zero ("flux_density_jy"),
       Unc.Above_Zero ("luminosity_distance_mpc"), Unc.From_Zero ("redshift"),
       Unc.Any_Finite ("spectral_index")]);
   function Lim_Loud return Unc.Limit_Array is
     ([Unc.Above_Zero ("flux_density_radio_jy"),
       Unc.Above_Zero ("frequency_ghz"), Unc.From_Zero ("redshift"),
       Unc.Any_Finite ("spectral_index"),
       Unc.Above_Zero ("flux_density_2500_jy")]);
   function Lim_Core return Unc.Limit_Array is
     ([Unc.Any_Finite ("log_luminosity_2_10_kev_erg_s"),
       Unc.Any_Finite ("log_mass_msun")]);
   function Lim_Mass return Unc.Limit_Array is
     ([Unc.Any_Finite ("log_radio_core_luminosity_erg_s"),
       Unc.Any_Finite ("log_luminosity_2_10_kev_erg_s")]);
   function Lim_Cavity return Unc.Limit_Array is
     ([Unc.Any_Finite ("log_radio_luminosity_erg_s")]);

   function Radio_Luminosity_W_Hz
     (Flux_Density_Jy, Luminosity_Distance_Mpc, Redshift, Spectral_Index : Real;
      S : Cfg := Ricemath_Agn.Settings.Current_Default) return Result is
     (Unc.Plain (S, Lim_Lum,
                 [Flux_Density_Jy, Luminosity_Distance_Mpc, Redshift,
                  Spectral_Index], Core_Lum'Access, "radio_luminosity_w_hz"));

   function Radio_Loudness
     (Flux_Density_Radio_Jy, Frequency_Ghz, Redshift, Spectral_Index,
      Flux_Density_2500_Jy : Real;
      S : Cfg := Ricemath_Agn.Settings.Current_Default) return Result is
     (Unc.Plain (S, Lim_Loud,
                 [Flux_Density_Radio_Jy, Frequency_Ghz, Redshift,
                  Spectral_Index, Flux_Density_2500_Jy], Core_Loud'Access,
                 "radio_loudness"));

   function Log_Radio_Core_Luminosity_Erg_S
     (Log_Luminosity_2_10_Kev_Erg_S, Log_Mass_Msun : Real;
      S : Cfg := Ricemath_Agn.Settings.Current_Default) return Result is
     (Unc.Plain (S, Lim_Core, [Log_Luminosity_2_10_Kev_Erg_S, Log_Mass_Msun],
                 Core_Core'Access, "log_radio_core_luminosity_erg_s"));

   function Log_Mass_Msun_From_Fundamental_Plane
     (Log_Radio_Core_Luminosity_Erg_S, Log_Luminosity_2_10_Kev_Erg_S : Real;
      S : Cfg := Ricemath_Agn.Settings.Current_Default) return Result is
     (Unc.Plain (S, Lim_Mass,
                 [Log_Radio_Core_Luminosity_Erg_S,
                  Log_Luminosity_2_10_Kev_Erg_S], Core_Mass'Access,
                 "log_mass_msun_from_fundamental_plane"));

   --  The settings with the cavity set Key, or Ok = False for an unknown key.
   procedure Cavity_Settings (Key : String; S : out Cfg; Ok : out Boolean) is
   begin
      S := Ricemath_Agn.Settings.Default_Settings;
      Ok := Ricemath_Agn.Settings.Is_Ok
        (Ricemath_Agn.Settings.Set_Named (S, Cavity_Field, Key));
   end Cavity_Settings;

   function Bad_Set return Unc.Uncertain_Result is
      F : constant Result := Failure (Out_Of_Range, "set");
   begin
      return (Status => Out_Of_Range, Argument => F.Argument,
              Reason => F.Reason, others => <>);
   end Bad_Set;

   function Log_Cavity_Power_Erg_S
     (Set : String; Log_Radio_Luminosity_Erg_S : Real) return Result
   is
      S  : Cfg;
      Ok : Boolean;
   begin
      Cavity_Settings (Set, S, Ok);
      if not Ok then
         return Failure (Out_Of_Range, "set");
      end if;
      return Unc.Plain (S, Lim_Cavity, [Log_Radio_Luminosity_Erg_S],
                        Core_Cavity'Access, "log_cavity_power_erg_s");
   end Log_Cavity_Power_Erg_S;

   function Log_Cavity_Power_Erg_S_U
     (Set : String; Log_Radio_Luminosity_Erg_S : Unc.Measured)
      return Unc.Uncertain_Result
   is
      S  : Cfg;
      Ok : Boolean;
   begin
      Cavity_Settings (Set, S, Ok);
      if not Ok then
         return Bad_Set;
      end if;
      return Unc.From_Measured (S, Lim_Cavity, [Log_Radio_Luminosity_Erg_S],
                                Core_Cavity'Access, "log_cavity_power_erg_s");
   end Log_Cavity_Power_Erg_S_U;

   function Log_Cavity_Power_Erg_S_Propagate
     (Set : String; Values, Std_Devs : Unc.Real_Array;
      Correlation : Unc.Matrix := Unc.No_Correlation)
      return Unc.Uncertain_Result
   is
      S  : Cfg;
      Ok : Boolean;
   begin
      Cavity_Settings (Set, S, Ok);
      if not Ok then
         return Bad_Set;
      end if;
      return Unc.Propagate (S, Lim_Cavity, Values, Std_Devs, Correlation,
                            Core_Cavity'Access, "log_cavity_power_erg_s");
   end Log_Cavity_Power_Erg_S_Propagate;

   function Log_Cavity_Power_Erg_S_Budget
     (Set : String; Log_Radio_Luminosity_Erg_S : Unc.Measured)
      return Unc.Budget_Result
   is
      S  : Cfg;
      Ok : Boolean;
   begin
      Cavity_Settings (Set, S, Ok);
      if not Ok then
         declare
            F : constant Result := Failure (Out_Of_Range, "set");
         begin
            return (Status => Out_Of_Range, Argument => F.Argument,
                    Reason => F.Reason, others => <>);
         end;
      end if;
      declare
         Inputs : constant Unc.Measured_Array := [Log_Radio_Luminosity_Erg_S];
      begin
         return Unc.Make_Budget
           (Unc.From_Measured (S, Lim_Cavity, Inputs, Core_Cavity'Access,
                               "log_cavity_power_erg_s"),
            Unc.From_Measured
              (Ricemath_Agn.Exact_Sets.Exact_Field (S, Cavity_Field, Cavity_Names),
               Lim_Cavity, Inputs, Core_Cavity'Access, "log_cavity_power_erg_s"),
            Ricemath_Agn.Settings.Get (S, Cavity_Field & ".scatter").Value.V);
      end;
   end Log_Cavity_Power_Erg_S_Budget;

end Ricemath_Agn.Radio;
