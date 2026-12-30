with Ricemath_Agn.Settings;
with Ricemath_Agn.Uncertain;

--  X-ray relations. The forms with an uncertainty (_U, _Propagate) are in
--  the child package Xray.Forms. Band ratio uses no setting.
package Ricemath_Agn.Xray is

   --  Power_Law_Band_Ratio (1.7, 2.0, 10.0, 2.0, 10.0) is 1: the same band.
   --  The photon index is dimensionless; the bands are in keV.
   function Power_Law_Band_Ratio
     (Photon_Index, From_Low_Kev, From_High_Kev, To_Low_Kev, To_High_Kev : Real)
      return Result;

   --  Rest-frame luminosity (erg/s) from the flux (erg/s/cm^2), the
   --  luminosity distance (Mpc), the redshift and the photon index.
   function Xray_Luminosity_Erg_S
     (Flux_Erg_S_Cm2, Luminosity_Distance_Mpc, Redshift, Photon_Index : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  log10 of the 2-10 keV luminosity (erg/s) from log10 of the nuclear
   --  12 micrometre luminosity (erg/s); the relation is the setting xray_mir.
   function Log_Luminosity_2_10_Kev_From_Mir_Erg_S
     (Log_Luminosity_12um_Erg_S : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

private

   package Unc renames Ricemath_Agn.Uncertain;
   subtype Cfg is Ricemath_Agn.Settings.Settings;

   function Core_Ratio (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Lum (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Mir (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Check_Bands (V : Unc.Real_Array) return Result;

   function Lim_Ratio return Unc.Limit_Array;
   function Lim_Lum return Unc.Limit_Array;
   function Lim_Mir return Unc.Limit_Array;

end Ricemath_Agn.Xray;
