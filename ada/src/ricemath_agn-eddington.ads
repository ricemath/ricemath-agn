with Ricemath_Agn.Settings;
with Ricemath_Agn.Uncertain;

--  Eddington luminosity, accretion rates and growth. The forms with an
--  uncertainty (_U, _Propagate) are in the child package Eddington.Forms.
--  The settings argument is optional: the package default is used.
package Ricemath_Agn.Eddington is

   --  Eddington_Luminosity_Erg_S (1.0e8) gives about 1.26e46.
   function Eddington_Luminosity_Erg_S
     (Mass_Msun : Real;
      S         : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   function Eddington_Luminosity_Opacity_Erg_S
     (Mass_Msun, Opacity_Cm2_G : Real;
      S                        : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  Eddington_Ratio (1.0e45, 1.0e7) is below 1.
   function Eddington_Ratio
     (Luminosity_Bol_Erg_S, Mass_Msun : Real;
      S                               : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  Accretion_Rate_Msun_Yr (1.0e46) is about 1.78 solar masses per year.
   function Accretion_Rate_Msun_Yr
     (Luminosity_Bol_Erg_S : Real;
      S                    : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   function Eddington_Accretion_Rate_Msun_Yr
     (Mass_Msun : Real;
      S         : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  Salpeter_Time_Yr (1.0) is about 5.0e7 years.
   function Salpeter_Time_Yr
     (Eddington_Ratio : Real;
      S               : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   function Mass_After_Growth_Msun
     (Mass_Msun, Eddington_Ratio, Time_Yr : Real;
      S                                   : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  Electron_Scattering_Opacity_Cm2_G (0.7) is about 0.34 cm^2/g.
   function Electron_Scattering_Opacity_Cm2_G
     (Hydrogen_Mass_Fraction : Real;
      S                      : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  Thin-disc accretion rate from the optical luminosity (solar masses
   --  per year); the calibration set is the setting thin_disc_rate.
   function Accretion_Rate_Thin_Disc_Msun_Yr
     (Luminosity_Opt_Erg_S, Mass_Msun, Cos_Inclination : Real;
      S                                                : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  Dimensionless thin-disc rate from the 5100 A luminosity; the set is
   --  the setting thin_disc_dimensionless_rate.
   function Dimensionless_Accretion_Rate_Thin_Disc
     (Luminosity_5100_Erg_S, Mass_Msun, Cos_Inclination : Real;
      S                                                 : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

private

   package Unc renames Ricemath_Agn.Uncertain;
   subtype Cfg is Ricemath_Agn.Settings.Settings;

   --  The cores and limits that the child package Forms uses.
   function A_Core (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function B_Core (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function C_Core (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function D_Core (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function E_Core (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function F_Core (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function G_Core (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function H_Core (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function I_Core (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function J_Core (S : Cfg; V : Unc.Real_Array) return Unc.Core;

   function Lim_A return Unc.Limit_Array;
   function Lim_B return Unc.Limit_Array;
   function Lim_C return Unc.Limit_Array;
   function Lim_D return Unc.Limit_Array;
   function Lim_E return Unc.Limit_Array;
   function Lim_F return Unc.Limit_Array;
   function Lim_G return Unc.Limit_Array;
   function Lim_H return Unc.Limit_Array;
   function Lim_I return Unc.Limit_Array;
   function Lim_J return Unc.Limit_Array;

end Ricemath_Agn.Eddington;
