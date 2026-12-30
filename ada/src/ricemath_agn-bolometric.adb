with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Agn.Tables;

package body Ricemath_Agn.Bolometric is

   use Ada.Numerics.Long_Elementary_Functions;

   subtype Measured is Settings.Measured;
   type Cal_Array is array (1 .. 3) of Measured;

   --  The coefficients bound by the last Bind_* call of this task.
   Cal   : Cal_Array := [others => (0.0, 0.0)];
   Floor : Real := 0.0;
   pragma Thread_Local_Storage (Cal);
   pragma Thread_Local_Storage (Floor);

   Erg_S_Per_W   : constant Real := 1.0e7;           --  exact
   Angstrom_2500 : constant Real := 2500.0 / 1.0e10;  --  exact, in metres
   Ev_2000       : constant Real := 2000.0;           --  exact: 2 keV in eV
   Ln_10         : constant Real := Log (10.0);

   function Log10 (X : Real) return Real is (Log (X, 10.0));

   --  X ** Y; a base that has no real power gives infinity (Not_Finite).
   function Pow (X, Y : Real) return Real is
     (if X > 0.0 then X ** Y else Plus_Infinity);

   function Sm (S : Cfg; Name : String) return Measured is
     (Settings.Get (S, Name).Value);

   function Valid (S : Cfg) return Result is
     (if Is_Ok (Settings.Validate (S)) then Success (0.0)
      else Failure (Out_Of_Range, "settings"));

   --  The coefficient Name of the shipped calibration set Key.
   function Find (Key, Name : String; M : out Measured) return Boolean is
   begin
      for R of Tables.Calibration_Coefs loop
         if Str (R.Set_Key) = Key and then Str (R.Name) = Name then
            M := (R.V, R.SD);
            return True;
         end if;
      end loop;
      M := (0.0, 0.0);
      return False;
   end Find;

   function Scatter_Of (Set_Key : String) return Real is
      M : Measured;
   begin
      return (if Find (Set_Key, "scatter", M) then M.V else 0.0);
   end Scatter_Of;

   function Bind_Const (S : Cfg; Set_Key : String) return Result is
      pragma Unreferenced (S);
   begin
      if not Find (Set_Key, "factor", Cal (1))
        or else not (Is_Finite (Cal (1).V) and then Cal (1).V > 0.0)
      then
         return Failure (Out_Of_Range, "set");
      end if;
      return Success (0.0);
   end Bind_Const;

   function Bind_Power (S : Cfg; Set_Key : String) return Result is
      pragma Unreferenced (S);
   begin
      if not (Find (Set_Key, "coefficient", Cal (1))
              and then Find (Set_Key, "exponent", Cal (2))
              and then Find (Set_Key, "reference_luminosity_erg_s", Cal (3)))
        or else not (Is_Finite (Cal (1).V) and then Cal (1).V > 0.0
                     and then Is_Finite (Cal (2).V)
                     and then Is_Finite (Cal (3).V) and then Cal (3).V > 0.0)
      then
         return Failure (Out_Of_Range, "set");
      end if;
      return Success (0.0);
   end Bind_Power;

   --  The settings are valid; Floor is the solar luminosity in erg/s.
   function Bind_Sun (S : Cfg) return Result is
      V : constant Result := Valid (S);
   begin
      if not Is_Ok (V) then
         return V;
      end if;
      Floor := Sm (S, "constants.solar_luminosity").V * Erg_S_Per_W;
      return Success (0.0);
   end Bind_Sun;

   function Bind_Bol (S : Cfg) return Result is (Bind_Sun (S));
   function Bind_X (S : Cfg) return Result is (Bind_Sun (S));
   function Bind_Alpha (S : Cfg) return Result is (Valid (S));
   function Bind_Lx_Luv (S : Cfg) return Result is (Valid (S));
   function Bind_Alpha_Exp (S : Cfg) return Result is (Valid (S));

   function Bind_Band (S : Cfg; Band : Continuum_Band) return Result is
      V : constant Result := Valid (S);
      Key : constant String :=
        (case Band is
            when Angstrom_5100 => "continuum_corrections.factor_5100",
            when Angstrom_3000 => "continuum_corrections.factor_3000",
            when Angstrom_1350 => "continuum_corrections.factor_1350");
   begin
      if not Is_Ok (V) then
         return V;
      end if;
      Cal (1) := Sm (S, Key);
      return Success (0.0);
   end Bind_Band;

   function Core_Const (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      pragma Unreferenced (S);
      Terms : Unc.Set_Terms := Unc.No_Terms;
   begin
      Terms (1) := (Cal (1).SD, V (1));
      return (Value => Cal (1).V * V (1), Grad => [1 => Cal (1).V, others => 0.0],
              Sets => Terms);
   end Core_Const;

   function Core_Band (S : Cfg; V : Unc.Real_Array) return Unc.Core is
     (Core_Const (S, V));

   function Core_Power (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      pragma Unreferenced (S);
      C, E, R : Measured;
      Ratio_L, Value : Real;
      Terms : Unc.Set_Terms := Unc.No_Terms;
   begin
      C := Cal (1);
      E := Cal (2);
      R := Cal (3);
      Ratio_L := V (1) / R.V;
      Value := C.V * Pow (Ratio_L, E.V) * V (1);
      Terms (1) := (C.SD, Value / C.V);
      Terms (2) := (E.SD, Value * Log (Ratio_L));
      Terms (3) := (R.SD, -Value * E.V / R.V);
      return (Value => Value,
              Grad => [1 => Value * (1.0 + E.V) / V (1), others => 0.0],
              Sets => Terms);
   end Core_Power;

   --  K (L), its derivative and the four terms of the settings of the set Field.
   procedure K_Of
     (S : Cfg; Field : String; L : Real; K, Dk : out Real;
      Terms : out Unc.Set_Terms)
   is
      Sun : constant Measured := Sm (S, "constants.solar_luminosity");
      A   : constant Measured := Sm (S, Field & ".a");
      B   : constant Measured := Sm (S, Field & ".b");
      C   : constant Measured := Sm (S, Field & ".c");
      X   : constant Real := Log10 (L / (Sun.V * Erg_S_Per_W));
      T   : constant Real := Pow (X / B.V, C.V);
      Dk_Dx : constant Real := A.V * C.V * T / X;
   begin
      K := A.V * (1.0 + T);
      Dk := Dk_Dx / (L * Ln_10);
      Terms := Unc.No_Terms;
      Terms (1) := (A.SD, 1.0 + T);
      Terms (2) := (B.SD, -A.V * C.V * T / B.V);
      Terms (3) := (C.SD, A.V * T * Log (X / B.V));
      Terms (4) := (Sun.SD, -Dk_Dx / (Sun.V * Ln_10));
   end K_Of;

   function Core_Bol (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      K, Dk : Real;
      Terms : Unc.Set_Terms;
   begin
      K_Of (S, "xray_correction_from_bol", V (1), K, Dk, Terms);
      return (Value => K, Grad => [1 => Dk, others => 0.0], Sets => Terms);
   end Core_Bol;

   function Core_X (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      K, Dk : Real;
      Terms : Unc.Set_Terms;
   begin
      K_Of (S, "xray_correction_from_x", V (1), K, Dk, Terms);
      for I in 1 .. 4 loop
         Terms (I).D := Terms (I).D * V (1);
      end loop;
      return (Value => K * V (1), Grad => [1 => K + V (1) * Dk, others => 0.0],
              Sets => Terms);
   end Core_X;

   function Core_Alpha (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      C : constant Measured := Sm (S, "constants.speed_of_light");
      E : constant Measured := Sm (S, "constants.elementary_charge");
      H : constant Measured := Sm (S, "constants.planck_constant");
      Nu_X : constant Real := Ev_2000 * E.V / H.V;
      Nu_O : constant Real := C.V / Angstrom_2500;
      D    : constant Real := Log10 (Nu_X / Nu_O);
      Value : constant Real := Log10 (V (2) / V (1)) / D;
      K    : constant Real := -Value / D / Ln_10;
      Terms : Unc.Set_Terms := Unc.No_Terms;
   begin
      Terms (1) := (C.SD, -K / C.V);
      Terms (2) := (E.SD, K / E.V);
      Terms (3) := (H.SD, -K / H.V);
      return (Value => Value,
              Grad => [1 => -1.0 / (V (1) * Ln_10 * D),
                       2 => 1.0 / (V (2) * Ln_10 * D), others => 0.0],
              Sets => Terms);
   end Core_Alpha;

   function Loglin (S : Cfg; Field : String; V : Unc.Real_Array) return Unc.Core is
      Icpt : constant Measured := Sm (S, Field & ".intercept");
      Slp  : constant Measured := Sm (S, Field & ".slope");
      Rx   : constant Measured := Sm (S, Field & ".log_reference_x");
      Ry   : constant Measured := Sm (S, Field & ".log_reference_y");
      Dx   : constant Real := V (1) - Rx.V;
      Terms : Unc.Set_Terms := Unc.No_Terms;
   begin
      Terms (1) := (Icpt.SD, 1.0);
      Terms (2) := (Slp.SD, Dx);
      Terms (3) := (Rx.SD, -Slp.V);
      Terms (4) := (Ry.SD, 1.0);
      return (Value => Ry.V + Icpt.V + Slp.V * Dx,
              Grad => [1 => Slp.V, others => 0.0], Sets => Terms);
   end Loglin;

   function Core_Lx_Luv (S : Cfg; V : Unc.Real_Array) return Unc.Core is
     (Loglin (S, "lx_luv", V));
   function Core_Alpha_Exp (S : Cfg; V : Unc.Real_Array) return Unc.Core is
     (Loglin (S, "alpha_ox_luv", V));

   function Pre_Bol (V : Unc.Real_Array) return Result is
     (if V (1) > Floor then Success (0.0)
      else Failure (Out_Of_Range, "luminosity_bol_erg_s"));
   function Pre_X (V : Unc.Real_Array) return Result is
     (if V (1) > Floor then Success (0.0)
      else Failure (Out_Of_Range, "luminosity_2_10_kev_erg_s"));

   function Lim_Const return Unc.Limit_Array is
     ([Unc.Above_Zero ("luminosity_erg_s")]);
   function Lim_Power return Unc.Limit_Array is (Lim_Const);
   function Lim_Band return Unc.Limit_Array is (Lim_Const);
   function Lim_Bol return Unc.Limit_Array is
     ([Unc.Above_Zero ("luminosity_bol_erg_s")]);
   function Lim_X return Unc.Limit_Array is
     ([Unc.Above_Zero ("luminosity_2_10_kev_erg_s")]);
   function Lim_Alpha return Unc.Limit_Array is
     ([Unc.Above_Zero ("luminosity_2500_erg_s_hz"),
       Unc.Above_Zero ("luminosity_2_kev_erg_s_hz")]);
   function Lim_Lx_Luv return Unc.Limit_Array is
     ([Unc.Any_Finite ("log_luminosity_2500_erg_s_hz")]);
   function Lim_Alpha_Exp return Unc.Limit_Array is (Lim_Lx_Luv);

   function Run
     (B : Result; S : Cfg; Limits : Unc.Limit_Array; V : Unc.Real_Array;
      Fn : Unc.Core_Fn; Name : String; Settings_Used : Boolean := True;
      Pre : Unc.Pre_Fn := null) return Result is
     (if Is_Ok (B) then Unc.Plain (S, Limits, V, Fn, Name, Settings_Used, Pre)
      else B);

   function Bolometric_Luminosity_Constant_Erg_S
     (Set_Key : String; Luminosity_Erg_S : Real) return Result is
     (Run (Bind_Const (Settings.Default_Settings, Set_Key),
           Settings.Default_Settings, Lim_Const, [Luminosity_Erg_S],
           Core_Const'Access, "luminosity_erg_s", False));

   function Bolometric_Luminosity_Power_Law_Erg_S
     (Set_Key : String; Luminosity_Erg_S : Real) return Result is
     (Run (Bind_Power (Settings.Default_Settings, Set_Key),
           Settings.Default_Settings, Lim_Power, [Luminosity_Erg_S],
           Core_Power'Access, "luminosity_erg_s", False));

   function Xray_Bolometric_Correction
     (Luminosity_Bol_Erg_S : Real; S : Cfg := Settings.Current_Default)
      return Result is
     (Run (Bind_Bol (S), S, Lim_Bol, [Luminosity_Bol_Erg_S], Core_Bol'Access,
           "luminosity_bol_erg_s", True, Pre_Bol'Access));

   function Bolometric_Luminosity_Xray_Erg_S
     (Luminosity_2_10_Kev_Erg_S : Real; S : Cfg := Settings.Current_Default)
      return Result is
     (Run (Bind_X (S), S, Lim_X, [Luminosity_2_10_Kev_Erg_S], Core_X'Access,
           "luminosity_2_10_kev_erg_s", True, Pre_X'Access));

   function Alpha_Ox
     (Luminosity_2500_Erg_S_Hz, Luminosity_2_Kev_Erg_S_Hz : Real;
      S : Cfg := Settings.Current_Default) return Result is
     (Run (Bind_Alpha (S), S, Lim_Alpha,
           [Luminosity_2500_Erg_S_Hz, Luminosity_2_Kev_Erg_S_Hz],
           Core_Alpha'Access, "luminosity_2500_erg_s_hz"));

   function Bolometric_Luminosity_Continuum_Erg_S
     (Band : Continuum_Band; Luminosity_Erg_S : Real;
      S : Cfg := Settings.Current_Default) return Result is
     (Run (Bind_Band (S, Band), S, Lim_Band, [Luminosity_Erg_S],
           Core_Band'Access, "luminosity_erg_s"));

   function Log_Luminosity_2_Kev_Erg_S_Hz
     (Log_Luminosity_2500_Erg_S_Hz : Real; S : Cfg := Settings.Current_Default)
      return Result is
     (Run (Bind_Lx_Luv (S), S, Lim_Lx_Luv, [Log_Luminosity_2500_Erg_S_Hz],
           Core_Lx_Luv'Access, "log_luminosity_2_kev_erg_s_hz"));

   function Alpha_Ox_Expected
     (Log_Luminosity_2500_Erg_S_Hz : Real; S : Cfg := Settings.Current_Default)
      return Result is
     (Run (Bind_Alpha_Exp (S), S, Lim_Alpha_Exp, [Log_Luminosity_2500_Erg_S_Hz],
           Core_Alpha_Exp'Access, "alpha_ox_expected"));

end Ricemath_Agn.Bolometric;
