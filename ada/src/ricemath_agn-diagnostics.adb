with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Agn.Tables;

package body Ricemath_Agn.Diagnostics is

   use Ada.Numerics.Long_Elementary_Functions;

   subtype Measured is Settings.Measured;
   type Cal_Array is array (1 .. 5) of Measured;

   --  The curve or set bound by the last Bind_* call of this task.
   Cal   : Cal_Array := [others => (0.0, 0.0)];
   Hyper : Boolean := True;
   pragma Thread_Local_Storage (Cal);
   pragma Thread_Local_Storage (Hyper);

   Ln_10 : constant Real := Log (10.0);

   function Sm (S : Cfg; Name : String) return Measured is
     (Settings.Get (S, Name).Value);

   function Valid (S : Cfg) return Result is
     (if Is_Ok (Settings.Validate (S)) then Success (0.0)
      else Failure (Out_Of_Range, "settings"));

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

   function Shipped_Curve (Curve_Key : String) return Demarcation_Curve is
      C : Demarcation_Curve;
   begin
      if Find (Curve_Key, "a", C.P1) then
         C.Hyperbola := True;
         C.Valid := Find (Curve_Key, "b", C.P2) and then Find (Curve_Key, "c", C.P3);
      elsif Find (Curve_Key, "slope", C.P1) then
         C.Hyperbola := False;
         C.Valid := Find (Curve_Key, "intercept", C.P2);
      end if;
      return C;
   end Shipped_Curve;

   function Bind_Curve (S : Cfg; Curve : Demarcation_Curve) return Result is
      pragma Unreferenced (S);
   begin
      if not Curve.Valid
        or else not (Is_Finite (Curve.P1.V) and then Is_Finite (Curve.P2.V)
                     and then Is_Finite (Curve.P3.V))
      then
         return Failure (Out_Of_Range, "curve");
      end if;
      Hyper := Curve.Hyperbola;
      Cal (1) := Curve.P1;
      Cal (2) := Curve.P2;
      Cal (3) := Curve.P3;
      return Success (0.0);
   end Bind_Curve;

   --  The curve y (x), dy/dx and the three terms of the coefficients.
   procedure Eval (X : Real; Y, Dydx : out Real; Terms : out Unc.Set_Terms) is
   begin
      Terms := Unc.No_Terms;
      if Hyper then
         declare
            A : constant Real := Cal (1).V;
            B : constant Real := Cal (2).V;
            D : constant Real := X + B;
            Q : constant Real := A / (D * D);
         begin
            Y := A / D + Cal (3).V;
            Dydx := -Q;
            Terms (1) := (Cal (1).SD, 1.0 / D);
            Terms (2) := (Cal (2).SD, -Q);
            Terms (3) := (Cal (3).SD, 1.0);
         end;
      else
         Y := Cal (1).V * X + Cal (2).V;
         Dydx := Cal (1).V;
         Terms (1) := (Cal (1).SD, X);
         Terms (2) := (Cal (2).SD, 1.0);
      end if;
   end Eval;

   function Core_A (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      pragma Unreferenced (S);
      Y, D : Real;
      Terms : Unc.Set_Terms;
   begin
      Eval (V (1), Y, D, Terms);
      return (Value => Y, Grad => [1 => D, others => 0.0], Sets => Terms);
   end Core_A;

   function Core_B (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      pragma Unreferenced (S);
      Y, D : Real;
      Terms : Unc.Set_Terms;
   begin
      Eval (V (1), Y, D, Terms);
      for T of Terms loop
         T.D := -T.D;
      end loop;
      return (Value => V (2) - Y, Grad => [1 => -D, 2 => 1.0, others => 0.0],
              Sets => Terms);
   end Core_B;

   function Pre_Curve (V : Unc.Real_Array) return Result is
     (if Hyper and then Is_Finite (V (1)) and then V (1) >= -Cal (2).V
      then Failure (Out_Of_Range, "log_x") else Success (0.0));

   procedure Warn_Pole
     (S : Cfg; V, SD : Unc.Real_Array; R : in out Unc.Uncertain_Result)
   is
      pragma Unreferenced (S);
   begin
      if Hyper and then SD (1) > 0.0 and then V (1) + 2.0 * SD (1) >= -Cal (2).V then
         R.Warning := Unc.Near_Limit;
         R.Warning_Input := U ("log_x");
      end if;
   end Warn_Pole;

   function Lim_A return Unc.Limit_Array is ([Unc.Any_Finite ("log_x")]);
   function Lim_B return Unc.Limit_Array is
     ([Unc.Any_Finite ("log_x"), Unc.Any_Finite ("log_y")]);
   function Lim_G return Unc.Limit_Array is ([Unc.Any_Finite ("ratio")]);
   function Lim_H return Unc.Limit_Array is ([Unc.Above_Zero ("ratio")]);

   function Bind_Density (S : Cfg; Doublet : Density_Doublet) return Result is
      V : constant Result := Valid (S);
      F : constant String := (case Doublet is when Sii => "density_sii",
                                              when Oii => "density_oii");
   begin
      if not Is_Ok (V) then
         return V;
      end if;
      Cal (1) := Sm (S, F & ".a");
      Cal (2) := Sm (S, F & ".b");
      Cal (3) := Sm (S, F & ".c");
      Cal (4) := Sm (S, F & ".ratio_min");
      Cal (5) := Sm (S, F & ".ratio_max");
      return Success (0.0);
   end Bind_Density;

   function Pre_G (V : Unc.Real_Array) return Result is
     (if not Is_Finite (V (1))
         or else (V (1) > Cal (4).V and then V (1) < Cal (5).V)
      then Success (0.0) else Failure (Out_Of_Range, "ratio"));

   function Core_G (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      pragma Unreferenced (S);
      A : constant Real := Cal (1).V;
      B : constant Real := Cal (2).V;
      C : constant Real := Cal (3).V;
      R : constant Real := V (1);
      D : constant Real := A - R;
      Terms : Unc.Set_Terms := Unc.No_Terms;
   begin
      Terms (1) := (Cal (1).SD, R * (B - C) / (D * D));
      Terms (2) := (Cal (2).SD, -A / D);
      Terms (3) := (Cal (3).SD, R / D);
      return (Value => (C * R - A * B) / D,
              Grad => [1 => A * (C - B) / (D * D), others => 0.0],
              Sets => Terms);
   end Core_G;

   procedure Warn_G
     (S : Cfg; V, SD : Unc.Real_Array; R : in out Unc.Uncertain_Result)
   is
      pragma Unreferenced (S);
   begin
      if SD (1) > 0.0
        and then (V (1) - 2.0 * SD (1) <= Cal (4).V
                  or else V (1) + 2.0 * SD (1) >= Cal (5).V)
      then
         R.Warning := Unc.Near_Limit;
         R.Warning_Input := U ("ratio");
      end if;
   end Warn_G;

   function Bind_Temp (S : Cfg) return Result is
      V : constant Result := Valid (S);
   begin
      if not Is_Ok (V) then
         return V;
      end if;
      for I in 1 .. 5 loop
         Cal (I) := Sm (S, "temperature_oiii." & (case I is
            when 1 => "a", when 2 => "b", when 3 => "c", when 4 => "d",
            when others => "e"));
      end loop;
      return Success (0.0);
   end Bind_Temp;

   function Dt_Dr (R : Real) return Real is
      D : constant Real := R - Cal (2).V;
   begin
      return -Cal (1).V / (D * D) - Cal (4).V + 2.0 * Cal (5).V * R;
   end Dt_Dr;

   function Pre_H (V : Unc.Real_Array) return Result is
   begin
      if not (Is_Finite (V (1)) and then V (1) > 0.0) then
         return Success (0.0);  --  the limits name the argument
      end if;
      declare
         R : constant Real := Log (V (1), 10.0);
         D : constant Real := Dt_Dr (R);
      begin
         if R <= Cal (2).V or else not Is_Finite (D) or else D >= 0.0 then
            return Failure (Out_Of_Range, "ratio");
         end if;
      end;
      return Success (0.0);
   end Pre_H;

   function Core_H (S : Cfg; V : Unc.Real_Array) return Unc.Core is
      pragma Unreferenced (S);
      A : constant Real := Cal (1).V;
      B : constant Real := Cal (2).V;
      R : constant Real := Log (V (1), 10.0);
      D : constant Real := R - B;
      Terms : Unc.Set_Terms := Unc.No_Terms;
   begin
      Terms (1) := (Cal (1).SD, 1.0 / D);
      Terms (2) := (Cal (2).SD, A / (D * D));
      Terms (3) := (Cal (3).SD, 1.0);
      Terms (4) := (Cal (4).SD, -R);
      Terms (5) := (Cal (5).SD, R * R);
      return (Value => A / D + Cal (3).V - Cal (4).V * R + Cal (5).V * R * R,
              Grad => [1 => Dt_Dr (R) / (V (1) * Ln_10), others => 0.0],
              Sets => Terms);
   end Core_H;

   procedure Warn_H
     (S : Cfg; V, SD : Unc.Real_Array; R : in out Unc.Uncertain_Result)
   is
      pragma Unreferenced (V, SD);
   begin
      if R.Value < Sm (S, "temperature_oiii.valid_min.temperature_k").V
        or else R.Value > Sm (S, "temperature_oiii.valid_max.temperature_k").V
      then
         R.Warning := Unc.Outside_Calibration;
         R.Warning_Input := U ("ratio");
      end if;
   end Warn_H;

   function Run
     (B : Result; S : Cfg; Limits : Unc.Limit_Array; V : Unc.Real_Array;
      Fn : Unc.Core_Fn; Name : String; Settings_Used : Boolean;
      Pre : Unc.Pre_Fn) return Result is
     (if Is_Ok (B) then Unc.Plain (S, Limits, V, Fn, Name, Settings_Used, Pre)
      else B);

   function Demarcation_Log_Ratio
     (Curve : Demarcation_Curve; Log_X : Real) return Result is
     (Run (Bind_Curve (Settings.Default_Settings, Curve),
           Settings.Default_Settings, Lim_A, [Log_X], Core_A'Access,
           "demarcation_log_ratio", False, Pre_Curve'Access));

   function Demarcation_Excess_Dex
     (Curve : Demarcation_Curve; Log_X, Log_Y : Real) return Result is
     (Run (Bind_Curve (Settings.Default_Settings, Curve),
           Settings.Default_Settings, Lim_B, [Log_X, Log_Y], Core_B'Access,
           "demarcation_excess_dex", False, Pre_Curve'Access));

   function Electron_Density_Cm3
     (Doublet : Density_Doublet; Ratio : Real; S : Cfg := Settings.Current_Default)
      return Result is
     (Run (Bind_Density (S, Doublet), S, Lim_G, [Ratio], Core_G'Access,
           "electron_density_cm3", True, Pre_G'Access));

   function Electron_Temperature_Oiii_K
     (Ratio : Real; S : Cfg := Settings.Current_Default) return Result is
     (Run (Bind_Temp (S), S, Lim_H, [Ratio], Core_H'Access,
           "electron_temperature_oiii_k", True, Pre_H'Access));

   --  Classes ----------------------------------------------------------------

   function Bad_Class (R : Result) return Class_Result is
     ((Status => R.Status, Class => Star_Forming, Argument => R.Argument,
       Reason => R.Reason));

   function Good (C : Emission_Line_Class) return Class_Result is
     ((Status => Ok, Class => C, others => <>));

   --  Finite arguments (named), then the settings.
   function Check
     (S : Cfg; A, B : Real; A_Name : String; C, D : Real := 0.0;
      C_Name : String := ""; D_Name : String := "") return Result is
   begin
      if not Is_Finite (A) then
         return Failure (Out_Of_Range, A_Name);
      elsif not Is_Finite (B) then
         return Failure (Out_Of_Range, "log_oiii_hb");
      elsif C_Name /= "" and then not Is_Finite (C) then
         return Failure (Out_Of_Range, C_Name);
      elsif D_Name /= "" and then not Is_Finite (D) then
         return Failure (Out_Of_Range, D_Name);
      end if;
      return Valid (S);
   end Check;

   function Above_H (S : Cfg; Field : String; X, Y : Real) return Boolean is
      A : constant Real := Sm (S, Field & ".a").V;
      B : constant Real := Sm (S, Field & ".b").V;
      C : constant Real := Sm (S, Field & ".c").V;
   begin
      return X >= -B or else Y >= A / (X + B) + C;
   end Above_H;

   function Above_L (S : Cfg; Field : String; X, Y : Real) return Boolean is
     (Y >= Sm (S, Field & ".slope").V * X + Sm (S, Field & ".intercept").V);

   function Two_Branch
     (S : Cfg; Hyperbola, Line : String; X, Y : Real) return Class_Result is
     (if not Above_H (S, Hyperbola, X, Y) then Good (Star_Forming)
      elsif Above_L (S, Line, X, Y) then Good (Seyfert)
      else Good (Liner));

   function Nii_Class
     (Log_Nii_Ha, Log_Oiii_Hb : Real; S : Cfg := Settings.Current_Default)
      return Class_Result
   is
      C : constant Result := Check (S, Log_Nii_Ha, Log_Oiii_Hb, "log_nii_ha");
      X : constant Real := Log_Nii_Ha;
      Y : constant Real := Log_Oiii_Hb;
   begin
      if not Is_Ok (C) then
         return Bad_Class (C);
      elsif not Above_H (S, "nii_star_forming_limit", X, Y) then
         return Good (Star_Forming);
      elsif not Above_H (S, "nii_maximum_starburst", X, Y) then
         return Good (Composite);
      elsif Above_L (S, "nii_seyfert_liner", X, Y) then
         return Good (Seyfert);
      end if;
      return Good (Liner);
   end Nii_Class;

   function Sii_Class
     (Log_Sii_Ha, Log_Oiii_Hb : Real; S : Cfg := Settings.Current_Default)
      return Class_Result
   is
      C : constant Result := Check (S, Log_Sii_Ha, Log_Oiii_Hb, "log_sii_ha");
   begin
      return (if Is_Ok (C) then
                 Two_Branch (S, "sii_maximum_starburst", "sii_seyfert_liner",
                             Log_Sii_Ha, Log_Oiii_Hb)
              else Bad_Class (C));
   end Sii_Class;

   function Oi_Class
     (Log_Oi_Ha, Log_Oiii_Hb : Real; S : Cfg := Settings.Current_Default)
      return Class_Result
   is
      C : constant Result := Check (S, Log_Oi_Ha, Log_Oiii_Hb, "log_oi_ha");
   begin
      return (if Is_Ok (C) then
                 Two_Branch (S, "oi_maximum_starburst", "oi_seyfert_liner",
                             Log_Oi_Ha, Log_Oiii_Hb)
              else Bad_Class (C));
   end Oi_Class;

   function Combined_Class
     (Log_Nii_Ha, Log_Sii_Ha, Log_Oi_Ha, Log_Oiii_Hb : Real;
      S : Cfg := Settings.Current_Default) return Class_Result
   is
      C : constant Result :=
        Check (S, Log_Nii_Ha, Log_Oiii_Hb, "log_nii_ha", Log_Sii_Ha, Log_Oi_Ha,
               "log_sii_ha", "log_oi_ha");
      Y : constant Real := Log_Oiii_Hb;
   begin
      if not Is_Ok (C) then
         return Bad_Class (C);
      end if;
      declare
         Above_Sf  : constant Boolean :=
           Above_H (S, "nii_star_forming_limit", Log_Nii_Ha, Y);
         Above_Nii : constant Boolean :=
           Above_H (S, "nii_maximum_starburst", Log_Nii_Ha, Y);
         Above_Sii : constant Boolean :=
           Above_H (S, "sii_maximum_starburst", Log_Sii_Ha, Y);
         Above_Oi  : constant Boolean :=
           Above_H (S, "oi_maximum_starburst", Log_Oi_Ha, Y);
      begin
         if not Above_Sf and then not Above_Sii and then not Above_Oi then
            return Good (Star_Forming);
         elsif Above_Sf and then not Above_Nii then
            return Good (Composite);
         elsif Above_Nii and then Above_Sii and then Above_Oi then
            declare
               Sii_Line : constant Boolean :=
                 Above_L (S, "sii_seyfert_liner", Log_Sii_Ha, Y);
               Oi_Line  : constant Boolean :=
                 Above_L (S, "oi_seyfert_liner", Log_Oi_Ha, Y);
            begin
               if Sii_Line and then Oi_Line then
                  return Good (Seyfert);
               elsif not Sii_Line and then not Oi_Line then
                  return Good (Liner);
               end if;
            end;
         end if;
      end;
      return Good (Ambiguous);
   end Combined_Class;

   function Nii_Class_With
     (S : Cfg; Log_Nii_Ha, Log_Oiii_Hb : Real) return Class_Result is
     (Nii_Class (Log_Nii_Ha, Log_Oiii_Hb, S));
   function Sii_Class_With
     (S : Cfg; Log_Sii_Ha, Log_Oiii_Hb : Real) return Class_Result is
     (Sii_Class (Log_Sii_Ha, Log_Oiii_Hb, S));
   function Oi_Class_With
     (S : Cfg; Log_Oi_Ha, Log_Oiii_Hb : Real) return Class_Result is
     (Oi_Class (Log_Oi_Ha, Log_Oiii_Hb, S));
   function Combined_Class_With
     (S : Cfg; Log_Nii_Ha, Log_Sii_Ha, Log_Oi_Ha, Log_Oiii_Hb : Real)
      return Class_Result is
     (Combined_Class (Log_Nii_Ha, Log_Sii_Ha, Log_Oi_Ha, Log_Oiii_Hb, S));

end Ricemath_Agn.Diagnostics;
