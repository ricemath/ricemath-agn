with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Agn.Uncertain is

   use Ada.Numerics.Long_Elementary_Functions;

   --  Numerical tolerances of the check of a correlation matrix.
   Tol_Tight : constant Real := 1.0e-12;
   Tol_Loose : constant Real := 1.0e-9;

   function Above_Zero (Name : String) return Limit is
     ((U (Name), 0.0, True, Plus_Infinity));
   function From_Zero (Name : String) return Limit is
     ((U (Name), 0.0, False, Plus_Infinity));
   function Any_Finite (Name : String) return Limit is
     ((U (Name), Minus_Infinity, False, Plus_Infinity));
   function Between_Zero_One (Name : String) return Limit is
     ((U (Name), 0.0, True, 1.0));
   function Unit_Closed (Name : String) return Limit is
     ((U (Name), 0.0, False, 1.0));

   function Expm1 (X : Real) return Real is
      E : constant Real := Exp (X);
   begin
      if E = 1.0 then
         return X;
      elsif E - 1.0 = -1.0 then
         return -1.0;
      end if;
      return (E - 1.0) * X / Log (E);
   end Expm1;

   function Log1p (X : Real) return Real is
      W : constant Real := 1.0 + X;
   begin
      if W = 1.0 then
         return X;
      end if;
      return Log (W) * X / (W - 1.0);
   end Log1p;

   function Rel (Value : Real; Items : Rel_Items) return Set_Terms is
      Out_Terms : Set_Terms := No_Terms;
      K         : Positive := 1;
   begin
      for Item of Items loop
         Out_Terms (K) := (Item.M.SD, Value * Item.E / Item.M.V);
         K := K + 1;
      end loop;
      return Out_Terms;
   end Rel;

   function In_Limit (L : Limit; X : Real) return Boolean is
     (Is_Finite (X)
      and then (if L.Lo_Open then X > L.Lo else X >= L.Lo) and then X <= L.Hi);

   function Check_Limits (Limits : Limit_Array; V : Real_Array) return Result is
   begin
      for I in Limits'Range loop
         if not In_Limit (Limits (I), V (I)) then
            return Failure (Out_Of_Range, Str (Limits (I).Name));
         end if;
      end loop;
      return Success (0.0);
   end Check_Limits;

   function Check_Correlation (R : Matrix) return Result is
      N : constant Natural := R'Length (1);
      L : array (1 .. N, 1 .. N) of Real := [others => [others => 0.0]];
      function A (I, J : Positive) return Real is
        (R (R'First (1) + I - 1, R'First (2) + J - 1));
      D, Piv, Sum : Real;
   begin
      if R'Length (2) /= N then
         return Failure (Bad_Correlation, "is not square");
      end if;
      for I in 1 .. N loop
         if abs (A (I, I) - 1.0) > Tol_Tight then
            return Failure (Bad_Correlation, "has a diagonal other than 1");
         end if;
         for J in 1 .. I - 1 loop
            if not Is_Finite (A (I, J))
              or else abs (A (I, J) - A (I => J, J => I)) > Tol_Tight
            then
               return Failure (Bad_Correlation, "is not symmetric");
            end if;
         end loop;
      end loop;
      --  Cholesky with a tolerance: a zero pivot needs a zero column below it.
      for J in 1 .. N loop
         D := A (J, J);
         for K in 1 .. J - 1 loop
            D := D - L (J, K) * L (J, K);
         end loop;
         if D < -Tol_Loose then
            return Failure (Bad_Correlation, "is not positive semidefinite");
         end if;
         Piv := (if D > Tol_Tight then Sqrt (D) else 0.0);
         L (J, J) := Piv;
         for I in J + 1 .. N loop
            Sum := A (I, J);
            for K in 1 .. J - 1 loop
               Sum := Sum - L (I, K) * L (J, K);
            end loop;
            if Piv > 0.0 then
               L (I, J) := Sum / Piv;
            elsif abs Sum > Tol_Loose then
               return Failure (Bad_Correlation, "is not positive semidefinite");
            end if;
         end loop;
      end loop;
      return Success (0.0);
   end Check_Correlation;

   function Bad (R : Result) return Boolean is (not Is_Ok (R));

   function As_Uncertain (R : Result) return Uncertain_Result is
     ((Status => R.Status, Argument => R.Argument, Reason => R.Reason,
       others => <>));

   function Plain
     (S             : Ricemath_Agn.Settings.Settings;
      Limits        : Limit_Array;
      V             : Real_Array;
      Fn            : Core_Fn;
      Out_Name      : String;
      Uses_Settings : Boolean := True;
      Pre           : Pre_Fn := null) return Result
   is
   begin
      if Uses_Settings and then Bad (Settings.Validate (S)) then
         return Failure (Out_Of_Range, "settings");
      end if;
      if Pre /= null then
         declare
            P : constant Result := Pre (V);
         begin
            if Bad (P) then
               return P;
            end if;
         end;
      end if;
      declare
         C : constant Result := Check_Limits (Limits, V);
      begin
         if Bad (C) then
            return C;
         end if;
      end;
      declare
         Value : constant Real := Fn (S, V).Value;
      begin
         if not Is_Finite (Value) then
            return Failure (Not_Finite, Out_Name);
         end if;
         return Success (Value);
      end;
   end Plain;

   pragma Annotate (Gnatcheck, Exempt_On, "Metrics_Cyclomatic_Complexity",
                    "The propagation checks and covariance accumulation retain their evaluation order.");
   function Propagate
     (S             : Ricemath_Agn.Settings.Settings;
      Limits        : Limit_Array;
      Values        : Real_Array;
      Std_Devs      : Real_Array;
      Correlation   : Matrix;
      Fn            : Core_Fn;
      Out_Name      : String;
      Uses_Settings : Boolean := True;
      Pre           : Pre_Fn := null) return Uncertain_Result
   is
      N      : constant Natural := Limits'Length;
      V      : Real_Array (1 .. N);
      SD     : Real_Array (1 .. N);
      Lim    : Limit_Array (1 .. N);
      Has_R  : constant Boolean := Correlation'Length (1) > 0;
      Var    : Real := 0.0;
      Res    : Uncertain_Result;
      Cr     : Real;
      function R (I, J : Positive) return Real is
        (if Has_R then
            Correlation (Correlation'First (1) + I - 1,
                         Correlation'First (2) + J - 1)
         elsif I = J then 1.0 else 0.0);
   begin
      if Values'Length /= N then
         return As_Uncertain (Failure (Out_Of_Range, "values"));
      elsif Std_Devs'Length /= N then
         return As_Uncertain (Failure (Out_Of_Range, "std_devs"));
      elsif Has_R and then (Correlation'Length (1) /= N
                            or else Correlation'Length (2) /= N)
      then
         return As_Uncertain (Failure (Bad_Correlation, "is not square"));
      end if;
      for I in 1 .. N loop
         V (I) := Values (Values'First + I - 1);
         SD (I) := Std_Devs (Std_Devs'First + I - 1);
         Lim (I) := Limits (Limits'First + I - 1);
         if not (Is_Finite (SD (I)) and then SD (I) >= 0.0) then
            return As_Uncertain (Failure (Bad_Std_Dev, Str (Lim (I).Name)));
         end if;
      end loop;
      if Has_R and then Bad (Check_Correlation (Correlation)) then
         return As_Uncertain (Check_Correlation (Correlation));
      end if;
      if Uses_Settings and then Bad (Settings.Validate (S)) then
         return As_Uncertain (Failure (Out_Of_Range, "settings"));
      end if;
      if Pre /= null and then Bad (Pre (V)) then
         return As_Uncertain (Pre (V));
      end if;
      if Bad (Check_Limits (Lim, V)) then
         return As_Uncertain (Check_Limits (Lim, V));
      end if;
      declare
         C : constant Core := Fn (S, V);
      begin
         if not Is_Finite (C.Value) then
            return As_Uncertain (Failure (Not_Finite, Out_Name));
         end if;
         for I in 1 .. N loop
            for J in 1 .. N loop
               Cr := R (I, J);
               Var := Var + C.Grad (I) * C.Grad (J) * SD (I) * SD (J) * Cr;
            end loop;
         end loop;
         for T of C.Sets loop
            Var := Var + (T.D * T.SD) * (T.D * T.SD);
         end loop;
         if not Is_Finite (Var) then
            return As_Uncertain (Failure (Not_Finite, Out_Name));
         end if;
         Res.Value := C.Value;
         Res.Count := N;
         Res.Gradient := C.Grad;
         Res.Std_Dev := Sqrt (Real'Max (Var, 0.0));
         if not Is_Finite (Res.Std_Dev) then
            return As_Uncertain (Failure (Not_Finite, Out_Name));
         end if;
      end;
      for I in 1 .. N loop
         declare
            X     : constant Real := V (I);
            Two_U : constant Real := 2.0 * SD (I);
            Below : constant Boolean :=
              (if Lim (I).Lo_Open then X - Two_U <= Lim (I).Lo
               else X - Two_U < Lim (I).Lo);
         begin
            if SD (I) > 0.0 and then (Below or else X + Two_U > Lim (I).Hi) then
               Res.Warning := Near_Limit;
               Res.Warning_Input := Lim (I).Name;
               exit;
            end if;
         end;
      end loop;
      return Res;
   end Propagate;
   pragma Annotate (Gnatcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   function Make_Budget
     (Full, Only_Inputs : Uncertain_Result; Scatter_Dex : Real)
      return Budget_Result
   is
      From_In : constant Real := Only_Inputs.Std_Dev;
      From_Set : constant Real :=
        Sqrt (Real'Max (Full.Std_Dev * Full.Std_Dev - From_In * From_In, 0.0));
      Scat : constant Real := Log (10.0) * Full.Value * Scatter_Dex;
   begin
      if not Is_Ok (Full) then
         return (Status => Full.Status, Argument => Full.Argument,
                 Reason => Full.Reason, others => <>);
      elsif not Is_Ok (Only_Inputs) then
         return (Status => Only_Inputs.Status, Argument => Only_Inputs.Argument,
                 Reason => Only_Inputs.Reason, others => <>);
      end if;
      return (Status => Ok, Value => Full.Value, From_Inputs => From_In,
              From_Settings => From_Set, Scatter => Scat,
              Total => Sqrt (From_In * From_In + From_Set * From_Set
                             + Scat * Scat),
              Warning => Full.Warning, Warning_Input => Full.Warning_Input,
              others => <>);
   end Make_Budget;

   function From_Measured
     (S             : Ricemath_Agn.Settings.Settings;
      Limits        : Limit_Array;
      Inputs        : Measured_Array;
      Fn            : Core_Fn;
      Out_Name      : String;
      Uses_Settings : Boolean := True;
      Pre           : Pre_Fn := null) return Uncertain_Result
   is
      V  : Real_Array (1 .. Inputs'Length);
      SD : Real_Array (1 .. Inputs'Length);
   begin
      for I in V'Range loop
         V (I) := Inputs (Inputs'First + I - 1).Value;
         SD (I) := Inputs (Inputs'First + I - 1).Std_Dev;
      end loop;
      return Propagate (S, Limits, V, SD, No_Correlation, Fn, Out_Name,
                        Uses_Settings, Pre);
   end From_Measured;

end Ricemath_Agn.Uncertain;
