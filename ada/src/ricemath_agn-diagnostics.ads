with Ricemath_Agn.Settings;
with Ricemath_Agn.Uncertain;

--  Emission-line diagnostics: demarcation curves, BPT classes, electron
--  density and temperature. The forms with an uncertainty (_U, _Propagate)
--  are in the child package Diagnostics.Forms.
package Ricemath_Agn.Diagnostics is

   type Emission_Line_Class is
     (Star_Forming, Composite, Seyfert, Liner, Ambiguous);

   --  Class is meaningful when Status = Ok; Argument and Reason are as in Result.
   type Class_Result is record
      Status   : Status_Kind := Ok;
      Class    : Emission_Line_Class := Star_Forming;
      Argument : Text;
      Reason   : Text;
   end record;

   function Is_Ok (R : Class_Result) return Boolean is (R.Status = Ok);

   --  The doublet of the electron density.
   type Density_Doublet is (Sii, Oii);

   --  A demarcation curve: a hyperbola y = P1 / (x + P2) + P3, or a line
   --  y = P1 x + P2 (P1 slope, P2 intercept). Valid is False for no curve.
   type Demarcation_Curve is record
      Valid     : Boolean := False;
      Hyperbola : Boolean := True;
      P1, P2, P3 : Ricemath_Agn.Settings.Measured;
   end record;

   --  The shipped curve of the key (for example "k01_maxsb_nii"); Valid is
   --  False for an unknown key (the functions then say the argument "curve").
   function Shipped_Curve (Curve_Key : String) return Demarcation_Curve;

   --  log10 of the line ratio on the curve at the log ratio Log_X.
   function Demarcation_Log_Ratio
     (Curve : Demarcation_Curve; Log_X : Real) return Result;

   --  Log_Y minus the value of the curve at Log_X (dex).
   function Demarcation_Excess_Dex
     (Curve : Demarcation_Curve; Log_X, Log_Y : Real) return Result;

   --  The class from the [N II] diagram: log10 ([N II]/H alpha) and
   --  log10 ([O III]/H beta).
   function Nii_Class
     (Log_Nii_Ha, Log_Oiii_Hb : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Class_Result;
   function Nii_Class_With
     (S : Ricemath_Agn.Settings.Settings; Log_Nii_Ha, Log_Oiii_Hb : Real)
      return Class_Result;

   --  The class from the [S II] diagram (no composite class).
   function Sii_Class
     (Log_Sii_Ha, Log_Oiii_Hb : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Class_Result;
   function Sii_Class_With
     (S : Ricemath_Agn.Settings.Settings; Log_Sii_Ha, Log_Oiii_Hb : Real)
      return Class_Result;

   --  The class from the [O I] diagram (no composite class).
   function Oi_Class
     (Log_Oi_Ha, Log_Oiii_Hb : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Class_Result;
   function Oi_Class_With
     (S : Ricemath_Agn.Settings.Settings; Log_Oi_Ha, Log_Oiii_Hb : Real)
      return Class_Result;

   --  The class from the three diagrams; Ambiguous when they do not agree.
   function Combined_Class
     (Log_Nii_Ha, Log_Sii_Ha, Log_Oi_Ha, Log_Oiii_Hb : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Class_Result;
   function Combined_Class_With
     (S : Ricemath_Agn.Settings.Settings;
      Log_Nii_Ha, Log_Sii_Ha, Log_Oi_Ha, Log_Oiii_Hb : Real)
      return Class_Result;

   --  Electron density (cm^-3) from the line ratio of the doublet.
   function Electron_Density_Cm3
     (Doublet : Density_Doublet; Ratio : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  Electron temperature (K) from the [O III] line ratio.
   function Electron_Temperature_Oiii_K
     (Ratio : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

private

   package Unc renames Ricemath_Agn.Uncertain;
   subtype Cfg is Ricemath_Agn.Settings.Settings;

   function Bind_Curve (S : Cfg; Curve : Demarcation_Curve) return Result;
   function Bind_Density (S : Cfg; Doublet : Density_Doublet) return Result;
   function Bind_Temp (S : Cfg) return Result;

   function Core_A (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_B (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_G (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_H (S : Cfg; V : Unc.Real_Array) return Unc.Core;

   function Pre_Curve (V : Unc.Real_Array) return Result;
   function Pre_G (V : Unc.Real_Array) return Result;
   function Pre_H (V : Unc.Real_Array) return Result;

   function Lim_A return Unc.Limit_Array;
   function Lim_B return Unc.Limit_Array;
   function Lim_G return Unc.Limit_Array;
   function Lim_H return Unc.Limit_Array;

   --  Notes of a result: near the pole, near a limit, outside the calibration.
   procedure Warn_Pole (S : Cfg; V, SD : Unc.Real_Array; R : in out Unc.Uncertain_Result);
   procedure Warn_G (S : Cfg; V, SD : Unc.Real_Array; R : in out Unc.Uncertain_Result);
   procedure Warn_H (S : Cfg; V, SD : Unc.Real_Array; R : in out Unc.Uncertain_Result);

end Ricemath_Agn.Diagnostics;
