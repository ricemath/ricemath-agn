with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Agn.Exact_Sets;

package body Ricemath_Agn.Scaling is

   use Ada.Numerics.Long_Elementary_Functions;

   M_Per_Km : constant Real := 1000.0;     --  exact
   Pc_Per_Mpc : constant Real := 1.0e6;    --  exact
   Arcsec_Per_Rad_Over_Pi : constant Real := 648_000.0;  --  exact: 180 * 3600

   Host_Field : constant String := "scaling_velocity_dispersion";
   Host_Names : constant String :=
     "zero_point,coefficient,mass_unit_msun,exponent,reference";

   function Sm (S : Cfg; Name : String) return Ricemath_Agn.Settings.Measured is
     (Ricemath_Agn.Settings.Get (S, Name).Value);

   --  The form of a set: zp + log10 (c u) + e log10 (x / r).
   function Host (S : Cfg; Field : String; V : Unc.Real_Array) return Unc.Core is
      Ln_10 : constant Real := Log (10.0);
      Zp    : constant Ricemath_Agn.Settings.Measured := Sm (S, Field & ".zero_point");
      Co    : constant Ricemath_Agn.Settings.Measured := Sm (S, Field & ".coefficient");
      Un    : constant Ricemath_Agn.Settings.Measured := Sm (S, Field & ".mass_unit_msun");
      E     : constant Ricemath_Agn.Settings.Measured := Sm (S, Field & ".exponent");
      R     : constant Ricemath_Agn.Settings.Measured := Sm (S, Field & ".reference");
      X     : constant Real := V (1);
      Lx    : constant Real := Log (X / R.V, 10.0);
      Terms : Unc.Set_Terms := Unc.No_Terms;
   begin
      Terms (1) := (Zp.SD, 1.0);
      Terms (2) := (Co.SD, 1.0 / (Co.V * Ln_10));
      Terms (3) := (Un.SD, 1.0 / (Un.V * Ln_10));
      Terms (4) := (E.SD, Lx);
      Terms (5) := (R.SD, -E.V / (R.V * Ln_10));
      return (Value => Zp.V + Log (Co.V * Un.V, 10.0) + E.V * Lx,
              Grad => [1 => E.V / (X * Ln_10), others => 0.0],
              Sets => Terms);
   end Host;

   function Core_Sigma (S : Cfg; V : Unc.Real_Array) return Unc.Core is
     (Host (S, "scaling_velocity_dispersion", V));
   function Core_Bulge_Mass (S : Cfg; V : Unc.Real_Array) return Unc.Core is
     (Host (S, "scaling_bulge_mass", V));
   function Core_Bulge_K (S : Cfg; V : Unc.Real_Array) return Unc.Core is
     (Host (S, "scaling_bulge_luminosity_k", V));
   function Core_Bulge_V (S : Cfg; V : Unc.Real_Array) return Unc.Core is
     (Host (S, "scaling_bulge_luminosity_v", V));
   function Core_Stellar (S : Cfg; V : Unc.Real_Array) return Unc.Core is
     (Host (S, "scaling_stellar_mass", V));

   function Core_Sphere_Radius (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      M       : constant Real := V (1);
      Sigma   : constant Real := V (2);
      Gm      : constant Ricemath_Agn.Settings.Measured :=
        Sm (S, "constants.solar_mass_parameter");
      Pc      : constant Ricemath_Agn.Settings.Measured := Sm (S, "constants.parsec");
      Sigma_Si : constant Real := Sigma * M_Per_Km;
      R       : constant Real := Gm.V * M / (Sigma_Si * Sigma_Si * Pc.V);
      Terms   : Unc.Set_Terms := Unc.No_Terms;
   begin
      Terms (1) := (Gm.SD, R / Gm.V);
      Terms (2) := (Pc.SD, -R / Pc.V);
      return (Value => R, Grad => [R / M, -2.0 * R / Sigma, others => 0.0],
              Sets => Terms);
   end Core_Sphere_Radius;

   function Core_Sphere_Angle (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      G     : constant Unc.Core := Core_Sphere_Radius (S, [V (1), V (2)]);
      K     : constant Real :=
        Arcsec_Per_Rad_Over_Pi / (Ada.Numerics.Pi * V (3) * Pc_Per_Mpc);
      Theta : constant Real := G.Value * K;
      Terms : Unc.Set_Terms := Unc.No_Terms;
   begin
      Terms (1) := (G.Sets (1).SD, G.Sets (1).D * K);
      Terms (2) := (G.Sets (2).SD, G.Sets (2).D * K);
      return (Value => Theta,
              Grad => [G.Grad (1) * K, G.Grad (2) * K, -Theta / V (3),
                       others => 0.0],
              Sets => Terms);
   end Core_Sphere_Angle;

   function Lim_Sigma return Unc.Limit_Array is
     ([Unc.Above_Zero ("velocity_dispersion_km_s")]);
   function Lim_Bulge_Mass return Unc.Limit_Array is
     ([Unc.Above_Zero ("bulge_mass_msun")]);
   function Lim_Bulge_K return Unc.Limit_Array is
     ([Unc.Above_Zero ("luminosity_k_lsun")]);
   function Lim_Bulge_V return Unc.Limit_Array is
     ([Unc.Above_Zero ("luminosity_v_lsun")]);
   function Lim_Stellar return Unc.Limit_Array is
     ([Unc.Above_Zero ("stellar_mass_msun")]);
   function Lim_Sphere_Radius return Unc.Limit_Array is
     ([Unc.Above_Zero ("mass_msun"),
       Unc.Above_Zero ("velocity_dispersion_km_s")]);
   function Lim_Sphere_Angle return Unc.Limit_Array is
     ([Unc.Above_Zero ("mass_msun"), Unc.Above_Zero ("velocity_dispersion_km_s"),
       Unc.Above_Zero ("distance_mpc")]);
   function Lim_Host return Unc.Limit_Array is
     ([Unc.Above_Zero ("host_property")]);

   function Log_Mass_Msun_From_Velocity_Dispersion
     (Host_Property : Real; S : Cfg := Ricemath_Agn.Settings.Current_Default)
      return Result is
     (Unc.Plain (S, Lim_Sigma, [Host_Property], Core_Sigma'Access,
                 "velocity_dispersion_km_s"));

   function Log_Mass_Msun_From_Bulge_Mass
     (Host_Property : Real; S : Cfg := Ricemath_Agn.Settings.Current_Default)
      return Result is
     (Unc.Plain (S, Lim_Bulge_Mass, [Host_Property], Core_Bulge_Mass'Access,
                 "bulge_mass_msun"));

   function Log_Mass_Msun_From_Bulge_Luminosity_K
     (Host_Property : Real; S : Cfg := Ricemath_Agn.Settings.Current_Default)
      return Result is
     (Unc.Plain (S, Lim_Bulge_K, [Host_Property], Core_Bulge_K'Access,
                 "luminosity_k_lsun"));

   function Log_Mass_Msun_From_Bulge_Luminosity_V
     (Host_Property : Real; S : Cfg := Ricemath_Agn.Settings.Current_Default)
      return Result is
     (Unc.Plain (S, Lim_Bulge_V, [Host_Property], Core_Bulge_V'Access,
                 "luminosity_v_lsun"));

   function Log_Mass_Msun_From_Stellar_Mass
     (Host_Property : Real; S : Cfg := Ricemath_Agn.Settings.Current_Default)
      return Result is
     (Unc.Plain (S, Lim_Stellar, [Host_Property], Core_Stellar'Access,
                 "stellar_mass_msun"));

   function Sphere_Of_Influence_Radius_Pc
     (Mass_Msun, Velocity_Dispersion_Km_S : Real;
      S : Cfg := Ricemath_Agn.Settings.Current_Default) return Result is
     (Unc.Plain (S, Lim_Sphere_Radius, [Mass_Msun, Velocity_Dispersion_Km_S],
                 Core_Sphere_Radius'Access, "mass_msun"));

   function Sphere_Of_Influence_Angle_Arcsec
     (Mass_Msun, Velocity_Dispersion_Km_S, Distance_Mpc : Real;
      S : Cfg := Ricemath_Agn.Settings.Current_Default) return Result is
     (Unc.Plain (S, Lim_Sphere_Angle, [Mass_Msun, Velocity_Dispersion_Km_S, Distance_Mpc],
                 Core_Sphere_Angle'Access, "mass_msun"));

   --  The settings with the set Key in the field Host_Field.
   procedure Host_Settings (Key : String; S : out Cfg; Ok : out Boolean) is
   begin
      S := Ricemath_Agn.Settings.Default_Settings;
      Ok := Ricemath_Agn.Settings.Is_Ok
        (Ricemath_Agn.Settings.Set_Named (S, Host_Field, Key));
   end Host_Settings;

   function Bad_Set return Unc.Uncertain_Result is
      F : constant Result := Failure (Out_Of_Range, "set");
   begin
      return (Status => Out_Of_Range, Argument => F.Argument,
              Reason => F.Reason, others => <>);
   end Bad_Set;

   function Host_Log_Mass_Msun
     (Set : String; Host_Property : Real) return Result
   is
      S  : Cfg;
      Ok : Boolean;
   begin
      Host_Settings (Set, S, Ok);
      if not Ok then
         return Failure (Out_Of_Range, "set");
      end if;
      return Unc.Plain (S, Lim_Host, [Host_Property], Core_Sigma'Access,
                        "host_property");
   end Host_Log_Mass_Msun;

   function Host_Log_Mass_Msun_U
     (Set : String; Host_Property : Unc.Measured) return Unc.Uncertain_Result
   is
      S  : Cfg;
      Ok : Boolean;
   begin
      Host_Settings (Set, S, Ok);
      if not Ok then
         return Bad_Set;
      end if;
      return Unc.From_Measured (S, Lim_Host, [Host_Property],
                                Core_Sigma'Access, "host_property");
   end Host_Log_Mass_Msun_U;

   function Host_Log_Mass_Msun_Propagate
     (Set : String; Values, Std_Devs : Unc.Real_Array;
      Correlation : Unc.Matrix := Unc.No_Correlation)
      return Unc.Uncertain_Result
   is
      S  : Cfg;
      Ok : Boolean;
   begin
      Host_Settings (Set, S, Ok);
      if not Ok then
         return Bad_Set;
      end if;
      return Unc.Propagate (S, Lim_Host, Values, Std_Devs, Correlation,
                            Core_Sigma'Access, "host_property");
   end Host_Log_Mass_Msun_Propagate;

   function Host_Log_Mass_Msun_Budget
     (Set : String; Host_Property : Unc.Measured) return Unc.Budget_Result
   is
      S  : Cfg;
      Ok : Boolean;
   begin
      Host_Settings (Set, S, Ok);
      if not Ok then
         declare
            F : constant Result := Failure (Out_Of_Range, "set");
         begin
            return (Status => Out_Of_Range, Argument => F.Argument,
                    Reason => F.Reason, others => <>);
         end;
      end if;
      declare
         Inputs : constant Unc.Measured_Array := [Host_Property];
      begin
         return Unc.Make_Budget
           (Unc.From_Measured (S, Lim_Host, Inputs, Core_Sigma'Access,
                               "host_property"),
            Unc.From_Measured
              (Ricemath_Agn.Exact_Sets.Exact_Field (S, Host_Field, Host_Names),
               Lim_Host, Inputs, Core_Sigma'Access, "host_property"),
            Ricemath_Agn.Settings.Get (S, Host_Field & ".scatter").Value.V);
      end;
   end Host_Log_Mass_Msun_Budget;

end Ricemath_Agn.Scaling;
