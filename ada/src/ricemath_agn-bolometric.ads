with Ricemath_Agn.Settings;
with Ricemath_Agn.Uncertain;

--  Bolometric corrections and X-ray to UV relations. The forms with an
--  uncertainty (_U, _Propagate, _Budget) and the _With forms are in the
--  child package Bolometric.Forms.
package Ricemath_Agn.Bolometric is

   --  The band of the continuum corrections (the wavelength in Angstrom).
   type Continuum_Band is (Angstrom_5100, Angstrom_3000, Angstrom_1350);

   --  Bolometric luminosity (erg/s) from the luminosity (erg/s) of a line or
   --  band, with the factor of the named calibration set (for example
   --  "heckman04_oiii").
   function Bolometric_Luminosity_Constant_Erg_S
     (Set_Key : String; Luminosity_Erg_S : Real) return Result;

   --  The same with the power law of the named set (for example "netzer19_5100").
   function Bolometric_Luminosity_Power_Law_Erg_S
     (Set_Key : String; Luminosity_Erg_S : Real) return Result;

   --  X-ray bolometric correction K = L_bol / L_2-10keV from L_bol (erg/s).
   function Xray_Bolometric_Correction
     (Luminosity_Bol_Erg_S : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  Bolometric luminosity (erg/s) from L_2-10keV (erg/s).
   function Bolometric_Luminosity_Xray_Erg_S
     (Luminosity_2_10_Kev_Erg_S : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  Spectral index between 2500 Angstrom and 2 keV from the two
   --  monochromatic luminosities (erg/s/Hz).
   function Alpha_Ox
     (Luminosity_2500_Erg_S_Hz, Luminosity_2_Kev_Erg_S_Hz : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  Bolometric luminosity (erg/s) from the luminosity (erg/s) at the band.
   function Bolometric_Luminosity_Continuum_Erg_S
     (Band : Continuum_Band; Luminosity_Erg_S : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  log10 of L_2keV (erg/s/Hz) from log10 of L_2500 (erg/s/Hz).
   function Log_Luminosity_2_Kev_Erg_S_Hz
     (Log_Luminosity_2500_Erg_S_Hz : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  The expected alpha_ox from log10 of L_2500 (erg/s/Hz).
   function Alpha_Ox_Expected
     (Log_Luminosity_2500_Erg_S_Hz : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

private

   package Unc renames Ricemath_Agn.Uncertain;
   subtype Cfg is Ricemath_Agn.Settings.Settings;

   --  Each Bind_* checks the settings and the named set, and keeps the
   --  coefficients for the Core_* function of the same call (task-local).
   function Bind_Const (S : Cfg; Set_Key : String) return Result;
   function Bind_Power (S : Cfg; Set_Key : String) return Result;
   function Bind_Bol (S : Cfg) return Result;
   function Bind_X (S : Cfg) return Result;
   function Bind_Alpha (S : Cfg) return Result;
   function Bind_Band (S : Cfg; Band : Continuum_Band) return Result;
   function Bind_Lx_Luv (S : Cfg) return Result;
   function Bind_Alpha_Exp (S : Cfg) return Result;

   function Core_Const (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Power (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Bol (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_X (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Alpha (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Band (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Lx_Luv (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Alpha_Exp (S : Cfg; V : Unc.Real_Array) return Unc.Core;

   function Pre_Bol (V : Unc.Real_Array) return Result;
   function Pre_X (V : Unc.Real_Array) return Result;

   function Lim_Const return Unc.Limit_Array;
   function Lim_Power return Unc.Limit_Array;
   function Lim_Bol return Unc.Limit_Array;
   function Lim_X return Unc.Limit_Array;
   function Lim_Alpha return Unc.Limit_Array;
   function Lim_Band return Unc.Limit_Array;
   function Lim_Lx_Luv return Unc.Limit_Array;
   function Lim_Alpha_Exp return Unc.Limit_Array;

   --  The scatter (dex) of the named set; 0 when there is none.
   function Scatter_Of (Set_Key : String) return Real;

end Ricemath_Agn.Bolometric;
