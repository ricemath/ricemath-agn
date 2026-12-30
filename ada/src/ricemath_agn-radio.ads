with Ricemath_Agn.Settings;
with Ricemath_Agn.Uncertain;

--  Radio luminosity and loudness, the fundamental plane of black hole
--  activity and the jet (cavity) power. The forms with an uncertainty of the
--  four functions with settings are in the child package Radio.Forms. The
--  cavity power takes the key of a calibration set (cavagnolo10_14 or
--  cavagnolo10_200_400); its own forms are here.
package Ricemath_Agn.Radio is

   --  The luminosity (W/Hz) 4 pi D^2 S (1+z)^-(1+alpha) from the flux density
   --  (Jy), the luminosity distance (Mpc), the redshift and the spectral
   --  index alpha (S proportional to nu^alpha).
   function Radio_Luminosity_W_Hz
     (Flux_Density_Jy, Luminosity_Distance_Mpc, Redshift, Spectral_Index : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  The loudness R = f(6 cm) / f(2500 Angstrom), no unit. The radio flux
   --  density and the 2500 Angstrom flux density are in Jy, the frequency in
   --  GHz.
   function Radio_Loudness
     (Flux_Density_Radio_Jy, Frequency_Ghz, Redshift, Spectral_Index,
      Flux_Density_2500_Jy : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  log10 of the core radio luminosity (erg/s) from log10 of the 2-10 keV
   --  luminosity (erg/s) and log10 of the mass (solar masses).
   function Log_Radio_Core_Luminosity_Erg_S
     (Log_Luminosity_2_10_Kev_Erg_S, Log_Mass_Msun : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  log10 of the mass (solar masses) from log10 of the core radio
   --  luminosity and of the 2-10 keV luminosity (erg/s).
   function Log_Mass_Msun_From_Fundamental_Plane
     (Log_Radio_Core_Luminosity_Erg_S, Log_Luminosity_2_10_Kev_Erg_S : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  log10 of the cavity power (erg/s) from log10 of the radio luminosity
   --  (erg/s), for the calibration set with the key Set. An unknown key
   --  gives the argument "set".
   function Log_Cavity_Power_Erg_S
     (Set : String; Log_Radio_Luminosity_Erg_S : Real) return Result;

   function Log_Cavity_Power_Erg_S_U
     (Set : String; Log_Radio_Luminosity_Erg_S : Ricemath_Agn.Uncertain.Measured)
      return Ricemath_Agn.Uncertain.Uncertain_Result;

   function Log_Cavity_Power_Erg_S_Propagate
     (Set : String;
      Values, Std_Devs : Ricemath_Agn.Uncertain.Real_Array;
      Correlation : Ricemath_Agn.Uncertain.Matrix :=
        Ricemath_Agn.Uncertain.No_Correlation)
      return Ricemath_Agn.Uncertain.Uncertain_Result;

   function Log_Cavity_Power_Erg_S_Budget
     (Set : String; Log_Radio_Luminosity_Erg_S : Ricemath_Agn.Uncertain.Measured)
      return Ricemath_Agn.Uncertain.Budget_Result;

private

   package Unc renames Ricemath_Agn.Uncertain;
   subtype Cfg is Ricemath_Agn.Settings.Settings;

   function Core_Lum (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Loud (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Core (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Mass (S : Cfg; V : Unc.Real_Array) return Unc.Core;

   function Lim_Lum return Unc.Limit_Array;
   function Lim_Loud return Unc.Limit_Array;
   function Lim_Core return Unc.Limit_Array;
   function Lim_Mass return Unc.Limit_Array;

end Ricemath_Agn.Radio;
