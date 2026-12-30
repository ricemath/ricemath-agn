with Ricemath_Agn.Settings;
with Ricemath_Agn.Uncertain;

--  Luminosity functions. The forms with an uncertainty (_U, _Propagate) and
--  the _With forms are in the child package Lf.Forms.
package Ricemath_Agn.Lf is

   --  phi_star / (r**gamma_1 + r**gamma_2) with r = 10**(log_luminosity -
   --  log_luminosity_star). The unit is the unit of phi_star (per dex).
   function Double_Power_Law_Per_Dex
     (Log_Luminosity, Log_Luminosity_Star, Phi_Star, Gamma_1, Gamma_2 : Real)
      return Result;

   --  The same law per magnitude; the unit is the unit of Phi_Star_Per_Mag.
   function Double_Power_Law_Per_Mag
     (Absolute_Magnitude, Magnitude_Star, Phi_Star_Per_Mag, Alpha, Beta : Real)
      return Result;

   --  The parameters of the magnitude form from those of the dex form.
   type Mag_Parameters is record
      Status           : Status_Kind := Ok;
      Argument         : Text;
      Reason           : Text;
      Phi_Star_Per_Mag : Real := 0.0;
      Alpha            : Real := 0.0;
      Beta             : Real := 0.0;
   end record;

   function Double_Power_Law_Mag_Parameters
     (Phi_Star_Per_Dex, Gamma_1, Gamma_2 : Real) return Mag_Parameters;

   --  The bolometric luminosity function (number per dex per Mpc^3) of the
   --  setting bolometric_lf.
   function Bolometric_Lf_Per_Dex_Mpc3
     (Log_Luminosity_Bol_Erg_S, Redshift : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  The 2-10 keV luminosity function (number per dex per Mpc^3) of the
   --  setting xray_lf.
   function Xray_Lf_Per_Dex_Mpc3
     (Log_Luminosity_2_10_Kev_Erg_S, Redshift : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  The 1/Va estimator: the sum of 1/Va over the bin width, with its
   --  standard deviation. The array has one or more elements.
   function One_Over_Va_Density
     (Accessible_Volumes_Mpc3 : Ricemath_Agn.Uncertain.Real_Array;
      Bin_Width : Real) return Ricemath_Agn.Uncertain.Uncertain_Result;

   --  The binned estimator: count over the integral of the accessible
   --  volume (trapezoid rule over Nodes), with its Poisson deviation.
   function Binned_Density
     (Count : Natural; Nodes, Accessible_Volumes_Mpc3 : Ricemath_Agn.Uncertain.Real_Array)
      return Ricemath_Agn.Uncertain.Uncertain_Result;

   --  The IRAC wedge of the setting irac_wedge. The Value of the result is
   --  1.0 for a selected source and 0.0 for another.
   function Irac_Agn_Selected
     (Flux_Density_Ch1, Flux_Density_Ch2, Flux_Density_Ch3, Flux_Density_Ch4 : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

private

   package Unc renames Ricemath_Agn.Uncertain;
   subtype Cfg is Ricemath_Agn.Settings.Settings;

   function Core_Dpl (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Mag (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Bol (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Ldde (S : Cfg; V : Unc.Real_Array) return Unc.Core;

   function Lim_Dpl return Unc.Limit_Array;
   function Lim_Mag return Unc.Limit_Array;
   function Lim_Bol return Unc.Limit_Array;
   function Lim_Ldde return Unc.Limit_Array;

   --  The check of the cutoff redshifts of the set xray_lf at Log_L.
   function Check_Cutoffs (S : Cfg; Log_L : Real) return Result;

end Ricemath_Agn.Lf;
