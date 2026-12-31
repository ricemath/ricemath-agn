with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Agn.Outflow is

   use Ada.Numerics.Long_Elementary_Functions;

   Erg_Per_Joule : constant Real := 1.0e7;  --  exact: 1 W = 1e7 erg/s
   Dyn_Per_Newton : constant Real := 1.0e5;  --  exact: 1 N = 1e5 dyn
   M_Per_Km      : constant Real := 1.0e3;  --  exact
   Ln_10 : constant Real := 2.302585092994045684017991454684364;

   type Pct_Array is array (1 .. 5) of Real;
   Pct : constant Pct_Array := [1.0 / 20.0, 1.0 / 10.0, 1.0 / 2.0, 9.0 / 10.0, 19.0 / 20.0];

   function Sm (S : Cfg; Name : String) return Settings.Measured is
     (Settings.Get (S, Name).Value);

   --  The solar mass in kilograms and its standard deviation.
   function Solar_Mass (S : Cfg) return Settings.Measured is
      Gm : constant Settings.Measured := Sm (S, "constants.solar_mass_parameter");
      G  : constant Settings.Measured := Sm (S, "constants.gravitational_constant");
      Value : constant Real := Gm.V / G.V;
      Rg    : constant Real := G.SD / G.V;
      Rgm   : constant Real := Gm.SD / Gm.V;
   begin
      return (V => Value, SD => Value * Sqrt (Rg * Rg + Rgm * Rgm));
   end Solar_Mass;

   function Core_Vmax (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      K : constant Settings.Measured := Sm (S, "outflow_velocity_sigma_factor");
      Sign : constant Real := (if V (1) < 0.0 then -1.0 else 1.0);
      T : Unc.Set_Terms := Unc.No_Terms;
   begin
      T (1) := (K.SD, V (2));
      return (Value => abs V (1) + K.V * V (2),
              Grad => [Sign, K.V, 0.0, 0.0, 0.0], Sets => T);
   end Core_Vmax;
   function Lim_Vmax return Unc.Limit_Array is
     ([Unc.Any_Finite ("velocity_shift_km_s"), Unc.From_Zero ("sigma_km_s")]);

   function Outflow_Max_Velocity_Km_S
     (Velocity_Shift_Km_S, Sigma_Km_S : Real; S : Settings.Settings :=
        Settings.Current_Default) return Result is
     (Unc.Plain (S, Lim_Vmax, [Velocity_Shift_Km_S, Sigma_Km_S], Core_Vmax'Access,
                 "velocity_shift_km_s"));

   --  Gas mass: mass * c * l * density_ref / (luminosity_ref * n * 10**x).
   function Core_Mass
     (S : Cfg; V : Unc.Real_Array; Prefix : String; Oiii : Boolean) return Unc.Core
   is
      Mass : constant Settings.Measured := Sm (S, Prefix & ".mass_msun");
      Lref : constant Settings.Measured := Sm (S, Prefix & ".luminosity_ref_erg_s");
      Dref : constant Settings.Measured := Sm (S, Prefix & ".density_ref_cm3");
      C    : constant Settings.Measured := Sm (S, "density_condensation_factor");
      Ten  : constant Real := (if Oiii then 10.0 ** V (3) else 1.0);
      Value : constant Real :=
        Mass.V * C.V * V (1) * Dref.V / (Lref.V * V (2) * Ten);
      T : Unc.Set_Terms := Unc.No_Terms;
   begin
      T (1) := (Mass.SD, Value / Mass.V);
      T (2) := (Lref.SD, -Value / Lref.V);
      T (3) := (Dref.SD, Value / Dref.V);
      T (4) := (C.SD, Value / C.V);
      return (Value => Value,
              Grad => [Value / V (1), -Value / V (2),
                       (if Oiii then -Value * Ln_10 else 0.0), 0.0, 0.0],
              Sets => T);
   end Core_Mass;

   function Core_Hbeta (S : Cfg; V : Unc.Real_Array) return Unc.Core is
     (Core_Mass (S, V, "gas_mass_hbeta", False));
   function Core_Halpha (S : Cfg; V : Unc.Real_Array) return Unc.Core is
     (Core_Mass (S, V, "gas_mass_halpha", False));
   function Core_Oiii (S : Cfg; V : Unc.Real_Array) return Unc.Core is
     (Core_Mass (S, V, "gas_mass_oiii", True));

   function Lim_Balmer return Unc.Limit_Array is
     ([Unc.Above_Zero ("luminosity_erg_s"), Unc.Above_Zero ("density_cm3")]);
   function Lim_Oiii return Unc.Limit_Array is
     ([Unc.Above_Zero ("luminosity_erg_s"), Unc.Above_Zero ("density_cm3"),
       Unc.Any_Finite ("log_oxygen_to_solar")]);

   function Ionised_Gas_Mass_Balmer_Msun
     (Line : Gas_Mass_Line; Luminosity_Erg_S, Density_Cm3 : Real;
      S : Settings.Settings := Settings.Current_Default) return Result is
     (case Line is
        when Hbeta =>
          Unc.Plain (S, Lim_Balmer, [Luminosity_Erg_S, Density_Cm3],
                     Core_Hbeta'Access, "luminosity_erg_s"),
        when Halpha =>
          Unc.Plain (S, Lim_Balmer, [Luminosity_Erg_S, Density_Cm3],
                     Core_Halpha'Access, "luminosity_erg_s"),
        when Oiii_5007 => Failure (Out_Of_Range, "line"));

   function Ionised_Gas_Mass_Oiii_Msun
     (Luminosity_Erg_S, Density_Cm3, Log_Oxygen_To_Solar : Real;
      S : Settings.Settings := Settings.Current_Default) return Result is
     (Unc.Plain (S, Lim_Oiii, [Luminosity_Erg_S, Density_Cm3, Log_Oxygen_To_Solar],
                 Core_Oiii'Access, "luminosity_erg_s"));

   function Core_Rate (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      B  : constant Settings.Measured := Sm (S, "outflow_geometry_factor");
      Pc : constant Settings.Measured := Sm (S, "constants.parsec");
      Jy : constant Settings.Measured := Sm (S, "constants.julian_year");
      K  : constant Real := B.V * Jy.V / Pc.V;
      Value : constant Real := K * V (1) * V (2) / V (3);
      T : Unc.Set_Terms := Unc.No_Terms;
   begin
      T (1) := (B.SD, Value / B.V);
      T (2) := (Pc.SD, -Value / Pc.V);
      T (3) := (Jy.SD, Value / Jy.V);
      return (Value => Value,
              Grad => [K * V (2) / V (3), K * V (1) / V (3), -Value / V (3), 0.0, 0.0],
              Sets => T);
   end Core_Rate;
   function Lim_Rate return Unc.Limit_Array is
     ([Unc.From_Zero ("mass_msun"), Unc.From_Zero ("velocity_km_s"),
       Unc.Above_Zero ("radius_kpc")]);

   function Mass_Outflow_Rate_Msun_Yr
     (Mass_Msun, Velocity_Km_S, Radius_Kpc : Real;
      S : Settings.Settings := Settings.Current_Default) return Result is
     (Unc.Plain (S, Lim_Rate, [Mass_Msun, Velocity_Km_S, Radius_Kpc],
                 Core_Rate'Access, "mass_msun"));

   function Core_Power (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      M  : constant Settings.Measured := Solar_Mass (S);
      Jy : constant Settings.Measured := Sm (S, "constants.julian_year");
      K  : constant Real := Erg_Per_Joule * M.V / Jy.V * M_Per_Km * M_Per_Km / 2.0;
      Q  : constant Real := V (2) * V (2) + 3.0 * V (3) * V (3);
      Value : constant Real := K * V (1) * Q;
      T : Unc.Set_Terms := Unc.No_Terms;
   begin
      T (1) := (M.SD, Value / M.V);
      T (2) := (Jy.SD, -Value / Jy.V);
      return (Value => Value,
              Grad => [K * Q, K * V (1) * 2.0 * V (2), K * V (1) * 6.0 * V (3), 0.0, 0.0],
              Sets => T);
   end Core_Power;
   function Lim_Power return Unc.Limit_Array is
     ([Unc.From_Zero ("mass_rate_msun_yr"), Unc.From_Zero ("velocity_km_s"),
       Unc.From_Zero ("sigma_km_s")]);

   function Outflow_Kinetic_Power_Erg_S
     (Mass_Rate_Msun_Yr, Velocity_Km_S, Sigma_Km_S : Real;
      S : Settings.Settings := Settings.Current_Default) return Result is
     (Unc.Plain (S, Lim_Power, [Mass_Rate_Msun_Yr, Velocity_Km_S, Sigma_Km_S],
                 Core_Power'Access, "mass_rate_msun_yr"));

   function Core_Mom (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      M  : constant Settings.Measured := Solar_Mass (S);
      Jy : constant Settings.Measured := Sm (S, "constants.julian_year");
      K  : constant Real := Dyn_Per_Newton * M.V / Jy.V * M_Per_Km;
      Value : constant Real := K * V (1) * V (2);
      T : Unc.Set_Terms := Unc.No_Terms;
   begin
      T (1) := (M.SD, Value / M.V);
      T (2) := (Jy.SD, -Value / Jy.V);
      return (Value => Value, Grad => [K * V (2), K * V (1), 0.0, 0.0, 0.0],
              Sets => T);
   end Core_Mom;
   function Lim_Mom return Unc.Limit_Array is
     ([Unc.From_Zero ("mass_rate_msun_yr"), Unc.From_Zero ("velocity_km_s")]);

   function Outflow_Momentum_Rate_Dyn
     (Mass_Rate_Msun_Yr, Velocity_Km_S : Real;
      S : Settings.Settings := Settings.Current_Default) return Result is
     (Unc.Plain (S, Lim_Mom, [Mass_Rate_Msun_Yr, Velocity_Km_S], Core_Mom'Access,
                 "mass_rate_msun_yr"));

   ------------------------------------------------------------ line velocities

   function Fail (Argument : String) return Line_Velocities is
      R : constant Result := Failure (Out_Of_Range, Argument);
   begin
      return (Status => R.Status, Argument => R.Argument, Reason => R.Reason,
              others => <>);
   end Fail;

   function Derived (V : Pct_Array) return Line_Velocities is
      W80 : constant Real := V (4) - V (2);
      R : Line_Velocities;
   begin
      if W80 = 0.0 or else W80 /= W80 then
         return Fail ("velocity_km_s");
      end if;
      R := (Status => Ok, Argument => <>, Reason => <>,
              V05_Km_S => V (1), V10_Km_S => V (2), V50_Km_S => V (3),
              V90_Km_S => V (4), V95_Km_S => V (5), W80_Km_S => W80,
              W90_Km_S => V (5) - V (1), Offset_Km_S => (V (1) + V (5)) / 2.0,
              Asymmetry => ((V (4) - V (3)) - (V (3) - V (2))) / W80);
      if not (R.V05_Km_S = R.V05_Km_S and then R.V10_Km_S = R.V10_Km_S
              and then R.V50_Km_S = R.V50_Km_S and then R.V90_Km_S = R.V90_Km_S
              and then R.V95_Km_S = R.V95_Km_S and then R.W90_Km_S = R.W90_Km_S
              and then R.Offset_Km_S = R.Offset_Km_S and then R.Asymmetry = R.Asymmetry) then
         return Fail ("velocity_km_s");
      end if;
      return R;
   end Derived;

   function Profile_Velocities
     (Velocity_Km_S, Flux : Unc.Real_Array) return Line_Velocities
   is
      N : constant Natural := Flux'Length;
      Vf : constant Integer := Velocity_Km_S'First;
      Ff : constant Integer := Flux'First;
      function Vel (K : Natural) return Real is (Velocity_Km_S (Vf + K));
      function Flx (K : Natural) return Real is (Flux (Ff + K));
      Total : Real := 0.0;
   begin
      if N < 2 or else Velocity_Km_S'Length /= N then
         return Fail ("velocity_km_s");
      end if;
      for K in 0 .. N - 1 loop
         if not Is_Finite (Vel (K)) or else (K > 0 and then Vel (K) <= Vel (K - 1)) then
            return Fail ("velocity_km_s");
         end if;
         if not (Is_Finite (Flx (K)) and then Flx (K) >= 0.0) then
            return Fail ("flux");
         end if;
         if K > 0 then
            Total := Total + 0.5 * (Vel (K) - Vel (K - 1)) * (Flx (K - 1) + Flx (K));
         end if;
      end loop;
      if not (Is_Finite (Total) and then Total > 0.0) then
         return Fail ("flux");
      end if;
      declare
         Last : constant Natural := N - 2;
         Found : Pct_Array := [others => Vel (N - 1)];
         Cum  : Real := 0.0;
         K    : Positive := 1;
      begin
         for I in 0 .. Last loop
            declare
               H  : constant Real := Vel (I + 1) - Vel (I);
               G0 : constant Real := Flx (I);
               G1 : constant Real := Flx (I + 1);
               D  : constant Real := 0.5 * H * (G0 + G1);
            begin
               while K <= 5 and then Cum + D >= Pct (K) * Total loop
                  declare
                     R   : constant Real :=
                       Real'Min (Real'Max (Pct (K) * Total - Cum, 0.0), D);
                     A   : constant Real := (G1 - G0) / (2.0 * H);
                     Den : constant Real :=
                       G0 + Sqrt (Real'Max (G0 * G0 + 4.0 * A * R, 0.0));
                     T   : constant Real :=
                       (if R > 0.0 and then Den > 0.0
                        then Real'Min (2.0 * R / Den, H) else 0.0);
                  begin
                     Found (K) := Vel (I) + T;
                  end;
                  K := K + 1;
                  exit when K > 5;
               end loop;
               Cum := Cum + D;
            end;
         end loop;
         return Derived (Found);
      end;
   end Profile_Velocities;

   ------------------------------------------------------------ Gaussian sum

   --  erfc from the series of erf (x < 2) and the continued fraction (x >= 2).
   function Erfc (X : Real) return Real is
      Sqrt_Pi : constant Real := Sqrt (Ada.Numerics.Pi);
      function Erf_Pos (Y : Real) return Real is
         Term : Real := Y;
         Sum  : Real := Y;
         N    : Real := 0.0;
      begin
         --  erf y = 2/sqrt(pi) exp(-y^2) sum 2^n y^(2n+1) / (1 3 ... (2n+1))
         for I in 1 .. 200 loop
            N := N + 1.0;
            Term := Term * 2.0 * Y * Y / (2.0 * N + 1.0);
            Sum := Sum + Term;
            exit when Term < 1.0e-18 * Sum;
         end loop;
         return 2.0 / Sqrt_Pi * Exp (-Y * Y) * Sum;
      end Erf_Pos;
      function Erfc_Large (Y : Real) return Real is
         F : Real := Y;
      begin
         for K in reverse 1 .. 300 loop
            F := Y + (Real (K) / 2.0) / F;
         end loop;
         return Exp (-Y * Y) / (Sqrt_Pi * F);
      end Erfc_Large;
      function Positive_Erfc (Y : Real) return Real is
      begin
         if Y < 2.0 then
            return 1.0 - Erf_Pos (Y);
         end if;
         return Erfc_Large (Y);
      end Positive_Erfc;
   begin
      if X < 0.0 then
         return 2.0 - Positive_Erfc (-X);
      end if;
      return Positive_Erfc (X);
   end Erfc;

   Inv_Sqrt_2 : constant Real := 1.0 / Sqrt (2.0);

   function Phi (Z : Real) return Real is (0.5 * Erfc (-Z * Inv_Sqrt_2));
   function Pdf (Z : Real) return Real is
     (Exp (-0.5 * Z * Z) / Sqrt (2.0 * Ada.Numerics.Pi));

   function Probit (P : Real) return Real is
      Lo : Real := -40.0;
      Hi : Real := 40.0;
      Mid : Real;
   begin
      for I in 1 .. 200 loop
         Mid := (Lo + Hi) / 2.0;
         if Phi (Mid) < P then
            Lo := Mid;
         else
            Hi := Mid;
         end if;
      end loop;
      return (Lo + Hi) / 2.0;
   end Probit;

   function Gauss_Root (C : Gaussian_Components; P : Real) return Real is
      Z  : constant Real := Probit (P);
      Lo : Real := Plus_Infinity;
      Hi : Real := Minus_Infinity;
      Total : Real := 0.0;
      V, Val, Der, Newton, Next : Real;
      Done : Boolean;
   begin
      for K of C loop
         Lo := Real'Min (Lo, K.Velocity_Km_S + Z * K.Sigma_Km_S);
         Hi := Real'Max (Hi, K.Velocity_Km_S + Z * K.Sigma_Km_S);
         Total := Total + K.Flux;
      end loop;
      V := (Lo + Hi) / 2.0;
      for Iter in 1 .. 200 loop
         Val := -P * Total;
         Der := 0.0;
         for K of C loop
            declare
               Zi : constant Real := (V - K.Velocity_Km_S) / K.Sigma_Km_S;
            begin
               Val := Val + K.Flux * Phi (Zi);
               Der := Der + K.Flux * Pdf (Zi) / K.Sigma_Km_S;
            end;
         end loop;
         if Val = 0.0 then
            return V;
         end if;
         if Val < 0.0 then
            Lo := V;
         else
            Hi := V;
         end if;
         Newton := V - Val / Der;
         Next := (if Der > 0.0 and then Newton > Lo and then Newton < Hi
                  then Newton else (Lo + Hi) / 2.0);
         Done := abs (Next - V) <= 4.0 * Real'Model_Epsilon * abs Next;
         V := Next;
         exit when Done or else Hi - Lo <= 2.0 * Real'Model_Epsilon * abs V;
      end loop;
      return V;
   end Gauss_Root;

   function Gaussian_Sum_Velocities
     (Components : Gaussian_Components) return Line_Velocities
   is
      Found : Pct_Array;
   begin
      if Components'Length = 0 then
         return Fail ("components");
      end if;
      for K of Components loop
         if not (Is_Finite (K.Flux) and then K.Flux > 0.0) then
            return Fail ("flux");
         elsif not Is_Finite (K.Velocity_Km_S) then
            return Fail ("velocity_km_s");
         elsif not (Is_Finite (K.Sigma_Km_S) and then K.Sigma_Km_S > 0.0) then
            return Fail ("sigma_km_s");
         end if;
      end loop;
      for I in Pct'Range loop
         Found (I) := Gauss_Root (Components, Pct (I));
      end loop;
      return Derived (Found);
   end Gaussian_Sum_Velocities;

end Ricemath_Agn.Outflow;
