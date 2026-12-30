with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Agn.Tables;

package body Ricemath_Agn.Virial is

   use Ada.Numerics.Long_Elementary_Functions;

   Seconds_Per_Day : constant Real := 86_400.0;  --  exact: 24 h of 3600 s
   M_Per_Km        : constant Real := 1_000.0;   --  exact
   Ln_10           : constant Real := Log (10.0);

   --  The settings fields that hold a set while a call runs. A set that the
   --  caller gives is copied into the field of its kind; the cores read it.
   Virial_Field : constant String := "virial_hbeta";
   Radius_Field : constant String := "radius_luminosity_hbeta";

   function Log10 (X : Real) return Real is (Log (X, 10.0));

   function K (S : Cfg.Settings; Name : String) return Cfg.Measured is
     (Cfg.Get (S, Name).Value);

   function Field_Of (Line : Broad_Line) return String is
     (case Line is
        when H_Alpha => "virial_halpha",
        when H_Beta  => "virial_hbeta",
        when Mg_II   => "virial_mgii",
        when C_IV    => "virial_civ");

   ----------------------------------------------------------------------
   --  Sets and settings

   function Limit_Of (S : Cfg.Settings; Name : String; Default : Real)
     return Real
   is
      G : constant Cfg.Get_Result := Cfg.Get (S, Name);
   begin
      return (if G.Found then G.Value.V else Default);
   end Limit_Of;

   function Read_Virial (S : Cfg.Settings; F : String)
     return Virial_Calibration is
     ((Zero_Point                 => K (S, F & ".zero_point"),
       Coefficient                => K (S, F & ".coefficient"),
       Log_Virial_Factor          => K (S, F & ".log_virial_factor"),
       Luminosity_Exponent        => K (S, F & ".luminosity_exponent"),
       Width_Exponent             => K (S, F & ".width_exponent"),
       Reference_Luminosity_Erg_S => K (S, F & ".reference_luminosity_erg_s"),
       Reference_Width_Km_S       => K (S, F & ".reference_width_km_s"),
       Scatter                    => K (S, F & ".scatter").V,
       Valid_Min_Log_Luminosity_Erg_S =>
         Limit_Of (S, F & ".valid_min.log_luminosity_erg_s", Minus_Infinity),
       Valid_Max_Log_Luminosity_Erg_S =>
         Limit_Of (S, F & ".valid_max.log_luminosity_erg_s", Plus_Infinity),
       Valid_Min_Log_Width_Km_S =>
         Limit_Of (S, F & ".valid_min.log_width_km_s", Minus_Infinity),
       Valid_Max_Log_Width_Km_S =>
         Limit_Of (S, F & ".valid_max.log_width_km_s", Plus_Infinity)));

   function Read_Radius (S : Cfg.Settings; F : String)
     return Radius_Luminosity is
     ((Zero_Point                 => K (S, F & ".zero_point"),
       Coefficient                => K (S, F & ".coefficient"),
       Luminosity_Exponent        => K (S, F & ".luminosity_exponent"),
       Reference_Luminosity_Erg_S => K (S, F & ".reference_luminosity_erg_s"),
       Radius_Unit_Light_Days     => K (S, F & ".radius_unit_light_days"),
       Scatter                    => K (S, F & ".scatter").V,
       Valid_Min_Log_Luminosity_Erg_S =>
         Limit_Of (S, F & ".valid_min.log_luminosity_erg_s", Minus_Infinity),
       Valid_Max_Log_Luminosity_Erg_S =>
         Limit_Of (S, F & ".valid_max.log_luminosity_erg_s", Plus_Infinity)));

   function Virial_Set_Of
     (S : Cfg.Settings; Line : Broad_Line) return Virial_Calibration is
     (Read_Virial (S, Field_Of (Line)));

   function Radius_Set_Of (S : Cfg.Settings) return Radius_Luminosity is
     (Read_Radius (S, Radius_Field));

   --  The set of the shipped table (spec/calibrations/shipped.tsv) by key.
   function Row (Key, Name : String) return Natural is
   begin
      for I in Tables.Calibration_Coefs'Range loop
         if Str (Tables.Calibration_Coefs (I).Set_Key) = Key
           and then Str (Tables.Calibration_Coefs (I).Name) = Name
         then
            return I;
         end if;
      end loop;
      return 0;
   end Row;

   function Value_Of (Key, Name : String; Default : Cfg.Measured)
     return Cfg.Measured
   is
      I : constant Natural := Row (Key, Name);
   begin
      if I = 0 then
         return Default;
      end if;
      declare
         C : Tables.Coef_Row renames Tables.Calibration_Coefs (I);
      begin
         return (V => (case C.Inf is
                         when Tables.Inf_Kind (-1) => Minus_Infinity,
                         when Tables.Inf_Kind (1) => Plus_Infinity,
                         when others => C.V),
                 SD => C.SD);
      end;
   end Value_Of;

   function Named_Virial_Set (Key : String) return Virial_Set_Result is
      D : constant Cfg.Measured := (0.0, 0.0);
      function G (N : String) return Cfg.Measured is (Value_Of (Key, N, D));
   begin
      if Row (Key, "width_exponent") = 0 then
         return (Found => False, Set => <>);
      end if;
      return (Found => True,
              Set => (Zero_Point => G ("zero_point"),
                      Coefficient => G ("coefficient"),
                      Log_Virial_Factor => G ("log_virial_factor"),
                      Luminosity_Exponent => G ("luminosity_exponent"),
                      Width_Exponent => G ("width_exponent"),
                      Reference_Luminosity_Erg_S =>
                        G ("reference_luminosity_erg_s"),
                      Reference_Width_Km_S => G ("reference_width_km_s"),
                      Scatter => G ("scatter").V,
                      Valid_Min_Log_Luminosity_Erg_S =>
                        Value_Of (Key, "valid_min.log_luminosity_erg_s",
                                  (Minus_Infinity, 0.0)).V,
                      Valid_Max_Log_Luminosity_Erg_S =>
                        Value_Of (Key, "valid_max.log_luminosity_erg_s",
                                  (Plus_Infinity, 0.0)).V,
                      Valid_Min_Log_Width_Km_S =>
                        Value_Of (Key, "valid_min.log_width_km_s",
                                  (Minus_Infinity, 0.0)).V,
                      Valid_Max_Log_Width_Km_S =>
                        Value_Of (Key, "valid_max.log_width_km_s",
                                  (Plus_Infinity, 0.0)).V));
   end Named_Virial_Set;

   function Named_Radius_Set (Key : String) return Radius_Set_Result is
      D : constant Cfg.Measured := (0.0, 0.0);
      function G (N : String) return Cfg.Measured is (Value_Of (Key, N, D));
   begin
      if Row (Key, "radius_unit_light_days") = 0 then
         return (Found => False, Set => <>);
      end if;
      return (Found => True,
              Set => (Zero_Point => G ("zero_point"),
                      Coefficient => G ("coefficient"),
                      Luminosity_Exponent => G ("luminosity_exponent"),
                      Reference_Luminosity_Erg_S =>
                        G ("reference_luminosity_erg_s"),
                      Radius_Unit_Light_Days => G ("radius_unit_light_days"),
                      Scatter => G ("scatter").V,
                      Valid_Min_Log_Luminosity_Erg_S =>
                        Value_Of (Key, "valid_min.log_luminosity_erg_s",
                                  (Minus_Infinity, 0.0)).V,
                      Valid_Max_Log_Luminosity_Erg_S =>
                        Value_Of (Key, "valid_max.log_luminosity_erg_s",
                                  (Plus_Infinity, 0.0)).V));
   end Named_Radius_Set;

   function Pos (M : Cfg.Measured) return Boolean is
     (Is_Finite (M.V) and then M.V > 0.0);
   function Within (M : Cfg.Measured; Lim : Real) return Boolean is
     (Is_Finite (M.V) and then abs M.V <= Lim);
   function Sd_Ok (M : Cfg.Measured) return Boolean is
     (Is_Finite (M.SD) and then M.SD >= 0.0);

   function Is_Valid_Virial_Set (Set : Virial_Calibration) return Boolean is
     (Within (Set.Zero_Point, 100.0)
      and then Within (Set.Log_Virial_Factor, 100.0)
      and then Within (Set.Luminosity_Exponent, 10.0)
      and then Within (Set.Width_Exponent, 10.0)
      and then Pos (Set.Coefficient)
      and then Pos (Set.Reference_Luminosity_Erg_S)
      and then Pos (Set.Reference_Width_Km_S)
      and then Sd_Ok (Set.Zero_Point) and then Sd_Ok (Set.Coefficient)
      and then Sd_Ok (Set.Log_Virial_Factor)
      and then Sd_Ok (Set.Luminosity_Exponent)
      and then Sd_Ok (Set.Width_Exponent)
      and then Sd_Ok (Set.Reference_Luminosity_Erg_S)
      and then Sd_Ok (Set.Reference_Width_Km_S)
      and then Is_Finite (Set.Scatter) and then Set.Scatter >= 0.0);

   function Is_Valid_Radius_Set (Set : Radius_Luminosity) return Boolean is
     (Within (Set.Zero_Point, 100.0)
      and then Within (Set.Luminosity_Exponent, 10.0)
      and then Pos (Set.Coefficient)
      and then Pos (Set.Reference_Luminosity_Erg_S)
      and then Pos (Set.Radius_Unit_Light_Days)
      and then Sd_Ok (Set.Zero_Point) and then Sd_Ok (Set.Coefficient)
      and then Sd_Ok (Set.Luminosity_Exponent)
      and then Sd_Ok (Set.Reference_Luminosity_Erg_S)
      and then Sd_Ok (Set.Radius_Unit_Light_Days)
      and then Is_Finite (Set.Scatter) and then Set.Scatter >= 0.0);

   --  The default settings with the set copied into the field of its kind.
   --  Exact: the standard deviations of the coefficients are 0.
   procedure Put
     (S : in out Cfg.Settings; Ok : in out Boolean; Name : String;
      M : Cfg.Measured; Exact : Boolean)
   is
   begin
      Ok := Ok and then Cfg.Is_Ok
        (Cfg.Set (S, Name, (M.V, (if Exact then 0.0 else M.SD))));
   end Put;

   procedure Scratch
     (Set : Virial_Calibration; Exact : Boolean;
      S : out Cfg.Settings; Ok : out Boolean)
   is
      F : constant String := Virial_Field & ".";
   begin
      S := Cfg.Default_Settings;
      Ok := True;
      Put (S, Ok, F & "zero_point", Set.Zero_Point, Exact);
      Put (S, Ok, F & "coefficient", Set.Coefficient, Exact);
      Put (S, Ok, F & "log_virial_factor", Set.Log_Virial_Factor, Exact);
      Put (S, Ok, F & "luminosity_exponent", Set.Luminosity_Exponent, Exact);
      Put (S, Ok, F & "width_exponent", Set.Width_Exponent, Exact);
      Put (S, Ok, F & "reference_luminosity_erg_s",
           Set.Reference_Luminosity_Erg_S, Exact);
      Put (S, Ok, F & "reference_width_km_s", Set.Reference_Width_Km_S, Exact);
   end Scratch;

   procedure Scratch
     (Set : Radius_Luminosity; Exact : Boolean;
      S : out Cfg.Settings; Ok : out Boolean)
   is
      F : constant String := Radius_Field & ".";
   begin
      S := Cfg.Default_Settings;
      Ok := True;
      Put (S, Ok, F & "zero_point", Set.Zero_Point, Exact);
      Put (S, Ok, F & "coefficient", Set.Coefficient, Exact);
      Put (S, Ok, F & "luminosity_exponent", Set.Luminosity_Exponent, Exact);
      Put (S, Ok, F & "reference_luminosity_erg_s",
           Set.Reference_Luminosity_Erg_S, Exact);
      Put (S, Ok, F & "radius_unit_light_days",
           Set.Radius_Unit_Light_Days, Exact);
   end Scratch;

   ----------------------------------------------------------------------
   --  Helpers for failures

   function As_U (R : Result) return Unc.Uncertain_Result is
     ((Status => R.Status, Argument => R.Argument, Reason => R.Reason,
       others => <>));

   function As_B (R : Result) return Unc.Budget_Result is
     ((Status => R.Status, Argument => R.Argument, Reason => R.Reason,
       others => <>));

   function Bad_Settings (S : Cfg.Settings) return Boolean is
     (not Is_Ok (Cfg.Validate (S)));

   function Measured_Values (A, B : Unc.Measured) return Unc.Real_Array is
     ([A.Value, B.Value]);
   function Measured_Sds (A, B : Unc.Measured) return Unc.Real_Array is
     ([A.Std_Dev, B.Std_Dev]);

   --  The warning Outside_Calibration: the first input whose log10 is out of
   --  its calibration range, when the result has no other warning.
   procedure Calibration_Warning
     (R : in out Unc.Uncertain_Result; V : Unc.Real_Array;
      Names : String; Lo, Hi : Unc.Real_Array);

   procedure Calibration_Warning
     (R : in out Unc.Uncertain_Result; V : Unc.Real_Array;
      Names : String; Lo, Hi : Unc.Real_Array)
   is
      Pos_Start : Positive := Names'First;
      N         : Natural := 0;
   begin
      if not Unc.Is_Ok (R) or else R.Warning in Unc.Near_Limit | Unc.Outside_Calibration then
         return;
      end if;
      --  Names: the input names, separated by a comma.
      for I in Names'Range loop
         if Names (I) = ',' or else I = Names'Last then
            N := N + 1;
            declare
               Last : constant Positive :=
                 (if Names (I) = ',' then I - 1 else I);
               X    : constant Real := Log10 (V (V'First + N - 1));
            begin
               if X < Lo (Lo'First + N - 1) or else X > Hi (Hi'First + N - 1)
               then
                  R.Warning := Unc.Outside_Calibration;
                  R.Warning_Input := U (Names (Pos_Start .. Last));
                  return;
               end if;
            end;
            Pos_Start := I + 1;
         end if;
      end loop;
   end Calibration_Warning;

   function Make_Log_Budget
     (Full, Exact_Settings, Exact_Inputs : Unc.Uncertain_Result;
      Scatter : Real) return Unc.Budget_Result
   is
   begin
      if not Unc.Is_Ok (Full) then
         return (Status => Full.Status, Argument => Full.Argument,
                 Reason => Full.Reason, others => <>);
      elsif not Unc.Is_Ok (Exact_Settings) then
         return (Status => Exact_Settings.Status,
                 Argument => Exact_Settings.Argument,
                 Reason => Exact_Settings.Reason, others => <>);
      elsif not Unc.Is_Ok (Exact_Inputs) then
         return (Status => Exact_Inputs.Status,
                 Argument => Exact_Inputs.Argument,
                 Reason => Exact_Inputs.Reason, others => <>);
      end if;
      declare
         From_In  : constant Real := Exact_Settings.Std_Dev;
         From_Set : constant Real := Exact_Inputs.Std_Dev;
      begin
         return (Status => Ok, Value => Full.Value, From_Inputs => From_In,
                 From_Settings => From_Set, Scatter => Scatter,
                 Total => Sqrt (From_In * From_In + From_Set * From_Set
                                + Scatter * Scatter),
                 Warning => Full.Warning, Warning_Input => Full.Warning_Input,
                 others => <>);
      end;
   end Make_Log_Budget;

   ----------------------------------------------------------------------
   --  a: rest-frame lag

   function Core_A (S : Cfg.Settings; V : Unc.Real_Array) return Unc.Core is
      pragma Unreferenced (S);
      Z : constant Real := 1.0 + V (2);
   begin
      return (Value => V (1) / Z,
              Grad  => [1.0 / Z, -V (1) / (Z * Z), others => 0.0],
              Sets  => Unc.No_Terms);
   end Core_A;

   function Lim_A return Unc.Limit_Array is
     ([Unc.Above_Zero ("lag_observed_days"), Unc.From_Zero ("redshift")]);

   function Rest_Frame_Lag_Days
     (Lag_Observed_Days, Redshift : Real) return Result is
     (Unc.Plain (Cfg.Default_Settings, Lim_A, [Lag_Observed_Days, Redshift],
                 Core_A'Access, "lag_observed_days", Uses_Settings => False));

   function Rest_Frame_Lag_Days_Propagate
     (Values, Std_Devs : Unc.Real_Array;
      Correlation      : Unc.Matrix := Unc.No_Correlation)
      return Unc.Uncertain_Result is
     (Unc.Propagate (Cfg.Default_Settings, Lim_A, Values, Std_Devs,
                     Correlation, Core_A'Access, "lag_observed_days",
                     Uses_Settings => False));

   function Rest_Frame_Lag_Days_U
     (Lag_Observed_Days, Redshift : Unc.Measured)
      return Unc.Uncertain_Result is
     (Unc.From_Measured (Cfg.Default_Settings, Lim_A,
                         [Lag_Observed_Days, Redshift], Core_A'Access,
                         "lag_observed_days", Uses_Settings => False));

   ----------------------------------------------------------------------
   --  b: virial product

   function Core_B (S : Cfg.Settings; V : Unc.Real_Array) return Unc.Core is
      C     : constant Cfg.Measured := K (S, "constants.speed_of_light");
      Gm    : constant Cfg.Measured := K (S, "constants.solar_mass_parameter");
      W     : constant Real := V (2) * M_Per_Km;
      Value : constant Real := C.V * V (1) * Seconds_Per_Day * W * W / Gm.V;
      T     : Unc.Set_Terms := Unc.No_Terms;
   begin
      T (1) := (C.SD, Value / C.V);
      T (2) := (Gm.SD, -Value / Gm.V);
      return (Value => Value,
              Grad  => [Value / V (1), 2.0 * Value / V (2), others => 0.0],
              Sets  => T);
   end Core_B;

   function Lim_B return Unc.Limit_Array is
     ([Unc.Above_Zero ("lag_days"), Unc.Above_Zero ("line_width_km_s")]);

   function Virial_Product_Msun_With
     (S : Cfg.Settings; Lag_Days, Line_Width_Km_S : Real) return Result is
     (Unc.Plain (S, Lim_B, [Lag_Days, Line_Width_Km_S], Core_B'Access,
                 "lag_days"));

   function Virial_Product_Msun
     (Lag_Days, Line_Width_Km_S : Real;
      S : Cfg.Settings := Cfg.Current_Default) return Result is
     (Virial_Product_Msun_With (S, Lag_Days, Line_Width_Km_S));

   function Virial_Product_Msun_U
     (Lag_Days, Line_Width_Km_S : Unc.Measured;
      S : Cfg.Settings := Cfg.Current_Default) return Unc.Uncertain_Result is
     (Unc.From_Measured (S, Lim_B, [Lag_Days, Line_Width_Km_S],
                         Core_B'Access, "lag_days"));

   function Virial_Product_Msun_Propagate
     (Values, Std_Devs : Unc.Real_Array;
      Correlation : Unc.Matrix := Unc.No_Correlation;
      S : Cfg.Settings := Cfg.Current_Default) return Unc.Uncertain_Result is
     (Unc.Propagate (S, Lim_B, Values, Std_Devs, Correlation, Core_B'Access,
                     "lag_days"));

   ----------------------------------------------------------------------
   --  c: reverberation mass

   function Core_C
     (S : Cfg.Settings; V : Unc.Real_Array; Factor : String) return Unc.Core
   is
      Vp : constant Unc.Core := Core_B (S, V);
      F  : constant Cfg.Measured := K (S, Factor);
      C  : constant Cfg.Measured := K (S, "constants.speed_of_light");
      Gm : constant Cfg.Measured := K (S, "constants.solar_mass_parameter");
      T  : Unc.Set_Terms := Unc.No_Terms;
   begin
      T (1) := (Vp.Sets (1).SD, 1.0 / (C.V * Ln_10));
      T (2) := (Vp.Sets (2).SD, -1.0 / (Gm.V * Ln_10));
      T (3) := (F.SD, 1.0);
      return (Value => Log10 (Vp.Value) + F.V,
              Grad  => [1.0 / (V (1) * Ln_10), 2.0 / (V (2) * Ln_10),
                        others => 0.0],
              Sets  => T);
   end Core_C;

   function Core_C_Fwhm
     (S : Cfg.Settings; V : Unc.Real_Array) return Unc.Core is
     (Core_C (S, V, "log_virial_factor_fwhm"));
   function Core_C_Disp
     (S : Cfg.Settings; V : Unc.Real_Array) return Unc.Core is
     (Core_C (S, V, "log_virial_factor_line_dispersion"));

   function Fn_C (Kind : Line_Width_Kind) return Unc.Core_Fn is
     (if Kind = Fwhm then Core_C_Fwhm'Access else Core_C_Disp'Access);

   function Reverberation_Log_Mass_Msun_With
     (S : Cfg.Settings; Width_Kind : Line_Width_Kind;
      Lag_Days, Line_Width_Km_S : Real) return Result is
     (Unc.Plain (S, Lim_B, [Lag_Days, Line_Width_Km_S], Fn_C (Width_Kind),
                 "lag_days"));

   function Reverberation_Log_Mass_Msun
     (Width_Kind : Line_Width_Kind; Lag_Days, Line_Width_Km_S : Real;
      S : Cfg.Settings := Cfg.Current_Default) return Result is
     (Reverberation_Log_Mass_Msun_With
        (S, Width_Kind, Lag_Days, Line_Width_Km_S));

   function Reverberation_Log_Mass_Msun_U
     (Width_Kind : Line_Width_Kind; Lag_Days, Line_Width_Km_S : Unc.Measured;
      S : Cfg.Settings := Cfg.Current_Default) return Unc.Uncertain_Result is
     (Unc.From_Measured (S, Lim_B, [Lag_Days, Line_Width_Km_S],
                         Fn_C (Width_Kind), "lag_days"));

   function Reverberation_Log_Mass_Msun_Propagate
     (Width_Kind : Line_Width_Kind; Values, Std_Devs : Unc.Real_Array;
      Correlation : Unc.Matrix := Unc.No_Correlation;
      S : Cfg.Settings := Cfg.Current_Default) return Unc.Uncertain_Result is
     (Unc.Propagate (S, Lim_B, Values, Std_Devs, Correlation,
                     Fn_C (Width_Kind), "lag_days"));

   ----------------------------------------------------------------------
   --  d: single-epoch mass from a set

   function Core_D (S : Cfg.Settings; V : Unc.Real_Array) return Unc.Core is
      F  : constant String := Virial_Field & ".";
      Zp : constant Cfg.Measured := K (S, F & "zero_point");
      Co : constant Cfg.Measured := K (S, F & "coefficient");
      Lf : constant Cfg.Measured := K (S, F & "log_virial_factor");
      A  : constant Cfg.Measured := K (S, F & "luminosity_exponent");
      B  : constant Cfg.Measured := K (S, F & "width_exponent");
      L0 : constant Cfg.Measured := K (S, F & "reference_luminosity_erg_s");
      W0 : constant Cfg.Measured := K (S, F & "reference_width_km_s");
      W  : constant Real := V (1);
      L  : constant Real := V (2);
      Ll : constant Real := Log10 (L / L0.V);
      Lw : constant Real := Log10 (W / W0.V);
   begin
      return (Value => Zp.V + Log10 (Co.V) + Lf.V + A.V * Ll + B.V * Lw,
              Grad  => [B.V / (W * Ln_10), A.V / (L * Ln_10), others => 0.0],
              Sets  => [(Zp.SD, 1.0), (Co.SD, 1.0 / (Co.V * Ln_10)),
                        (Lf.SD, 1.0), (A.SD, Ll), (B.SD, Lw),
                        (L0.SD, -A.V / (L0.V * Ln_10)),
                        (W0.SD, -B.V / (W0.V * Ln_10)), others => (0.0, 0.0)]);
   end Core_D;

   function Lim_D return Unc.Limit_Array is
     ([Unc.Above_Zero ("line_width_km_s"), Unc.Above_Zero ("luminosity_erg_s")]);

   Bad_Set : constant String := "set";

   function Virial_Log_Mass_Msun
     (Set : Virial_Calibration; Line_Width_Km_S, Luminosity_Erg_S : Real)
      return Result
   is
      S  : Cfg.Settings;
      Ok : Boolean;
   begin
      if not Is_Valid_Virial_Set (Set) then
         return Failure (Out_Of_Range, Bad_Set);
      end if;
      Scratch (Set, False, S, Ok);
      if not Ok then
         return Failure (Out_Of_Range, Bad_Set);
      end if;
      return Unc.Plain (S, Lim_D, [Line_Width_Km_S, Luminosity_Erg_S],
                        Core_D'Access, "line_width_km_s");
   end Virial_Log_Mass_Msun;

   function D_Propagate
     (Set : Virial_Calibration; Values, Std_Devs : Unc.Real_Array;
      Correlation : Unc.Matrix; Exact_Set : Boolean := False)
      return Unc.Uncertain_Result
   is
      S  : Cfg.Settings;
      Ok : Boolean;
   begin
      if not Is_Valid_Virial_Set (Set) then
         return As_U (Failure (Out_Of_Range, Bad_Set));
      end if;
      Scratch (Set, Exact_Set, S, Ok);
      if not Ok then
         return As_U (Failure (Out_Of_Range, Bad_Set));
      end if;
      declare
         R : Unc.Uncertain_Result :=
           Unc.Propagate (S, Lim_D, Values, Std_Devs, Correlation,
                          Core_D'Access, "line_width_km_s");
      begin
         Calibration_Warning
           (R, Values, "line_width_km_s,luminosity_erg_s",
            [Set.Valid_Min_Log_Width_Km_S, Set.Valid_Min_Log_Luminosity_Erg_S],
            [Set.Valid_Max_Log_Width_Km_S, Set.Valid_Max_Log_Luminosity_Erg_S]);
         return R;
      end;
   end D_Propagate;

   function Virial_Log_Mass_Msun_Propagate
     (Set : Virial_Calibration; Values, Std_Devs : Unc.Real_Array;
      Correlation : Unc.Matrix := Unc.No_Correlation)
      return Unc.Uncertain_Result is
     (D_Propagate (Set, Values, Std_Devs, Correlation));

   function Virial_Log_Mass_Msun_U
     (Set : Virial_Calibration;
      Line_Width_Km_S, Luminosity_Erg_S : Unc.Measured)
      return Unc.Uncertain_Result is
     (D_Propagate
        (Set, Measured_Values (Line_Width_Km_S, Luminosity_Erg_S),
         Measured_Sds (Line_Width_Km_S, Luminosity_Erg_S),
         Unc.No_Correlation));

   function Virial_Log_Mass_Msun_Budget
     (Set : Virial_Calibration;
      Line_Width_Km_S, Luminosity_Erg_S : Unc.Measured)
      return Unc.Budget_Result
   is
      V  : constant Unc.Real_Array :=
        Measured_Values (Line_Width_Km_S, Luminosity_Erg_S);
      Sd : constant Unc.Real_Array :=
        Measured_Sds (Line_Width_Km_S, Luminosity_Erg_S);
   begin
      return Make_Log_Budget
        (Full           => D_Propagate (Set, V, Sd, Unc.No_Correlation),
         Exact_Settings => D_Propagate (Set, V, Sd, Unc.No_Correlation, True),
         Exact_Inputs   => D_Propagate (Set, V, [0.0, 0.0], Unc.No_Correlation),
         Scatter        => Set.Scatter);
   end Virial_Log_Mass_Msun_Budget;

   ----------------------------------------------------------------------
   --  e: single-epoch mass of a line

   function Single_Epoch_Log_Mass_Msun_With
     (S : Cfg.Settings; Line : Broad_Line;
      Line_Width_Km_S, Luminosity_Erg_S : Real) return Result is
     (if Bad_Settings (S) then Failure (Out_Of_Range, "settings")
      else Virial_Log_Mass_Msun
        (Virial_Set_Of (S, Line), Line_Width_Km_S, Luminosity_Erg_S));

   function Single_Epoch_Log_Mass_Msun
     (Line : Broad_Line; Line_Width_Km_S, Luminosity_Erg_S : Real;
      S : Cfg.Settings := Cfg.Current_Default) return Result is
     (Single_Epoch_Log_Mass_Msun_With
        (S, Line, Line_Width_Km_S, Luminosity_Erg_S));

   function Single_Epoch_Log_Mass_Msun_Propagate
     (Line : Broad_Line; Values, Std_Devs : Unc.Real_Array;
      Correlation : Unc.Matrix := Unc.No_Correlation;
      S : Cfg.Settings := Cfg.Current_Default) return Unc.Uncertain_Result is
     (if Bad_Settings (S) then As_U (Failure (Out_Of_Range, "settings"))
      else Virial_Log_Mass_Msun_Propagate
        (Virial_Set_Of (S, Line), Values, Std_Devs, Correlation));

   function Single_Epoch_Log_Mass_Msun_U
     (Line : Broad_Line; Line_Width_Km_S, Luminosity_Erg_S : Unc.Measured;
      S : Cfg.Settings := Cfg.Current_Default) return Unc.Uncertain_Result is
     (if Bad_Settings (S) then As_U (Failure (Out_Of_Range, "settings"))
      else Virial_Log_Mass_Msun_U
        (Virial_Set_Of (S, Line), Line_Width_Km_S, Luminosity_Erg_S));

   function Single_Epoch_Log_Mass_Msun_Budget
     (Line : Broad_Line; Line_Width_Km_S, Luminosity_Erg_S : Unc.Measured;
      S : Cfg.Settings := Cfg.Current_Default) return Unc.Budget_Result is
     (if Bad_Settings (S) then As_B (Failure (Out_Of_Range, "settings"))
      else Virial_Log_Mass_Msun_Budget
        (Virial_Set_Of (S, Line), Line_Width_Km_S, Luminosity_Erg_S));

   ----------------------------------------------------------------------
   --  f, g: radius-luminosity

   function Core_F (S : Cfg.Settings; V : Unc.Real_Array) return Unc.Core is
      F    : constant String := Radius_Field & ".";
      Zp   : constant Cfg.Measured := K (S, F & "zero_point");
      Co   : constant Cfg.Measured := K (S, F & "coefficient");
      A    : constant Cfg.Measured := K (S, F & "luminosity_exponent");
      L0   : constant Cfg.Measured := K (S, F & "reference_luminosity_erg_s");
      Unit : constant Cfg.Measured := K (S, F & "radius_unit_light_days");
      L    : constant Real := V (1);
      Ll   : constant Real := Log10 (L / L0.V);
   begin
      return (Value => Zp.V + Log10 (Co.V * Unit.V) + A.V * Ll,
              Grad  => [A.V / (L * Ln_10), others => 0.0],
              Sets  => [(Zp.SD, 1.0), (Co.SD, 1.0 / (Co.V * Ln_10)),
                        (A.SD, Ll), (L0.SD, -A.V / (L0.V * Ln_10)),
                        (Unit.SD, 1.0 / (Unit.V * Ln_10)),
                        others => (0.0, 0.0)]);
   end Core_F;

   function Lim_F return Unc.Limit_Array is
     ([Unc.Above_Zero ("luminosity_erg_s")]);

   function Radius_Luminosity_Log_Radius_Light_Days
     (Set : Radius_Luminosity; Luminosity_Erg_S : Real) return Result
   is
      S  : Cfg.Settings;
      Ok : Boolean;
   begin
      if not Is_Valid_Radius_Set (Set) then
         return Failure (Out_Of_Range, Bad_Set);
      end if;
      Scratch (Set, False, S, Ok);
      if not Ok then
         return Failure (Out_Of_Range, Bad_Set);
      end if;
      return Unc.Plain (S, Lim_F, [Luminosity_Erg_S], Core_F'Access,
                        "luminosity_erg_s");
   end Radius_Luminosity_Log_Radius_Light_Days;

   function F_Propagate
     (Set : Radius_Luminosity; Values, Std_Devs : Unc.Real_Array;
      Correlation : Unc.Matrix; Exact_Set : Boolean := False)
      return Unc.Uncertain_Result
   is
      S  : Cfg.Settings;
      Ok : Boolean;
   begin
      if not Is_Valid_Radius_Set (Set) then
         return As_U (Failure (Out_Of_Range, Bad_Set));
      end if;
      Scratch (Set, Exact_Set, S, Ok);
      if not Ok then
         return As_U (Failure (Out_Of_Range, Bad_Set));
      end if;
      declare
         R : Unc.Uncertain_Result :=
           Unc.Propagate (S, Lim_F, Values, Std_Devs, Correlation,
                          Core_F'Access, "luminosity_erg_s");
      begin
         Calibration_Warning
           (R, Values, "luminosity_erg_s",
            [Set.Valid_Min_Log_Luminosity_Erg_S],
            [Set.Valid_Max_Log_Luminosity_Erg_S]);
         return R;
      end;
   end F_Propagate;

   function Radius_Luminosity_Log_Radius_Light_Days_Propagate
     (Set : Radius_Luminosity; Values, Std_Devs : Unc.Real_Array;
      Correlation : Unc.Matrix := Unc.No_Correlation)
      return Unc.Uncertain_Result is
     (F_Propagate (Set, Values, Std_Devs, Correlation));

   function Radius_Luminosity_Log_Radius_Light_Days_U
     (Set : Radius_Luminosity; Luminosity_Erg_S : Unc.Measured)
      return Unc.Uncertain_Result is
     (F_Propagate (Set, [Luminosity_Erg_S.Value], [Luminosity_Erg_S.Std_Dev],
                   Unc.No_Correlation));

   function Radius_Luminosity_Log_Radius_Light_Days_Budget
     (Set : Radius_Luminosity; Luminosity_Erg_S : Unc.Measured)
      return Unc.Budget_Result
   is
      V  : constant Unc.Real_Array := [Luminosity_Erg_S.Value];
      Sd : constant Unc.Real_Array := [Luminosity_Erg_S.Std_Dev];
   begin
      return Make_Log_Budget
        (Full           => F_Propagate (Set, V, Sd, Unc.No_Correlation),
         Exact_Settings => F_Propagate (Set, V, Sd, Unc.No_Correlation, True),
         Exact_Inputs   => F_Propagate (Set, V, [0.0], Unc.No_Correlation),
         Scatter        => Set.Scatter);
   end Radius_Luminosity_Log_Radius_Light_Days_Budget;

   function Hbeta_Log_Radius_Light_Days_With
     (S : Cfg.Settings; Luminosity_5100_Erg_S : Real) return Result is
     (if Bad_Settings (S) then Failure (Out_Of_Range, "settings")
      else Radius_Luminosity_Log_Radius_Light_Days
        (Radius_Set_Of (S), Luminosity_5100_Erg_S));

   function Hbeta_Log_Radius_Light_Days
     (Luminosity_5100_Erg_S : Real;
      S : Cfg.Settings := Cfg.Current_Default) return Result is
     (Hbeta_Log_Radius_Light_Days_With (S, Luminosity_5100_Erg_S));

   function Hbeta_Log_Radius_Light_Days_U
     (Luminosity_5100_Erg_S : Unc.Measured;
      S : Cfg.Settings := Cfg.Current_Default) return Unc.Uncertain_Result is
     (if Bad_Settings (S) then As_U (Failure (Out_Of_Range, "settings"))
      else Radius_Luminosity_Log_Radius_Light_Days_U
        (Radius_Set_Of (S), Luminosity_5100_Erg_S));

   function Hbeta_Log_Radius_Light_Days_Propagate
     (Values, Std_Devs : Unc.Real_Array;
      Correlation : Unc.Matrix := Unc.No_Correlation;
      S : Cfg.Settings := Cfg.Current_Default) return Unc.Uncertain_Result is
     (if Bad_Settings (S) then As_U (Failure (Out_Of_Range, "settings"))
      else Radius_Luminosity_Log_Radius_Light_Days_Propagate
        (Radius_Set_Of (S), Values, Std_Devs, Correlation));

   function Hbeta_Log_Radius_Light_Days_Budget
     (Luminosity_5100_Erg_S : Unc.Measured;
      S : Cfg.Settings := Cfg.Current_Default) return Unc.Budget_Result is
     (if Bad_Settings (S) then As_B (Failure (Out_Of_Range, "settings"))
      else Radius_Luminosity_Log_Radius_Light_Days_Budget
        (Radius_Set_Of (S), Luminosity_5100_Erg_S));

end Ricemath_Agn.Virial;
