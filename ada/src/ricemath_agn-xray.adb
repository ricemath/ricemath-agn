with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Agn.Xray is

   use Ada.Numerics.Long_Elementary_Functions;

   Pc_Per_Mpc : constant Real := 1.0e6;  --  exact
   Cm_Per_M   : constant Real := 100.0;  --  exact
   Series     : constant Real := 0.02;   --  a numerical switch

   function Sm (S : Cfg; Name : String) return Settings.Measured is
     (Settings.Get (S, Name).Value);

   --  g (x) = expm1 (x) / x and its derivative.
   procedure G_And_Derivative (X : Real; G, D : out Real) is
   begin
      if abs X < Series then
         G := 1.0 + X * (1.0 / 2.0 + X * (1.0 / 6.0 + X * (1.0 / 24.0
              + X * (1.0 / 120.0 + X * (1.0 / 720.0)))));
         D := 1.0 / 2.0 + X * (1.0 / 3.0 + X * (1.0 / 8.0 + X * (1.0 / 30.0
              + X * (1.0 / 144.0 + X * (1.0 / 840.0)))));
      else
         declare
            Em : constant Real := Unc.Expm1 (X);
         begin
            G := Em / X;
            D := (X * Exp (X) - Em) / (X * X);
         end;
      end if;
   end G_And_Derivative;

   --  Integral of the power law over a band, and its derivatives.
   procedure Band_Integral
     (Gamma, E1, E2 : Real; I, Dg, D1, D2 : out Real)
   is
      S    : constant Real := 2.0 - Gamma;
      L    : constant Real := Log (E2 / E1);
      X    : constant Real := S * L;
      G0, G1 : Real;
      Pow1 : constant Real := Exp (S * Log (E1));
      Di_Ds : Real;
   begin
      G_And_Derivative (X, G0, G1);
      I := Pow1 * L * G0;
      Di_Ds := I * Log (E1) + Pow1 * L * L * G1;
      Dg := -Di_Ds;
      D1 := -Exp ((S - 1.0) * Log (E1));
      D2 := Exp ((S - 1.0) * Log (E2));
   end Band_Integral;

   function Core_Ratio (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      pragma Unreferenced (S);
      Ifrom, Dg_F, D1_F, D2_F, Ito, Dg_T, D1_T, D2_T : Real;
   begin
      Band_Integral (V (1), V (2), V (3), Ifrom, Dg_F, D1_F, D2_F);
      Band_Integral (V (1), V (4), V (5), Ito, Dg_T, D1_T, D2_T);
      declare
         R : constant Real := Ito / Ifrom;
      begin
         return (Value => R,
                 Grad => [(Dg_T - R * Dg_F) / Ifrom, -R * D1_F / Ifrom,
                          -R * D2_F / Ifrom, D1_T / Ifrom, D2_T / Ifrom],
                 Sets => Unc.No_Terms);
      end;
   end Core_Ratio;

   function Core_Lum (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      F      : constant Real := V (1);
      D      : constant Real := V (2);
      Z      : constant Real := V (3);
      G      : constant Real := V (4);
      Parsec : constant Settings.Measured := Sm (S, "constants.parsec");
      D_Cm   : constant Real := D * Pc_Per_Mpc * Parsec.V * Cm_Per_M;
      K      : constant Real := (1.0 + Z) ** (G - 2.0);
      Value  : constant Real := 4.0 * Ada.Numerics.Pi * D_Cm * D_Cm * F * K;
      Terms  : Unc.Set_Terms := Unc.No_Terms;
   begin
      Terms (1) := (Parsec.SD, 2.0 * Value / Parsec.V);
      return (Value => Value,
              Grad => [Value / F, 2.0 * Value / D,
                       (G - 2.0) * Value / (1.0 + Z),
                       Value * Unc.Log1p (Z), 0.0],
              Sets => Terms);
   end Core_Lum;

   function Core_Mir (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      Icpt : constant Settings.Measured := Sm (S, "xray_mir.intercept");
      Slp  : constant Settings.Measured := Sm (S, "xray_mir.slope");
      Rx   : constant Settings.Measured := Sm (S, "xray_mir.log_reference_x");
      Ry   : constant Settings.Measured := Sm (S, "xray_mir.log_reference_y");
      Dx   : constant Real := V (1) - Rx.V;
      Terms : Unc.Set_Terms := Unc.No_Terms;
   begin
      Terms (1) := (Icpt.SD, 1.0);
      Terms (2) := (Slp.SD, Dx);
      Terms (3) := (Rx.SD, -Slp.V);
      Terms (4) := (Ry.SD, 1.0);
      return (Value => Ry.V + Icpt.V + Slp.V * Dx,
              Grad => [1 => Slp.V, others => 0.0], Sets => Terms);
   end Core_Mir;

   function Check_Bands (V : Unc.Real_Array) return Result is
   begin
      if not (V (2) < V (3)) then
         return Failure (Out_Of_Range, "from_high_kev");
      elsif not (V (4) < V (5)) then
         return Failure (Out_Of_Range, "to_high_kev");
      end if;
      return Success (0.0);
   end Check_Bands;

   function Lim_Ratio return Unc.Limit_Array is
     ([Unc.Any_Finite ("photon_index"), Unc.Above_Zero ("from_low_kev"),
       Unc.Above_Zero ("from_high_kev"), Unc.Above_Zero ("to_low_kev"),
       Unc.Above_Zero ("to_high_kev")]);
   function Lim_Lum return Unc.Limit_Array is
     ([Unc.Above_Zero ("flux_erg_s_cm2"),
       Unc.Above_Zero ("luminosity_distance_mpc"), Unc.From_Zero ("redshift"),
       Unc.Any_Finite ("photon_index")]);
   function Lim_Mir return Unc.Limit_Array is
     ([Unc.Any_Finite ("log_luminosity_12um_erg_s")]);

   function Power_Law_Band_Ratio
     (Photon_Index, From_Low_Kev, From_High_Kev, To_Low_Kev, To_High_Kev : Real)
      return Result is
     (Unc.Plain (Settings.Default_Settings, Lim_Ratio,
                 [Photon_Index, From_Low_Kev, From_High_Kev, To_Low_Kev,
                  To_High_Kev], Core_Ratio'Access, "power_law_band_ratio",
                 Uses_Settings => False, Pre => Check_Bands'Access));

   function Xray_Luminosity_Erg_S
     (Flux_Erg_S_Cm2, Luminosity_Distance_Mpc, Redshift, Photon_Index : Real;
      S : Settings.Settings := Settings.Current_Default) return Result is
     (Unc.Plain (S, Lim_Lum,
                 [Flux_Erg_S_Cm2, Luminosity_Distance_Mpc, Redshift,
                  Photon_Index], Core_Lum'Access, "xray_luminosity_erg_s"));

   function Log_Luminosity_2_10_Kev_From_Mir_Erg_S
     (Log_Luminosity_12um_Erg_S : Real;
      S : Settings.Settings := Settings.Current_Default) return Result is
     (Unc.Plain (S, Lim_Mir, [Log_Luminosity_12um_Erg_S], Core_Mir'Access,
                 "log_luminosity_2_10_kev_from_mir_erg_s"));

end Ricemath_Agn.Xray;
