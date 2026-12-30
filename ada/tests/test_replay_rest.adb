with Ada.Command_Line;
with Ada.Text_IO;
with Ricemath_Agn;           use Ricemath_Agn;
with Ricemath_Agn.Bolometric;
with Ricemath_Agn.Bolometric.Forms;
with Ricemath_Agn.Diagnostics;
with Ricemath_Agn.Diagnostics.Forms;
with Ricemath_Agn.Settings;
with Ricemath_Agn.Uncertain;

--  Replays tests/data/bolometric.tsv and tests/data/diagnostics.tsv (read in
--  place): the plain value (1e-12 relative), and the gradient and the
--  standard deviation of the _Propagate form (1e-9, as the Rust tests). Each
--  function also has one invalid input that checks the status and the
--  argument name; the class functions are checked on points of the diagrams.
procedure Test_Replay_Rest is
   package Cfg renames Ricemath_Agn.Settings;
   package Unc renames Ricemath_Agn.Uncertain;
   package Bol renames Ricemath_Agn.Bolometric;
   package Bolf renames Ricemath_Agn.Bolometric.Forms;
   package Dg renames Ricemath_Agn.Diagnostics;
   package Dgf renames Ricemath_Agn.Diagnostics.Forms;

   use type Dg.Emission_Line_Class;
   use type Dg.Density_Doublet;
   use type Unc.Warning_Kind;

   Tab    : constant Character := Character'Val (9);
   Failed : Boolean := False;
   Count  : Natural := 0;

   procedure Fail (Message : String) is
   begin
      Failed := True;
      Ada.Text_IO.Put_Line ("FAIL " & Message);
   end Fail;

   function Field (Line : String; N : Positive; Sep : Character := Tab) return String is
      Start : Positive := Line'First;
      Index : Natural := 1;
   begin
      for I in Line'Range loop
         if Line (I) = Sep then
            if Index = N then
               return Line (Start .. I - 1);
            end if;
            Index := Index + 1;
            Start := I + 1;
         end if;
      end loop;
      return (if Index = N then Line (Start .. Line'Last) else "");
   end Field;

   function Num (Text : String) return Real is (Real'Value (Text));

   function Ends (Text, Suffix : String) return Boolean is
     (Text'Length >= Suffix'Length
      and then Text (Text'Last - Suffix'Length + 1 .. Text'Last) = Suffix);

   function List (Text : String) return Unc.Real_Array is
      N : Natural := 1;
   begin
      for C of Text loop
         if C = ';' then
            N := N + 1;
         end if;
      end loop;
      return A : Unc.Real_Array (1 .. N) do
         for I in A'Range loop
            A (I) := Num (Field (Text, I, ';'));
         end loop;
      end return;
   end List;

   function Close (Got, Want, Tol : Real) return Boolean is
     (abs (Got - Want) <= Tol * abs (Want)
      or else (Want = 0.0 and then abs Got < 1.0e-15));

   --  Checks one row: plain value, then gradient and standard deviation.
   procedure Row
     (Id : String; R : Result; P : Unc.Uncertain_Result;
      Value, Grad, Sd : String)
   is
      G : constant Unc.Real_Array := List (Grad);
   begin
      if not Is_Ok (R) then
         Fail (Id & " plain: " & Str (R.Reason));
      elsif not Close (R.Value, Num (Value), 1.0e-12) then
         Fail (Id & " value" & R.Value'Image & " want " & Value);
      end if;
      if not Unc.Is_Ok (P) then
         Fail (Id & " propagate: " & Str (P.Reason));
         return;
      end if;
      if not Close (P.Value, Num (Value), 1.0e-12) then
         Fail (Id & " propagate value");
      end if;
      for I in G'Range loop
         if not Close (P.Gradient (I), G (I), 1.0e-9) then
            Fail (Id & " gradient" & I'Image & P.Gradient (I)'Image);
         end if;
      end loop;
      if not Close (P.Std_Dev, Num (Sd), 1.0e-9)
        and then not (Num (Sd) = 0.0 and then P.Std_Dev < 1.0e-300)
      then
         Fail (Id & " std_dev" & P.Std_Dev'Image & " want " & Sd);
      end if;
      Count := Count + 1;
   end Row;

   function Sd0 (A : Unc.Real_Array) return Unc.Real_Array is
     (Unc.Real_Array'(1 .. A'Length => 0.0));

   --  A measured number with 1 per cent standard deviation (the assumption of the oracle).
   function Pc (M : Cfg.Measured) return Cfg.Measured is (M.V, abs M.V / 100.0);

   function Curve_Pc (Key : String) return Dg.Demarcation_Curve is
      C : Dg.Demarcation_Curve := Dg.Shipped_Curve (Key);
   begin
      C.P1 := Pc (C.P1);
      C.P2 := Pc (C.P2);
      C.P3 := (if C.Hyperbola then Pc (C.P3) else C.P3);
      return C;
   end Curve_Pc;

   --  The settings with 1 per cent standard deviation for the coefficients.
   function Settings_Pc (Names : String; Field : String) return Cfg.Settings is
      S : Cfg.Settings := Cfg.Default_Settings;
      D : Cfg.Config_Result;
   begin
      for C of Names loop
         declare
            Key : constant String := Field & "." & C;
         begin
            D := Cfg.Set (S, Key, Pc (Cfg.Get (S, Key).Value));
            if not Cfg.Is_Ok (D) then
               Fail ("setting " & Key);
            end if;
         end;
      end loop;
      return S;
   end Settings_Pc;

   procedure Replay_Bolometric is
      File  : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../../tests/data/bolometric.tsv");
      Ada.Text_IO.Skip_Line (File);  --  the header
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Name : constant String := Field (Line, 1);
            Key  : constant String := Field (Line, 2);
            A    : constant Unc.Real_Array := List (Field (Line, 3));
            Z    : constant Unc.Real_Array := Sd0 (A);
            S    : Cfg.Settings := Cfg.Default_Settings;
            Dummy : Cfg.Config_Result;
         begin
            if Line'Length > 0 then
               if Name = "bolometric_luminosity_constant_erg_s" then
                  Row (Line, Bol.Bolometric_Luminosity_Constant_Erg_S (Key, A (1)),
                       Bolf.Bolometric_Luminosity_Constant_Erg_S_Propagate (Key, A, Z),
                       Field (Line, 4), Field (Line, 5), Field (Line, 6));
               elsif Name = "bolometric_luminosity_power_law_erg_s" then
                  Row (Line, Bol.Bolometric_Luminosity_Power_Law_Erg_S (Key, A (1)),
                       Bolf.Bolometric_Luminosity_Power_Law_Erg_S_Propagate (Key, A, Z),
                       Field (Line, 4), Field (Line, 5), Field (Line, 6));
               elsif Name = "xray_bolometric_correction" then
                  Dummy := Cfg.Set_Named (S, "xray_correction_from_bol", Key);
                  Row (Line, Bol.Xray_Bolometric_Correction (A (1), S),
                       Bolf.Xray_Bolometric_Correction_Propagate (A, Z, S => S),
                       Field (Line, 4), Field (Line, 5), Field (Line, 6));
               elsif Name = "bolometric_luminosity_xray_erg_s" then
                  Dummy := Cfg.Set_Named (S, "xray_correction_from_x", Key);
                  Row (Line, Bol.Bolometric_Luminosity_Xray_Erg_S (A (1), S),
                       Bolf.Bolometric_Luminosity_Xray_Erg_S_Propagate (A, Z, S => S),
                       Field (Line, 4), Field (Line, 5), Field (Line, 6));
               elsif Name = "alpha_ox" then
                  Row (Line, Bol.Alpha_Ox (A (1), A (2)),
                       Bolf.Alpha_Ox_Propagate (A, Z),
                       Field (Line, 4), Field (Line, 5), Field (Line, 6));
               elsif Name = "bolometric_luminosity_continuum_erg_s" then
                  declare
                     Band : constant Bol.Continuum_Band :=
                       (if Ends (Key, "5100") then Bol.Angstrom_5100
                        elsif Ends (Key, "3000") then Bol.Angstrom_3000
                        else Bol.Angstrom_1350);
                  begin
                     Row (Line, Bol.Bolometric_Luminosity_Continuum_Erg_S (Band, A (1), S),
                          Bolf.Bolometric_Luminosity_Continuum_Erg_S_Propagate
                            (Band, A, Z, S => S),
                          Field (Line, 4), Field (Line, 5), Field (Line, 6));
                  end;
               elsif Name = "log_luminosity_2_kev_erg_s_hz" then
                  Dummy := Cfg.Set_Named (S, "lx_luv", Key);
                  Row (Line, Bol.Log_Luminosity_2_Kev_Erg_S_Hz (A (1), S),
                       Bolf.Log_Luminosity_2_Kev_Erg_S_Hz_Propagate (A, Z, S => S),
                       Field (Line, 4), Field (Line, 5), Field (Line, 6));
               elsif Name = "alpha_ox_expected" then
                  Row (Line, Bol.Alpha_Ox_Expected (A (1), S),
                       Bolf.Alpha_Ox_Expected_Propagate (A, Z, S => S),
                       Field (Line, 4), Field (Line, 5), Field (Line, 6));
               else
                  Fail ("unknown function " & Name);
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
   end Replay_Bolometric;

   procedure Replay_Diagnostics is
      File  : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../../tests/data/diagnostics.tsv");
      Ada.Text_IO.Skip_Line (File);  --  the header
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Name : constant String := Field (Line, 1);
            Key  : constant String := Field (Line, 2);
            A    : constant Unc.Real_Array := List (Field (Line, 3));
            Z    : constant Unc.Real_Array := Sd0 (A);
         begin
            if Line'Length > 0 then
               if Name = "demarcation_log_ratio" then
                  Row (Line, Dg.Demarcation_Log_Ratio (Curve_Pc (Key), A (1)),
                       Dgf.Demarcation_Log_Ratio_Propagate (Curve_Pc (Key), A, Z),
                       Field (Line, 4), Field (Line, 5), Field (Line, 6));
               elsif Name = "demarcation_excess_dex" then
                  Row (Line, Dg.Demarcation_Excess_Dex (Curve_Pc (Key), A (1), A (2)),
                       Dgf.Demarcation_Excess_Dex_Propagate (Curve_Pc (Key), A, Z),
                       Field (Line, 4), Field (Line, 5), Field (Line, 6));
               elsif Name = "electron_density_cm3" then
                  declare
                     D : constant Dg.Density_Doublet :=
                       (if Ends (Key, "_sii") then Dg.Sii else Dg.Oii);
                     S : constant Cfg.Settings :=
                       Settings_Pc ("abc", (if D = Dg.Sii then "density_sii" else "density_oii"));
                  begin
                     Row (Line, Dg.Electron_Density_Cm3 (D, A (1), S),
                          Dgf.Electron_Density_Cm3_Propagate (D, A, Z, S => S),
                          Field (Line, 4), Field (Line, 5), Field (Line, 6));
                  end;
               elsif Name = "electron_temperature_oiii_k" then
                  declare
                     S : constant Cfg.Settings := Settings_Pc ("abcde", "temperature_oiii");
                  begin
                     Row (Line, Dg.Electron_Temperature_Oiii_K (A (1), S),
                          Dgf.Electron_Temperature_Oiii_K_Propagate (A, Z, S => S),
                          Field (Line, 4), Field (Line, 5), Field (Line, 6));
                  end;
               else
                  Fail ("unknown function " & Name);
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
   end Replay_Diagnostics;

   procedure Expect (Id : String; R : Result; Status : Status_Kind; Arg : String) is
   begin
      if R.Status /= Status or else Str (R.Argument) /= Arg then
         Fail ("invalid input " & Id & ": " & R.Status'Image & " " & Str (R.Argument));
      end if;
   end Expect;

   procedure Expect_Class
     (Id : String; R : Dg.Class_Result; Want : Dg.Emission_Line_Class) is
   begin
      if not Dg.Is_Ok (R) or else R.Class /= Want then
         Fail ("class " & Id & ": " & R.Class'Image);
      end if;
   end Expect_Class;

   NaN : constant Real := Plus_Infinity - Plus_Infinity;
begin
   Replay_Bolometric;
   Replay_Diagnostics;
   if Count /= 119 then  --  53 rows of bolometric.tsv, 66 of diagnostics.tsv
      Fail ("rows replayed:" & Count'Image);
   end if;
   --  One invalid input for each function: the status and the argument name.
   Expect ("constant", Bol.Bolometric_Luminosity_Constant_Erg_S ("heckman04_oiii", -1.0),
           Out_Of_Range, "luminosity_erg_s");
   Expect ("power_law", Bol.Bolometric_Luminosity_Power_Law_Erg_S ("netzer19_5100", 0.0),
           Out_Of_Range, "luminosity_erg_s");
   Expect ("unknown set", Bol.Bolometric_Luminosity_Constant_Erg_S ("no_such_set", 1.0e42),
           Out_Of_Range, "set");
   Expect ("xray_bolometric_correction", Bol.Xray_Bolometric_Correction (1.0),
           Out_Of_Range, "luminosity_bol_erg_s");
   Expect ("bolometric_luminosity_xray", Bol.Bolometric_Luminosity_Xray_Erg_S (-5.0),
           Out_Of_Range, "luminosity_2_10_kev_erg_s");
   Expect ("alpha_ox", Bol.Alpha_Ox (0.0, 1.0e26), Out_Of_Range, "luminosity_2500_erg_s_hz");
   Expect ("continuum", Bol.Bolometric_Luminosity_Continuum_Erg_S (Bol.Angstrom_5100, -1.0),
           Out_Of_Range, "luminosity_erg_s");
   Expect ("log_luminosity_2_kev", Bol.Log_Luminosity_2_Kev_Erg_S_Hz (NaN),
           Out_Of_Range, "log_luminosity_2500_erg_s_hz");
   Expect ("alpha_ox_expected", Bol.Alpha_Ox_Expected (Plus_Infinity),
           Out_Of_Range, "log_luminosity_2500_erg_s_hz");
   Expect ("demarcation_log_ratio", Dg.Demarcation_Log_Ratio (Dg.Shipped_Curve ("k01_maxsb_nii"), 1.0),
           Out_Of_Range, "log_x");
   Expect ("demarcation_excess_dex", Dg.Demarcation_Excess_Dex (Dg.Shipped_Curve ("k01_maxsb_nii"), 0.0, NaN),
           Out_Of_Range, "log_y");
   Expect ("unknown curve", Dg.Demarcation_Log_Ratio (Dg.Shipped_Curve ("no_such"), 0.0),
           Out_Of_Range, "curve");
   Expect ("electron_density", Dg.Electron_Density_Cm3 (Dg.Sii, 10.0), Out_Of_Range, "ratio");
   Expect ("electron_temperature", Dg.Electron_Temperature_Oiii_K (-1.0), Out_Of_Range, "ratio");
   declare
      C : constant Dg.Class_Result := Dg.Nii_Class (NaN, 0.0);
      D : constant Dg.Class_Result := Dg.Sii_Class (0.0, NaN);
      E : constant Dg.Class_Result := Dg.Oi_Class (NaN, 0.0);
      F : constant Dg.Class_Result := Dg.Combined_Class (0.0, 0.0, NaN, 0.0);
   begin
      if C.Status /= Out_Of_Range or else Str (C.Argument) /= "log_nii_ha"
        or else D.Status /= Out_Of_Range or else Str (D.Argument) /= "log_oiii_hb"
        or else E.Status /= Out_Of_Range or else Str (E.Argument) /= "log_oi_ha"
        or else F.Status /= Out_Of_Range or else Str (F.Argument) /= "log_oi_ha"
      then
         Fail ("class invalid input");
      end if;
   end;
   --  The classes on points of the diagrams (the same as tests/diagnostics.rs).
   Expect_Class ("sii star forming", Dg.Sii_Class (-1.0, 0.0), Dg.Star_Forming);
   Expect_Class ("sii seyfert", Dg.Sii_Class (0.5, 2.0), Dg.Seyfert);
   Expect_Class ("sii liner", Dg.Sii_Class (0.5, 0.0), Dg.Liner);
   Expect_Class ("nii star forming", Dg.Nii_Class (-2.0, -1.0), Dg.Star_Forming);
   Expect_Class ("nii_with", Dg.Nii_Class_With (Cfg.Default_Settings, -2.0, -1.0), Dg.Star_Forming);
   Expect_Class ("oi seyfert", Dg.Oi_Class (-0.5, 2.0), Dg.Seyfert);
   Expect_Class ("combined star forming", Dg.Combined_Class (-2.0, -1.5, -2.0, -1.0),
                 Dg.Star_Forming);
   --  The uncertain forms carry the note of a point near the pole.
   declare
      Near : constant Unc.Uncertain_Result :=
        Dgf.Demarcation_Log_Ratio_U (Dg.Shipped_Curve ("k01_maxsb_nii"), (0.45, 0.1));
   begin
      if not Unc.Is_Ok (Near) or else Near.Warning /= Unc.Near_Limit then
         Fail ("near-pole note");
      end if;
   end;
   if Failed then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   else
      Ada.Text_IO.Put_Line ("replay rest ok:" & Count'Image & " rows");
   end if;
end Test_Replay_Rest;
