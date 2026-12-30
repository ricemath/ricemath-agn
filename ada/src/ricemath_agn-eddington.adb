with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Agn.Eddington is

   use Ricemath_Agn.Settings;

   Erg_Per_Joule : constant Real := 1.0e7;  --  1 W = 1e7 erg/s
   Pi_4          : constant Real := 4.0 * Ada.Numerics.Pi;

   function C (S : Settings.Settings; Name : String) return Real is
     (Get (S, "constants." & Name).Value.V);

   function Finish (Value : Real; Out_Name : String) return Result is
     (if Is_Finite (Value) then Success (Value)
      else Failure (Not_Finite, Out_Name));

   --  The Rust crate: a bad argument or setting is OutOfRange, never NotFinite.
   function Bad_Settings (S : Settings.Settings) return Boolean is
     (not Is_Ok (Validate (S)));

   function Not_Positive (X : Real) return Boolean is
     (not (Is_Finite (X) and then X > 0.0));

   function Eddington_Luminosity_Erg_S
     (Mass_Msun : Real;
      S         : Settings.Settings := Settings.Current_Default) return Result is
   begin
      if Bad_Settings (S) then
         return Failure (Out_Of_Range, "settings");
      elsif Not_Positive (Mass_Msun) then
         return Failure (Out_Of_Range, "mass_msun");
      end if;
      return Finish
        (Erg_Per_Joule * Pi_4 * C (S, "solar_mass_parameter") * Mass_Msun
         * C (S, "proton_mass") * C (S, "speed_of_light")
         * Get (S, "electron_mean_molecular_weight").Value.V
         / C (S, "thomson_cross_section"), "mass_msun");
   end Eddington_Luminosity_Erg_S;

   function Eddington_Luminosity_Opacity_Erg_S
     (Mass_Msun, Opacity_Cm2_G : Real;
      S                        : Settings.Settings :=
        Settings.Current_Default) return Result is
   begin
      if Bad_Settings (S) then
         return Failure (Out_Of_Range, "settings");
      elsif Not_Positive (Mass_Msun) then
         return Failure (Out_Of_Range, "mass_msun");
      elsif Not_Positive (Opacity_Cm2_G) then
         return Failure (Out_Of_Range, "opacity_cm2_g");
      end if;
      --  kappa in cm^2/g is 0.1 kappa m^2/kg, so the factor 10 is exact.
      return Finish
        (Erg_Per_Joule * 10.0 * Pi_4 * C (S, "solar_mass_parameter")
         * Mass_Msun * C (S, "speed_of_light") / Opacity_Cm2_G, "mass_msun");
   end Eddington_Luminosity_Opacity_Erg_S;

   function Eddington_Ratio
     (Luminosity_Bol_Erg_S, Mass_Msun : Real;
      S                               : Settings.Settings :=
        Settings.Current_Default) return Result
   is
      L : Result;
   begin
      if Bad_Settings (S) then
         return Failure (Out_Of_Range, "settings");
      elsif Not_Positive (Luminosity_Bol_Erg_S) then
         return Failure (Out_Of_Range, "luminosity_bol_erg_s");
      elsif Not_Positive (Mass_Msun) then
         return Failure (Out_Of_Range, "mass_msun");
      end if;
      L := Eddington_Luminosity_Erg_S (Mass_Msun, S);
      if not Is_Ok (L) then
         return Failure (Not_Finite, "luminosity_bol_erg_s");
      end if;
      return Finish (Luminosity_Bol_Erg_S / L.Value, "luminosity_bol_erg_s");
   end Eddington_Ratio;

   function Rate_Value (S : Settings.Settings; Power, Eff : Real) return Real is
      Cl : constant Real := C (S, "speed_of_light");
      Msun : constant Real :=
        C (S, "solar_mass_parameter") / C (S, "gravitational_constant");
   begin
      return Power / Erg_Per_Joule * C (S, "julian_year")
        / (Eff * Cl * Cl * Msun);
   end Rate_Value;

   function Accretion_Rate_Msun_Yr
     (Luminosity_Bol_Erg_S : Real;
      S                    : Settings.Settings :=
        Settings.Current_Default) return Result is
   begin
      if Bad_Settings (S) then
         return Failure (Out_Of_Range, "settings");
      elsif Not_Positive (Luminosity_Bol_Erg_S) then
         return Failure (Out_Of_Range, "luminosity_bol_erg_s");
      end if;
      return Finish
        (Rate_Value (S, Luminosity_Bol_Erg_S,
                     Get (S, "radiative_efficiency").Value.V),
         "luminosity_bol_erg_s");
   end Accretion_Rate_Msun_Yr;

   function Eddington_Accretion_Rate_Msun_Yr
     (Mass_Msun : Real;
      S         : Settings.Settings := Settings.Current_Default) return Result
   is
      L : Result;
   begin
      if Bad_Settings (S) then
         return Failure (Out_Of_Range, "settings");
      elsif Not_Positive (Mass_Msun) then
         return Failure (Out_Of_Range, "mass_msun");
      end if;
      L := Eddington_Luminosity_Erg_S (Mass_Msun, S);
      if not Is_Ok (L) then
         return Failure (Not_Finite, "mass_msun");
      end if;
      return Finish
        (Rate_Value (S, L.Value, Get (S, "eddington_rate_efficiency").Value.V),
         "mass_msun");
   end Eddington_Accretion_Rate_Msun_Yr;

   --  The Salpeter time at ratio 1, in years.
   function Tau0 (S : Settings.Settings) return Real is
      E : constant Real := Get (S, "radiative_efficiency").Value.V;
   begin
      return E / (1.0 - E) * C (S, "thomson_cross_section")
        * C (S, "speed_of_light")
        / (Pi_4 * C (S, "gravitational_constant") * C (S, "proton_mass")
           * Get (S, "electron_mean_molecular_weight").Value.V
           * C (S, "julian_year"));
   end Tau0;

   function Salpeter_Time_Yr
     (Eddington_Ratio : Real;
      S               : Settings.Settings := Settings.Current_Default)
      return Result is
   begin
      if Bad_Settings (S) then
         return Failure (Out_Of_Range, "settings");
      elsif Not_Positive (Eddington_Ratio) then
         return Failure (Out_Of_Range, "eddington_ratio");
      end if;
      return Finish (Tau0 (S) / Eddington_Ratio, "eddington_ratio");
   end Salpeter_Time_Yr;

   function Mass_After_Growth_Msun
     (Mass_Msun, Eddington_Ratio, Time_Yr : Real;
      S                                   : Settings.Settings :=
        Settings.Current_Default) return Result is
   begin
      if Bad_Settings (S) then
         return Failure (Out_Of_Range, "settings");
      elsif Not_Positive (Mass_Msun) then
         return Failure (Out_Of_Range, "mass_msun");
      elsif Not_Positive (Eddington_Ratio) then
         return Failure (Out_Of_Range, "eddington_ratio");
      elsif not (Is_Finite (Time_Yr) and then Time_Yr >= 0.0) then
         return Failure (Out_Of_Range, "time_yr");
      end if;
      declare
         Q : constant Real := Time_Yr * Eddington_Ratio / Tau0 (S);
      begin
         if Q > 700.0 then
            return Failure (Not_Finite, "mass_msun");
         end if;
         return Finish
           (Mass_Msun * Ada.Numerics.Long_Elementary_Functions.Exp (Q),
            "mass_msun");
      end;
   end Mass_After_Growth_Msun;

   ---------------------------------------------------------------------
   --  Cores: value, gradient and the terms of the settings (Rust cores).

   function Cm (S : Cfg; Name : String) return Settings.Measured is
     (Get (S, "constants." & Name).Value);
   function Sm (S : Cfg; Name : String) return Settings.Measured is
     (Get (S, Name).Value);

   function Grad1 (X : Real) return Unc.Gradient_Array is
     [1 => X, others => 0.0];

   function A_Core (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      Gm : constant Settings.Measured := Cm (S, "solar_mass_parameter");
      Mp : constant Settings.Measured := Cm (S, "proton_mass");
      Cl : constant Settings.Measured := Cm (S, "speed_of_light");
      St : constant Settings.Measured := Cm (S, "thomson_cross_section");
      Mu : constant Settings.Measured := Sm (S, "electron_mean_molecular_weight");
      Value : constant Real :=
        Erg_Per_Joule * Pi_4 * Gm.V * V (1) * Mp.V * Cl.V * Mu.V / St.V;
   begin
      return (Value => Value, Grad => Grad1 (Value / V (1)),
              Sets => Unc.Rel (Value, [(Gm, 1.0), (Mp, 1.0), (Cl, 1.0),
                                       (Mu, 1.0), (St, -1.0)]));
   end A_Core;

   function B_Core (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      Gm : constant Settings.Measured := Cm (S, "solar_mass_parameter");
      Cl : constant Settings.Measured := Cm (S, "speed_of_light");
      Value : constant Real :=
        Erg_Per_Joule * 10.0 * Pi_4 * Gm.V * V (1) * Cl.V / V (2);
   begin
      return (Value => Value,
              Grad => [1 => Value / V (1), 2 => -Value / V (2), others => 0.0],
              Sets => Unc.Rel (Value, [(Gm, 1.0), (Cl, 1.0)]));
   end B_Core;

   function C_Core (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      St : constant Settings.Measured := Cm (S, "thomson_cross_section");
      Mu : constant Settings.Measured := Cm (S, "atomic_mass_constant");
      K  : constant Real := 10.0 * St.V / (2.0 * Mu.V);
      Value : constant Real := K * (1.0 + V (1));
   begin
      return (Value => Value, Grad => Grad1 (K),
              Sets => Unc.Rel (Value, [(St, 1.0), (Mu, -1.0)]));
   end C_Core;

   function D_Core (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      A : constant Unc.Core := A_Core (S, [V (2)]);
      Value : constant Real := V (1) / A.Value;
      Terms : Unc.Set_Terms := Unc.No_Terms;
   begin
      for I in Terms'Range loop
         Terms (I) := (A.Sets (I).SD, -Value / A.Value * A.Sets (I).D);
      end loop;
      return (Value => Value,
              Grad => [1 => Value / V (1), 2 => -Value / V (2), others => 0.0],
              Sets => Terms);
   end D_Core;

   function E_Core (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      Eta : constant Settings.Measured := Sm (S, "radiative_efficiency");
      Value : constant Real := Rate_Value (S, V (1), Eta.V);
   begin
      return (Value => Value, Grad => Grad1 (Value / V (1)),
              Sets => Unc.Rel (Value, [(Eta, -1.0),
                                       (Cm (S, "speed_of_light"), -2.0),
                                       (Cm (S, "julian_year"), 1.0),
                                       (Cm (S, "gravitational_constant"), 1.0),
                                       (Cm (S, "solar_mass_parameter"), -1.0)]));
   end E_Core;

   function F_Core (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      Kappa : constant Settings.Measured := Sm (S, "eddington_rate_efficiency");
      Value : constant Real := Rate_Value (S, A_Core (S, V).Value, Kappa.V);
   begin
      return (Value => Value, Grad => Grad1 (Value / V (1)),
              Sets => Unc.Rel (Value, [(Kappa, -1.0),
                                       (Cm (S, "speed_of_light"), -1.0),
                                       (Cm (S, "julian_year"), 1.0),
                                       (Cm (S, "gravitational_constant"), 1.0),
                                       (Cm (S, "proton_mass"), 1.0),
                                       (Sm (S, "electron_mean_molecular_weight"), 1.0),
                                       (Cm (S, "thomson_cross_section"), -1.0)]));
   end F_Core;

   --  The Salpeter time at ratio 1 and the derivative of its logarithm.
   procedure Tau0_Terms
     (S : Cfg; Value : out Real; Terms : out Unc.Set_Terms)
   is
      St  : constant Settings.Measured := Cm (S, "thomson_cross_section");
      Cl  : constant Settings.Measured := Cm (S, "speed_of_light");
      G   : constant Settings.Measured := Cm (S, "gravitational_constant");
      Mp  : constant Settings.Measured := Cm (S, "proton_mass");
      Yr  : constant Settings.Measured := Cm (S, "julian_year");
      Eta : constant Settings.Measured := Sm (S, "radiative_efficiency");
      Mu  : constant Settings.Measured := Sm (S, "electron_mean_molecular_weight");
      E   : constant Real := Eta.V;
      D   : constant Unc.Rel_Items :=
        [(Eta, 0.0), (St, 0.0), (Cl, 0.0), (G, 0.0), (Mp, 0.0), (Mu, 0.0),
         (Yr, 0.0)];
      Dln : constant Unc.Real_Array :=
        [1.0 / (E * (1.0 - E)), 1.0 / St.V, 1.0 / Cl.V, -1.0 / G.V,
         -1.0 / Mp.V, -1.0 / Mu.V, -1.0 / Yr.V];
   begin
      Value := Tau0 (S);
      Terms := Unc.No_Terms;
      for I in D'Range loop
         Terms (I) := (D (I).M.SD, Dln (I));
      end loop;
   end Tau0_Terms;

   function G_Core (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      T0    : Real;
      Terms : Unc.Set_Terms;
      Out_T : Unc.Set_Terms := Unc.No_Terms;
   begin
      Tau0_Terms (S, T0, Terms);
      declare
         Value : constant Real := T0 / V (1);
      begin
         for I in Terms'Range loop
            Out_T (I) := (Terms (I).SD, Value * Terms (I).D);
         end loop;
         return (Value => Value, Grad => Grad1 (-Value / V (1)),
                 Sets => Out_T);
      end;
   end G_Core;

   function H_Core (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      T0    : Real;
      Terms : Unc.Set_Terms;
      Out_T : Unc.Set_Terms := Unc.No_Terms;
   begin
      Tau0_Terms (S, T0, Terms);
      declare
         Q : constant Real := V (3) * V (2) / T0;
      begin
         if Q > 700.0 then
            return (Value => Plus_Infinity, others => <>);
         end if;
         declare
            Growth : constant Real :=
              Ada.Numerics.Long_Elementary_Functions.Exp (Q);
            Value  : constant Real := V (1) * Growth;
         begin
            for I in Terms'Range loop
               Out_T (I) := (Terms (I).SD, Value * (-Q) * Terms (I).D);
            end loop;
            return (Value => Value,
                    Grad => [1 => Growth, 2 => Value * V (3) / T0,
                             3 => Value * V (2) / T0, others => 0.0],
                    Sets => Out_T);
         end;
      end;
   end H_Core;

   --  The thin-disc relation of the set field Prefix.
   function Thin_Core
     (S : Cfg; Prefix : String; V : Unc.Real_Array) return Unc.Core
   is
      use Ada.Numerics.Long_Elementary_Functions;
      Coef : constant Settings.Measured := Sm (S, Prefix & ".coefficient");
      A    : constant Settings.Measured := Sm (S, Prefix & ".luminosity_exponent");
      B    : constant Settings.Measured := Sm (S, Prefix & ".mass_exponent");
      Lref : constant Settings.Measured := Sm (S, Prefix & ".reference_luminosity");
      Mref : constant Settings.Measured := Sm (S, Prefix & ".reference_mass");
      X    : constant Real := V (1) / Lref.V / V (3);
      Y    : constant Real := V (2) / Mref.V;
      Value : constant Real := Coef.V * (X ** A.V) * (Y ** B.V);
      Terms : Unc.Set_Terms := Unc.No_Terms;
   begin
      Terms (1) := (Coef.SD, Value / Coef.V);
      Terms (2) := (A.SD, Value * Log (X));
      Terms (3) := (B.SD, Value * Log (Y));
      Terms (4) := (Lref.SD, -A.V * Value / Lref.V);
      Terms (5) := (Mref.SD, -B.V * Value / Mref.V);
      return (Value => Value,
              Grad => [1 => A.V * Value / V (1), 2 => B.V * Value / V (2),
                       3 => -A.V * Value / V (3), others => 0.0],
              Sets => Terms);
   end Thin_Core;

   function I_Core (S : Cfg; V : Unc.Real_Array) return Unc.Core is
     (Thin_Core (S, "thin_disc_rate", V));
   function J_Core (S : Cfg; V : Unc.Real_Array) return Unc.Core is
     (Thin_Core (S, "thin_disc_dimensionless_rate", V));

   function Lim_A return Unc.Limit_Array is ([Unc.Above_Zero ("mass_msun")]);
   function Lim_B return Unc.Limit_Array is
     ([Unc.Above_Zero ("mass_msun"), Unc.Above_Zero ("opacity_cm2_g")]);
   function Lim_C return Unc.Limit_Array is
     ([Unc.Unit_Closed ("hydrogen_mass_fraction")]);
   function Lim_D return Unc.Limit_Array is
     ([Unc.Above_Zero ("luminosity_bol_erg_s"), Unc.Above_Zero ("mass_msun")]);
   function Lim_E return Unc.Limit_Array is
     ([Unc.Above_Zero ("luminosity_bol_erg_s")]);
   function Lim_F return Unc.Limit_Array is ([Unc.Above_Zero ("mass_msun")]);
   function Lim_G return Unc.Limit_Array is
     ([Unc.Above_Zero ("eddington_ratio")]);
   function Lim_H return Unc.Limit_Array is
     ([Unc.Above_Zero ("mass_msun"), Unc.Above_Zero ("eddington_ratio"),
       Unc.From_Zero ("time_yr")]);
   function Lim_I return Unc.Limit_Array is
     ([Unc.Above_Zero ("luminosity_opt_erg_s"), Unc.Above_Zero ("mass_msun"),
       Unc.Between_Zero_One ("cos_inclination")]);
   function Lim_J return Unc.Limit_Array is
     ([Unc.Above_Zero ("luminosity_5100_erg_s"), Unc.Above_Zero ("mass_msun"),
       Unc.Between_Zero_One ("cos_inclination")]);

   function Electron_Scattering_Opacity_Cm2_G
     (Hydrogen_Mass_Fraction : Real;
      S                      : Settings.Settings :=
        Settings.Current_Default) return Result is
     (Unc.Plain (S, Lim_C, [Hydrogen_Mass_Fraction], C_Core'Access,
                 "hydrogen_mass_fraction"));

   function Accretion_Rate_Thin_Disc_Msun_Yr
     (Luminosity_Opt_Erg_S, Mass_Msun, Cos_Inclination : Real;
      S                                                : Settings.Settings :=
        Settings.Current_Default) return Result is
     (Unc.Plain (S, Lim_I, [Luminosity_Opt_Erg_S, Mass_Msun, Cos_Inclination],
                 I_Core'Access, "luminosity_opt_erg_s"));

   function Dimensionless_Accretion_Rate_Thin_Disc
     (Luminosity_5100_Erg_S, Mass_Msun, Cos_Inclination : Real;
      S                                                 : Settings.Settings :=
        Settings.Current_Default) return Result is
     (Unc.Plain (S, Lim_J, [Luminosity_5100_Erg_S, Mass_Msun, Cos_Inclination],
                 J_Core'Access, "luminosity_5100_erg_s"));

end Ricemath_Agn.Eddington;
