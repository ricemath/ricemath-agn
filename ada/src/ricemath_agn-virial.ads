with Ricemath_Agn.Settings;
with Ricemath_Agn.Uncertain;

--  Virial black hole masses and radius-luminosity relations (src/virial.rs).
--  Units: lags in days, line widths in km/s, luminosities in erg/s, masses in
--  solar masses, radii in light-days. A name with Log_ is log10 of the
--  quantity. A bad input gives a status, never an exception. The array calls
--  (_batch) are not in Ada: use a loop.
package Ricemath_Agn.Virial is

   package Unc renames Ricemath_Agn.Uncertain;
   package Cfg renames Ricemath_Agn.Settings;

   type Broad_Line is (H_Alpha, H_Beta, Mg_II, C_IV);
   type Line_Width_Kind is (Fwhm, Line_Dispersion);

   --  A single-epoch calibration set (the kind VirialCalibration of the Rust
   --  crate). Build one with Named_Virial_Set or fill the fields.
   type Virial_Calibration is record
      Zero_Point                 : Cfg.Measured := (0.0, 0.0);
      Coefficient                : Cfg.Measured := (1.0, 0.0);
      Log_Virial_Factor          : Cfg.Measured := (0.0, 0.0);
      Luminosity_Exponent        : Cfg.Measured := (0.0, 0.0);
      Width_Exponent             : Cfg.Measured := (0.0, 0.0);
      Reference_Luminosity_Erg_S : Cfg.Measured := (1.0, 0.0);
      Reference_Width_Km_S       : Cfg.Measured := (1.0, 0.0);
      Scatter                    : Real := 0.0;
      Valid_Min_Log_Luminosity_Erg_S : Real := Minus_Infinity;
      Valid_Max_Log_Luminosity_Erg_S : Real := Plus_Infinity;
      Valid_Min_Log_Width_Km_S       : Real := Minus_Infinity;
      Valid_Max_Log_Width_Km_S       : Real := Plus_Infinity;
   end record;

   --  A radius-luminosity calibration set (RadiusLuminosity of the Rust crate).
   type Radius_Luminosity is record
      Zero_Point                 : Cfg.Measured := (0.0, 0.0);
      Coefficient                : Cfg.Measured := (1.0, 0.0);
      Luminosity_Exponent        : Cfg.Measured := (0.0, 0.0);
      Reference_Luminosity_Erg_S : Cfg.Measured := (1.0, 0.0);
      Radius_Unit_Light_Days     : Cfg.Measured := (1.0, 0.0);
      Scatter                    : Real := 0.0;
      Valid_Min_Log_Luminosity_Erg_S : Real := Minus_Infinity;
      Valid_Max_Log_Luminosity_Erg_S : Real := Plus_Infinity;
   end record;

   type Virial_Set_Result is record
      Found : Boolean := False;
      Set   : Virial_Calibration;
   end record;

   type Radius_Set_Result is record
      Found : Boolean := False;
      Set   : Radius_Luminosity;
   end record;

   --  The shipped set of a key such as "vp06_hbeta_fwhm_l5100"; Found is False
   --  for an unknown key.
   function Named_Virial_Set (Key : String) return Virial_Set_Result;
   function Named_Radius_Set (Key : String) return Radius_Set_Result;

   --  The set that a settings field holds, for example "virial_hbeta".
   function Virial_Set_Of
     (S : Cfg.Settings; Line : Broad_Line) return Virial_Calibration;
   function Radius_Set_Of (S : Cfg.Settings) return Radius_Luminosity;

   function Is_Valid_Virial_Set (Set : Virial_Calibration) return Boolean;
   function Is_Valid_Radius_Set (Set : Radius_Luminosity) return Boolean;

   --  Rest_Frame_Lag_Days (30.0, 0.5) is 20.0: the observed lag over 1 + z.
   function Rest_Frame_Lag_Days
     (Lag_Observed_Days, Redshift : Real) return Result;

   function Rest_Frame_Lag_Days_U
     (Lag_Observed_Days, Redshift : Unc.Measured)
      return Unc.Uncertain_Result;

   function Rest_Frame_Lag_Days_Propagate
     (Values, Std_Devs : Unc.Real_Array;
      Correlation      : Unc.Matrix := Unc.No_Correlation)
      return Unc.Uncertain_Result;

   --  The virial product c tau W^2 / (G Msun) in solar masses. For 1 day and
   --  1000 km/s it is about 1.95e5. The lag is in days, the width in km/s.
   function Virial_Product_Msun
     (Lag_Days, Line_Width_Km_S : Real;
      S : Cfg.Settings := Cfg.Current_Default) return Result;

   function Virial_Product_Msun_With
     (S : Cfg.Settings; Lag_Days, Line_Width_Km_S : Real) return Result;

   function Virial_Product_Msun_U
     (Lag_Days, Line_Width_Km_S : Unc.Measured;
      S : Cfg.Settings := Cfg.Current_Default) return Unc.Uncertain_Result;

   function Virial_Product_Msun_Propagate
     (Values, Std_Devs : Unc.Real_Array;
      Correlation      : Unc.Matrix := Unc.No_Correlation;
      S : Cfg.Settings := Cfg.Current_Default) return Unc.Uncertain_Result;

   --  log10 of the reverberation mass M = f VP. The virial factor is the
   --  setting log_virial_factor_fwhm or log_virial_factor_line_dispersion.
   function Reverberation_Log_Mass_Msun
     (Width_Kind : Line_Width_Kind; Lag_Days, Line_Width_Km_S : Real;
      S : Cfg.Settings := Cfg.Current_Default) return Result;

   function Reverberation_Log_Mass_Msun_With
     (S : Cfg.Settings; Width_Kind : Line_Width_Kind;
      Lag_Days, Line_Width_Km_S : Real) return Result;

   function Reverberation_Log_Mass_Msun_U
     (Width_Kind : Line_Width_Kind; Lag_Days, Line_Width_Km_S : Unc.Measured;
      S : Cfg.Settings := Cfg.Current_Default) return Unc.Uncertain_Result;

   function Reverberation_Log_Mass_Msun_Propagate
     (Width_Kind : Line_Width_Kind; Values, Std_Devs : Unc.Real_Array;
      Correlation : Unc.Matrix := Unc.No_Correlation;
      S : Cfg.Settings := Cfg.Current_Default) return Unc.Uncertain_Result;

   --  log10 of the single-epoch mass from a calibration set: the line width
   --  in km/s and the luminosity in erg/s. A bad set gives Out_Of_Range "set".
   function Virial_Log_Mass_Msun
     (Set : Virial_Calibration; Line_Width_Km_S, Luminosity_Erg_S : Real)
      return Result;

   function Virial_Log_Mass_Msun_U
     (Set : Virial_Calibration;
      Line_Width_Km_S, Luminosity_Erg_S : Unc.Measured)
      return Unc.Uncertain_Result;

   function Virial_Log_Mass_Msun_Propagate
     (Set : Virial_Calibration; Values, Std_Devs : Unc.Real_Array;
      Correlation : Unc.Matrix := Unc.No_Correlation)
      return Unc.Uncertain_Result;

   function Virial_Log_Mass_Msun_Budget
     (Set : Virial_Calibration;
      Line_Width_Km_S, Luminosity_Erg_S : Unc.Measured)
      return Unc.Budget_Result;

   --  The same with the set of the setting for the line.
   function Single_Epoch_Log_Mass_Msun
     (Line : Broad_Line; Line_Width_Km_S, Luminosity_Erg_S : Real;
      S : Cfg.Settings := Cfg.Current_Default) return Result;

   function Single_Epoch_Log_Mass_Msun_With
     (S : Cfg.Settings; Line : Broad_Line;
      Line_Width_Km_S, Luminosity_Erg_S : Real) return Result;

   function Single_Epoch_Log_Mass_Msun_U
     (Line : Broad_Line; Line_Width_Km_S, Luminosity_Erg_S : Unc.Measured;
      S : Cfg.Settings := Cfg.Current_Default) return Unc.Uncertain_Result;

   function Single_Epoch_Log_Mass_Msun_Propagate
     (Line : Broad_Line; Values, Std_Devs : Unc.Real_Array;
      Correlation : Unc.Matrix := Unc.No_Correlation;
      S : Cfg.Settings := Cfg.Current_Default) return Unc.Uncertain_Result;

   function Single_Epoch_Log_Mass_Msun_Budget
     (Line : Broad_Line; Line_Width_Km_S, Luminosity_Erg_S : Unc.Measured;
      S : Cfg.Settings := Cfg.Current_Default) return Unc.Budget_Result;

   --  log10 of the broad-line radius in light-days from the luminosity in
   --  erg/s, with a radius-luminosity set.
   function Radius_Luminosity_Log_Radius_Light_Days
     (Set : Radius_Luminosity; Luminosity_Erg_S : Real) return Result;

   function Radius_Luminosity_Log_Radius_Light_Days_U
     (Set : Radius_Luminosity; Luminosity_Erg_S : Unc.Measured)
      return Unc.Uncertain_Result;

   function Radius_Luminosity_Log_Radius_Light_Days_Propagate
     (Set : Radius_Luminosity; Values, Std_Devs : Unc.Real_Array;
      Correlation : Unc.Matrix := Unc.No_Correlation)
      return Unc.Uncertain_Result;

   function Radius_Luminosity_Log_Radius_Light_Days_Budget
     (Set : Radius_Luminosity; Luminosity_Erg_S : Unc.Measured)
      return Unc.Budget_Result;

   --  The same with the set of the setting radius_luminosity_hbeta; the
   --  luminosity is lambda L_lambda at 5100 Angstrom in erg/s.
   function Hbeta_Log_Radius_Light_Days
     (Luminosity_5100_Erg_S : Real;
      S : Cfg.Settings := Cfg.Current_Default) return Result;

   function Hbeta_Log_Radius_Light_Days_With
     (S : Cfg.Settings; Luminosity_5100_Erg_S : Real) return Result;

   function Hbeta_Log_Radius_Light_Days_U
     (Luminosity_5100_Erg_S : Unc.Measured;
      S : Cfg.Settings := Cfg.Current_Default) return Unc.Uncertain_Result;

   function Hbeta_Log_Radius_Light_Days_Propagate
     (Values, Std_Devs : Unc.Real_Array;
      Correlation : Unc.Matrix := Unc.No_Correlation;
      S : Cfg.Settings := Cfg.Current_Default) return Unc.Uncertain_Result;

   function Hbeta_Log_Radius_Light_Days_Budget
     (Luminosity_5100_Erg_S : Unc.Measured;
      S : Cfg.Settings := Cfg.Current_Default) return Unc.Budget_Result;

end Ricemath_Agn.Virial;
