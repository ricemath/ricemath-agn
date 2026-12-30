with Ricemath_Agn.Settings;
with Ricemath_Agn.Uncertain;

--  Black hole mass from the properties of the host galaxy, and the sphere of
--  influence. The forms with an uncertainty of the functions with settings
--  are in the child package Scaling.Forms. Host_Log_Mass_Msun takes the key
--  of a calibration set (for example kh13_msigma); its own forms are here.
package Ricemath_Agn.Scaling is

   --  log10 of the mass (solar masses) from the host property for the set
   --  with the key Set. An unknown key gives the argument "set".
   function Host_Log_Mass_Msun
     (Set : String; Host_Property : Real) return Result;

   function Host_Log_Mass_Msun_U
     (Set : String; Host_Property : Ricemath_Agn.Uncertain.Measured)
      return Ricemath_Agn.Uncertain.Uncertain_Result;

   function Host_Log_Mass_Msun_Propagate
     (Set : String;
      Values, Std_Devs : Ricemath_Agn.Uncertain.Real_Array;
      Correlation : Ricemath_Agn.Uncertain.Matrix :=
        Ricemath_Agn.Uncertain.No_Correlation)
      return Ricemath_Agn.Uncertain.Uncertain_Result;

   function Host_Log_Mass_Msun_Budget
     (Set : String; Host_Property : Ricemath_Agn.Uncertain.Measured)
      return Ricemath_Agn.Uncertain.Budget_Result;

   --  log10 of the mass (solar masses) from the velocity dispersion (km/s),
   --  with the set of the setting scaling_velocity_dispersion.
   function Log_Mass_Msun_From_Velocity_Dispersion
     (Host_Property : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  log10 of the mass from the bulge mass (solar masses); the setting is
   --  scaling_bulge_mass.
   function Log_Mass_Msun_From_Bulge_Mass
     (Host_Property : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  log10 of the mass from the K band bulge luminosity (solar
   --  luminosities); the setting is scaling_bulge_luminosity_k.
   function Log_Mass_Msun_From_Bulge_Luminosity_K
     (Host_Property : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  log10 of the mass from the V band bulge luminosity (solar
   --  luminosities); the setting is scaling_bulge_luminosity_v.
   function Log_Mass_Msun_From_Bulge_Luminosity_V
     (Host_Property : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  log10 of the mass from the stellar mass (solar masses); the setting is
   --  scaling_stellar_mass.
   function Log_Mass_Msun_From_Stellar_Mass
     (Host_Property : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  The radius (pc) of the sphere of influence G M / sigma^2 from the mass
   --  (solar masses) and the velocity dispersion (km/s).
   function Sphere_Of_Influence_Radius_Pc
     (Mass_Msun, Velocity_Dispersion_Km_S : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  The angle (arcsec) of the sphere of influence at the distance
   --  Distance_Mpc (Mpc).
   function Sphere_Of_Influence_Angle_Arcsec
     (Mass_Msun, Velocity_Dispersion_Km_S, Distance_Mpc : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

private

   package Unc renames Ricemath_Agn.Uncertain;
   subtype Cfg is Ricemath_Agn.Settings.Settings;

   function Core_Sigma (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Bulge_Mass (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Bulge_K (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Bulge_V (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Stellar (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Sphere_Radius (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Sphere_Angle (S : Cfg; V : Unc.Real_Array) return Unc.Core;

   function Lim_Sigma return Unc.Limit_Array;
   function Lim_Bulge_Mass return Unc.Limit_Array;
   function Lim_Bulge_K return Unc.Limit_Array;
   function Lim_Bulge_V return Unc.Limit_Array;
   function Lim_Stellar return Unc.Limit_Array;
   function Lim_Sphere_Radius return Unc.Limit_Array;
   function Lim_Sphere_Angle return Unc.Limit_Array;

end Ricemath_Agn.Scaling;
