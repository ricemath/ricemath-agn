with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Agn.Lf is

   use Ada.Numerics.Long_Elementary_Functions;

   Ln_10 : constant Real := 2.302585092994045684017991454684364;
   Mag   : constant Real := 2.0 / 5.0;  --  exact: the magnitude scale

   function Sm (S : Cfg; Name : String) return Settings.Measured is
     (Settings.Get (S, Name).Value);

   --  (value, d/dx, d/dphi, d/dg1, d/dg2) of phi / (r**g1 + r**g2), r = 10**x,
   --  computed without overflow.
   procedure Dpl
     (X, Phi, G1, G2 : Real; V, Dx, Dphi, Dg1, Dg2 : out Real)
   is
      A1  : constant Real := G1 * X * Ln_10;
      A2  : constant Real := G2 * X * Ln_10;
      Top : constant Real := Real'Max (A1, A2);
      E1  : constant Real := Exp (A1 - Top);
      E2  : constant Real := Exp (A2 - Top);
      Sum : constant Real := E1 + E2;
      W1  : constant Real := E1 / Sum;
      W2  : constant Real := E2 / Sum;
   begin
      V := Phi * Exp (-Top) / Sum;
      Dx := -V * (G1 * W1 + G2 * W2) * Ln_10;
      Dphi := V / Phi;
      Dg1 := -V * W1 * X * Ln_10;
      Dg2 := -V * W2 * X * Ln_10;
   end Dpl;

   function Core_Dpl (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      pragma Unreferenced (S);
      Val, Dx, Dphi, Dg1, Dg2 : Real;
   begin
      Dpl (V (1) - V (2), V (3), V (4), V (5), Val, Dx, Dphi, Dg1, Dg2);
      return (Value => Val, Grad => [Dx, -Dx, Dphi, Dg1, Dg2],
              Sets => Unc.No_Terms);
   end Core_Dpl;

   function Core_Mag (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      pragma Unreferenced (S);
      D   : constant Real := V (1) - V (2);
      Phi : constant Real := V (3);
      Q   : constant Real := Mag * Ln_10;
      A1  : constant Real := Q * (V (4) + 1.0) * D;
      A2  : constant Real := Q * (V (5) + 1.0) * D;
      Top : constant Real := Real'Max (A1, A2);
      E1  : constant Real := Exp (A1 - Top);
      E2  : constant Real := Exp (A2 - Top);
      Sum : constant Real := E1 + E2;
      Val : constant Real := Phi * Exp (-Top) / Sum;
      W1  : constant Real := E1 / Sum;
      W2  : constant Real := E2 / Sum;
      Dd  : constant Real := -Val * Q * ((V (4) + 1.0) * W1 + (V (5) + 1.0) * W2);
   begin
      return (Value => Val,
              Grad => [Dd, -Dd, Val / Phi, -Val * W1 * Q * D, -Val * W2 * Q * D],
              Sets => Unc.No_Terms);
   end Core_Mag;

   function Lim_Dpl return Unc.Limit_Array is
     ([Unc.Any_Finite ("log_luminosity"), Unc.Any_Finite ("log_luminosity_star"),
       Unc.Above_Zero ("phi_star"), Unc.Any_Finite ("gamma_1"),
       Unc.Any_Finite ("gamma_2")]);
   function Lim_Mag return Unc.Limit_Array is
     ([Unc.Any_Finite ("absolute_magnitude"), Unc.Any_Finite ("magnitude_star"),
       Unc.Above_Zero ("phi_star_per_mag"), Unc.Any_Finite ("alpha"),
       Unc.Any_Finite ("beta")]);
   function Lim_Bol return Unc.Limit_Array is
     ([Unc.Any_Finite ("log_luminosity_bol_erg_s"), Unc.From_Zero ("redshift")]);
   function Lim_Ldde return Unc.Limit_Array is
     ([Unc.Any_Finite ("log_luminosity_2_10_kev_erg_s"), Unc.From_Zero ("redshift")]);

   function Core_Zero (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      pragma Unreferenced (S, V);
   begin
      return (others => <>);
   end Core_Zero;

   function Lim_Params return Unc.Limit_Array is
     ([Unc.Above_Zero ("phi_star_per_dex"), Unc.Any_Finite ("gamma_1"),
       Unc.Any_Finite ("gamma_2")]);

   function Double_Power_Law_Mag_Parameters
     (Phi_Star_Per_Dex, Gamma_1, Gamma_2 : Real) return Mag_Parameters
   is
      R : constant Result :=
        Unc.Plain (Settings.Default_Settings, Lim_Params,
                   [Phi_Star_Per_Dex, Gamma_1, Gamma_2], Core_Zero'Access,
                   "double_power_law_mag_parameters", Uses_Settings => False);
   begin
      if not Is_Ok (R) then
         return (Status => R.Status, Argument => R.Argument, Reason => R.Reason,
                 others => <>);
      end if;
      return (Status => Ok, Argument => <>, Reason => <>,
              Phi_Star_Per_Mag => Mag * Phi_Star_Per_Dex,
              Alpha => -(Gamma_1 + 1.0), Beta => -(Gamma_2 + 1.0));
   end Double_Power_Law_Mag_Parameters;

   function Double_Power_Law_Per_Dex
     (Log_Luminosity, Log_Luminosity_Star, Phi_Star, Gamma_1, Gamma_2 : Real)
      return Result is
     (Unc.Plain (Settings.Default_Settings, Lim_Dpl,
                 [Log_Luminosity, Log_Luminosity_Star, Phi_Star, Gamma_1, Gamma_2],
                 Core_Dpl'Access, "double_power_law_per_dex", Uses_Settings => False));

   function Double_Power_Law_Per_Mag
     (Absolute_Magnitude, Magnitude_Star, Phi_Star_Per_Mag, Alpha, Beta : Real)
      return Result is
     (Unc.Plain (Settings.Default_Settings, Lim_Mag,
                 [Absolute_Magnitude, Magnitude_Star, Phi_Star_Per_Mag, Alpha, Beta],
                 Core_Mag'Access, "double_power_law_per_mag", Uses_Settings => False));

   ------------------------------------------------------------ bolometric

   --  The variance of many coefficients goes in the first settings slot.
   type Pair is record
      SD, D : Real;
   end record;
   type Pairs is array (Positive range <>) of Pair;

   function Pack (Items : Pairs) return Unc.Set_Terms is
      Var : Real := 0.0;
      T   : Unc.Set_Terms := Unc.No_Terms;
   begin
      for P of Items loop
         Var := Var + (P.SD * P.D) * (P.SD * P.D);
      end loop;
      T (1) := (Sqrt (Var), 1.0);
      return T;
   end Pack;

   function Core_Bol (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      function Val (N : String) return Real is (Sm (S, "bolometric_lf." & N).V);
      function Sd (N : String) return Real is (Sm (S, "bolometric_lf." & N).SD);
      Logl : constant Real := V (1);
      Z    : constant Real := V (2);
      L0   : constant Real := Val ("log_luminosity_star_0");
      K1   : constant Real := Val ("k_l1");
      K2   : constant Real := Val ("k_l2");
      K3   : constant Real := Val ("k_l3");
      G10  : constant Real := Val ("gamma_1_0");
      Kg1  : constant Real := Val ("k_gamma_1");
      G20  : constant Real := Val ("gamma_2_0");
      Kg21 : constant Real := Val ("k_gamma_2_1");
      Kg22 : constant Real := Val ("k_gamma_2_2");
      Zref : constant Real := Val ("reference_redshift");
      Unit : constant Real := Val ("luminosity_unit_erg_s");
      Xi   : constant Real := Log ((1.0 + Z) / (1.0 + Zref), 10.0);
      Log_Ls : constant Real := L0 + Xi * (K1 + Xi * (K2 + Xi * K3));
      Dls_Dxi : constant Real := K1 + Xi * (2.0 * K2 + Xi * 3.0 * K3);
      P1   : constant Real := 10.0 ** (Kg1 * Xi);
      G1   : constant Real := G10 * P1;
      E1   : constant Real := 10.0 ** (Kg21 * Xi);
      E2   : constant Real := 10.0 ** (Kg22 * Xi);
      Sm12 : constant Real := E1 + E2;
      G2   : constant Real := 2.0 * G20 / Sm12;
      Phi  : constant Real := 10.0 ** Val ("log_phi_star");
      X    : constant Real := Logl - Log (Unit, 10.0) - Log_Ls;
      Value, Vx, Vphi, Vg1, Vg2 : Real;
   begin
      Dpl (X, Phi, G1, G2, Value, Vx, Vphi, Vg1, Vg2);
      declare
         Dg1_Dxi : constant Real := G1 * Kg1 * Ln_10;
         Dg2_Dxi : constant Real := -G2 * (E1 * Kg21 + E2 * Kg22) * Ln_10 / Sm12;
         Dv_Dxi  : constant Real := -Vx * Dls_Dxi + Vg1 * Dg1_Dxi + Vg2 * Dg2_Dxi;
         Dxi_Dz  : constant Real := 1.0 / ((1.0 + Z) * Ln_10);
      begin
         return (Value => Value,
                 Grad => [Vx, Dv_Dxi * Dxi_Dz, 0.0, 0.0, 0.0],
                 Sets => Pack
                   ([(Sd ("log_phi_star"), Vphi * Phi * Ln_10),
                     (Sd ("log_luminosity_star_0"), -Vx),
                     (Sd ("k_l1"), -Vx * Xi),
                     (Sd ("k_l2"), -Vx * Xi * Xi),
                     (Sd ("k_l3"), -Vx * Xi * Xi * Xi),
                     (Sd ("gamma_1_0"), Vg1 * P1),
                     (Sd ("k_gamma_1"), Vg1 * G1 * Xi * Ln_10),
                     (Sd ("gamma_2_0"), Vg2 * 2.0 / Sm12),
                     (Sd ("k_gamma_2_1"), -Vg2 * G2 * E1 * Xi * Ln_10 / Sm12),
                     (Sd ("k_gamma_2_2"), -Vg2 * G2 * E2 * Xi * Ln_10 / Sm12),
                     (Sd ("reference_redshift"), -Dv_Dxi / ((1.0 + Zref) * Ln_10)),
                     (Sd ("luminosity_unit_erg_s"), -Vx / (Unit * Ln_10))]));
      end;
   end Core_Bol;

   function Bolometric_Lf_Per_Dex_Mpc3
     (Log_Luminosity_Bol_Erg_S, Redshift : Real; S : Settings.Settings :=
        Settings.Current_Default) return Result is
     (Unc.Plain (S, Lim_Bol, [Log_Luminosity_Bol_Erg_S, Redshift],
                 Core_Bol'Access, "bolometric_lf_per_dex_mpc3"));

   ------------------------------------------------------------ X-ray (LDDE)

   type Force is array (1 .. 4) of Integer range -1 .. 1;

   procedure Cutoffs
     (S : Cfg; Logl : Real; F : Force; Zc1, Zc2 : out Real; Low1, Low2 : out Boolean)
   is
      function V (N : String) return Real is (Sm (S, "xray_lf." & N).V);
      function Pw (Alpha, La : Real) return Real is
        (Exp (Ln_10 * Alpha * (Logl - La)));
   begin
      Low1 := (case F (3) is when -1 => True, when 1 => False,
               when others => Logl <= V ("log_luminosity_a1"));
      Low2 := (case F (4) is when -1 => True, when 1 => False,
               when others => Logl <= V ("log_luminosity_a2"));
      Zc1 := (if Low1 then V ("redshift_1") * Pw (V ("alpha_1"), V ("log_luminosity_a1"))
              else V ("redshift_1"));
      Zc2 := (if Low2 then V ("redshift_2") * Pw (V ("alpha_2"), V ("log_luminosity_a2"))
              else V ("redshift_2"));
   end Cutoffs;

   function Check_Cutoffs (S : Cfg; Log_L : Real) return Result is
      Zc1, Zc2 : Real;
      L1, L2   : Boolean;
   begin
      Cutoffs (S, Log_L, [others => 0], Zc1, Zc2, L1, L2);
      if Zc1 <= Zc2 then
         return Success (0.0);
      end if;
      return Failure (Out_Of_Range, "settings");
   end Check_Cutoffs;

   function Core_Ldde_Force (S : Cfg; V : Unc.Real_Array; F : Force) return Unc.Core is
      function Val (N : String) return Real is (Sm (S, "xray_lf." & N).V);
      function Sd (N : String) return Real is (Sm (S, "xray_lf." & N).SD);
      Logl : constant Real := V (1);
      Z    : constant Real := V (2);
      X    : constant Real := Logl - Val ("log_luminosity_star");
      V0, Vx, Vphi, Vg1, Vg2 : Real;
      Zc1, Zc2 : Real;
      Low1, Low2 : Boolean;
   begin
      Dpl (X, Val ("density"), Val ("gamma_1"), Val ("gamma_2"), V0, Vx, Vphi, Vg1, Vg2);
      Cutoffs (S, Logl, F, Zc1, Zc2, Low1, Low2);
      declare
         P2   : constant Real := Val ("p2");
         P3   : constant Real := Val ("p3");
         Beta1 : constant Real := Val ("beta_1");
         P1   : constant Real := Val ("p1") + Beta1 * (Logl - Val ("log_luminosity_p"));
         B1   : constant Boolean :=
           (case F (1) is when -1 => True, when 1 => False, when others => Z <= Zc1);
         Above2 : constant Boolean :=
           (case F (2) is when -1 => False, when 1 => True, when others => Z > Zc2);
         L1z  : constant Real := Unc.Log1p (Zc1);
         Lz   : constant Real := Unc.Log1p (Z);
         Ln_E, Dz, D1, D2, D3, Dzc1, Dzc2 : Real;
      begin
         if B1 then
            Ln_E := P1 * Lz;
            Dz := P1 / (1.0 + Z);
            D1 := Lz;
            D2 := 0.0; D3 := 0.0; Dzc1 := 0.0; Dzc2 := 0.0;
         elsif not Above2 then
            Ln_E := P1 * L1z + P2 * (Lz - L1z);
            Dz := P2 / (1.0 + Z);
            D1 := L1z;
            D2 := Lz - L1z;
            D3 := 0.0;
            Dzc1 := (P1 - P2) / (1.0 + Zc1);
            Dzc2 := 0.0;
         else
            declare
               L2z : constant Real := Unc.Log1p (Zc2);
            begin
               Ln_E := P1 * L1z + P2 * (L2z - L1z) + P3 * (Lz - L2z);
               Dz := P3 / (1.0 + Z);
               D1 := L1z;
               D2 := L2z - L1z;
               D3 := Lz - L2z;
               Dzc1 := (P1 - P2) / (1.0 + Zc1);
               Dzc2 := (P2 - P3) / (1.0 + Zc2);
            end;
         end if;
         declare
            E     : constant Real := Exp (Ln_E);
            Value : constant Real := V0 * E;
            A1    : constant Real := Val ("alpha_1");
            La1   : constant Real := Val ("log_luminosity_a1");
            A2    : constant Real := Val ("alpha_2");
            La2   : constant Real := Val ("log_luminosity_a2");
            Pw1   : constant Real := Exp (Ln_10 * A1 * (Logl - La1));
            Pw2   : constant Real := Exp (Ln_10 * A2 * (Logl - La2));
            Dzc1_Dl  : constant Real := (if Low1 then Zc1 * A1 * Ln_10 else 0.0);
            Dzc1_Dz1 : constant Real := (if Low1 then Pw1 else 1.0);
            Dzc1_Da  : constant Real := (if Low1 then Zc1 * (Logl - La1) * Ln_10 else 0.0);
            Dzc1_Dla : constant Real := (if Low1 then -Zc1 * A1 * Ln_10 else 0.0);
            Dzc2_Dl  : constant Real := (if Low2 then Zc2 * A2 * Ln_10 else 0.0);
            Dzc2_Dz2 : constant Real := (if Low2 then Pw2 else 1.0);
            Dzc2_Da  : constant Real := (if Low2 then Zc2 * (Logl - La2) * Ln_10 else 0.0);
            Dzc2_Dla : constant Real := (if Low2 then -Zc2 * A2 * Ln_10 else 0.0);
         begin
            return (Value => Value,
                    Grad => [Vx * E + Value * (D1 * Beta1 + Dzc1 * Dzc1_Dl + Dzc2 * Dzc2_Dl),
                             Value * Dz, 0.0, 0.0, 0.0],
                    Sets => Pack
                      ([(Sd ("density"), Value / Val ("density")),
                        (Sd ("log_luminosity_star"), -Vx * E),
                        (Sd ("gamma_1"), Vg1 * E),
                        (Sd ("gamma_2"), Vg2 * E),
                        (Sd ("p1"), Value * D1),
                        (Sd ("beta_1"), Value * D1 * (Logl - Val ("log_luminosity_p"))),
                        (Sd ("p2"), Value * D2),
                        (Sd ("p3"), Value * D3),
                        (Sd ("log_luminosity_p"), -Value * D1 * Beta1),
                        (Sd ("redshift_1"), Value * Dzc1 * Dzc1_Dz1),
                        (Sd ("log_luminosity_a1"), Value * Dzc1 * Dzc1_Dla),
                        (Sd ("alpha_1"), Value * Dzc1 * Dzc1_Da),
                        (Sd ("redshift_2"), Value * Dzc2 * Dzc2_Dz2),
                        (Sd ("log_luminosity_a2"), Value * Dzc2 * Dzc2_Dla),
                        (Sd ("alpha_2"), Value * Dzc2 * Dzc2_Da)]));
         end;
      end;
   end Core_Ldde_Force;

   function Core_Ldde (S : Cfg; V : Unc.Real_Array) return Unc.Core is
     (Core_Ldde_Force (S, V, [others => 0]));

   function Xray_Lf_Per_Dex_Mpc3
     (Log_Luminosity_2_10_Kev_Erg_S, Redshift : Real; S : Settings.Settings :=
        Settings.Current_Default) return Result
   is
      R : constant Result :=
        Unc.Plain (S, Lim_Ldde, [Log_Luminosity_2_10_Kev_Erg_S, Redshift],
                   Core_Ldde'Access, "xray_lf_per_dex_mpc3");
   begin
      if not Is_Ok (R) then
         return R;
      end if;
      declare
         C : constant Result := Check_Cutoffs (S, Log_Luminosity_2_10_Kev_Erg_S);
      begin
         return (if Is_Ok (C) then R else C);
      end;
   end Xray_Lf_Per_Dex_Mpc3;

   ------------------------------------------------------------ estimators

   function Bad_Arg (Argument : String) return Unc.Uncertain_Result is
      R : constant Result := Failure (Out_Of_Range, Argument);
   begin
      return (Status => R.Status, Argument => R.Argument, Reason => R.Reason,
              others => <>);
   end Bad_Arg;

   function One_Over_Va_Density
     (Accessible_Volumes_Mpc3 : Unc.Real_Array; Bin_Width : Real)
      return Unc.Uncertain_Result
   is
      Top, Sum, Sq : Real := 0.0;
   begin
      if Accessible_Volumes_Mpc3'Length = 0 then
         return Bad_Arg ("accessible_volumes_mpc3");
      elsif not (Is_Finite (Bin_Width) and then Bin_Width > 0.0) then
         return Bad_Arg ("bin_width");
      end if;
      for Va of Accessible_Volumes_Mpc3 loop
         if not (Is_Finite (Va) and then Va > 0.0) then
            return Bad_Arg ("accessible_volumes_mpc3");
         end if;
         Sum := Sum + 1.0 / Va;
         Top := Real'Max (Top, 1.0 / Va);
      end loop;
      for Va of Accessible_Volumes_Mpc3 loop
         declare
            T : constant Real := (1.0 / Va) / Top;
         begin
            Sq := Sq + T * T;
         end;
      end loop;
      declare
         Value : constant Real := Sum / Bin_Width;
         Sd    : constant Real := Top * Sqrt (Sq) / Bin_Width;
         R     : Unc.Uncertain_Result;
      begin
         if not (Is_Finite (Value) and then Is_Finite (Sd)) then
            return (Status => Not_Finite, Argument => U ("accessible_volumes_mpc3"),
                    Reason => U ("the result is not finite"), others => <>);
         end if;
         R.Value := Value;
         R.Std_Dev := Sd;
         return R;
      end;
   end One_Over_Va_Density;

   function Binned_Density
     (Count : Natural; Nodes, Accessible_Volumes_Mpc3 : Unc.Real_Array)
      return Unc.Uncertain_Result
   is
      Integral : Real := 0.0;
      N        : constant Natural := Nodes'Length;
   begin
      if Count < 1 then
         return Bad_Arg ("count");
      elsif N < 2 or else N /= Accessible_Volumes_Mpc3'Length then
         return Bad_Arg ("nodes");
      end if;
      for I in Nodes'Range loop
         if not (Is_Finite (Nodes (I))
                 and then (I = Nodes'First or else Nodes (I) > Nodes (I - 1)))
         then
            return Bad_Arg ("nodes");
         end if;
      end loop;
      for V of Accessible_Volumes_Mpc3 loop
         if not (Is_Finite (V) and then V >= 0.0) then
            return Bad_Arg ("accessible_volumes_mpc3");
         end if;
      end loop;
      for I in 1 .. N - 1 loop
         declare
            Va : constant Real := Accessible_Volumes_Mpc3 (Accessible_Volumes_Mpc3'First + I);
            Vb : constant Real := Accessible_Volumes_Mpc3 (Accessible_Volumes_Mpc3'First + I - 1);
         begin
            Integral := Integral + (Va + Vb) / 2.0
              * (Nodes (Nodes'First + I) - Nodes (Nodes'First + I - 1));
         end;
      end loop;
      if not (Is_Finite (Integral) and then Integral > 0.0) then
         return Bad_Arg ("accessible_volumes_mpc3");
      end if;
      declare
         Cnt : constant Real := Real (Count);
         R   : Unc.Uncertain_Result;
      begin
         R.Value := Cnt / Integral;
         R.Std_Dev := Sqrt (Cnt) / Integral;
         if not (Is_Finite (R.Value) and then Is_Finite (R.Std_Dev)) then
            return (Status => Not_Finite, Argument => U ("count"),
                    Reason => U ("the result is not finite"), others => <>);
         end if;
         return R;
      end;
   end Binned_Density;

   ------------------------------------------------------------ IRAC wedge

   function Irac_Agn_Selected
     (Flux_Density_Ch1, Flux_Density_Ch2, Flux_Density_Ch3, Flux_Density_Ch4 : Real;
      S : Settings.Settings := Settings.Current_Default) return Result
   is
      Chk : constant Result := Settings.Validate (S);
      function Name (I : Positive) return String is
        (case I is when 1 => "flux_density_ch1", when 2 => "flux_density_ch2",
                   when 3 => "flux_density_ch3", when others => "flux_density_ch4");
      F : constant array (1 .. 4) of Real :=
        [Flux_Density_Ch1, Flux_Density_Ch2, Flux_Density_Ch3, Flux_Density_Ch4];
   begin
      if not Is_Ok (Chk) then
         return Failure (Out_Of_Range, "settings");
      end if;
      for I in F'Range loop
         if not (Is_Finite (F (I)) and then F (I) > 0.0) then
            return Failure (Out_Of_Range, Name (I));
         end if;
      end loop;
      declare
         X    : constant Real := Log (Flux_Density_Ch3 / Flux_Density_Ch1, 10.0);
         Y    : constant Real := Log (Flux_Density_Ch4 / Flux_Density_Ch2, 10.0);
         Line : constant Real := Sm (S, "irac_wedge.slope").V * X;
         Pick : constant Boolean :=
           X >= Sm (S, "irac_wedge.x_min").V
           and then Y >= Sm (S, "irac_wedge.y_min").V
           and then Y >= Line + Sm (S, "irac_wedge.offset_lower").V
           and then Y <= Line + Sm (S, "irac_wedge.offset_upper").V
           and then Flux_Density_Ch2 > Flux_Density_Ch1
           and then Flux_Density_Ch3 > Flux_Density_Ch2
           and then Flux_Density_Ch4 > Flux_Density_Ch3;
      begin
         return Success (if Pick then 1.0 else 0.0);
      end;
   end Irac_Agn_Selected;

end Ricemath_Agn.Lf;
