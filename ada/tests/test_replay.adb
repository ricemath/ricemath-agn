with Ada.Command_Line;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Agn;           use Ricemath_Agn;
with Ricemath_Agn.Eddington;
with Ricemath_Agn.Settings;

--  Replays tests/data/eddington.tsv (read in place) for the ported functions
--  at the tolerance of the finished languages (value 1e-12, relative).
pragma Annotate (Gnatcheck, Exempt_On, "Metrics_Cyclomatic_Complexity",
                 "The replay dispatch keeps each existing fixture case in one procedure.");
procedure Test_Replay is
   use Ada.Strings.Fixed;
   package Cfg renames Ricemath_Agn.Settings;
   Tab    : constant Character := Character'Val (9);
   Failed : Boolean := False;
   Count  : Natural := 0;

   function Field (Line : String; N : Positive) return String is
      Start : Positive := Line'First;
      Index : Natural := 1;
   begin
      for I in Line'Range loop
         if Line (I) = Tab then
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

   --  Part N of a list "a;b;c".
   function Part (Text : String; N : Positive) return String is
      Start : Positive := Text'First;
      Index : Natural := 1;
   begin
      for I in Text'Range loop
         if Text (I) = ';' then
            if Index = N then
               return Text (Start .. I - 1);
            end if;
            Index := Index + 1;
            Start := I + 1;
         end if;
      end loop;
      return (if Index = N then Text (Start .. Text'Last) else "");
   end Part;

   procedure Check (Id : String; Got, Want : Real) is
   begin
      if abs (Got - Want) > 1.0e-12 * abs (Want) then
         Failed := True;
         Ada.Text_IO.Put_Line ("FAIL " & Id & " got" & Got'Image & " want" & Want'Image);
      end if;
      Count := Count + 1;
   end Check;

   File : Ada.Text_IO.File_Type;
   First : Boolean := True;
begin
   Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../../tests/data/eddington.tsv");
   while not Ada.Text_IO.End_Of_File (File) loop
      declare
         Line : constant String := Ada.Text_IO.Get_Line (File);
         Name : constant String := Field (Line, 2);
         S    : Cfg.Settings := Cfg.Default_Settings;
         Dummy : Cfg.Config_Result;
         R    : Result;
      begin
         if First then
            First := False;
         elsif Line'Length > 0
           and then (Name = "eddington_luminosity_erg_s"
                     or else Name = "eddington_luminosity_opacity_erg_s"
                     or else Name = "eddington_ratio"
                     or else Name = "accretion_rate_msun_yr"
                     or else Name = "eddington_accretion_rate_msun_yr"
                     or else Name = "salpeter_time_yr"
                     or else Name = "mass_after_growth_msun")
         then
            Dummy := Cfg.Set (S, "electron_mean_molecular_weight",
                              (Num (Part (Field (Line, 3), 1)), 0.1));
            Dummy := Cfg.Set (S, "radiative_efficiency",
                              (Num (Part (Field (Line, 3), 2)), 0.1));
            Dummy := Cfg.Set (S, "eddington_rate_efficiency",
                              (Num (Part (Field (Line, 3), 3)), 0.1));
            declare
               X : constant String := Field (Line, 4);
            begin
               if Name = "eddington_luminosity_erg_s" then
                  R := Eddington.Eddington_Luminosity_Erg_S (Num (X), S);
               elsif Name = "accretion_rate_msun_yr" then
                  R := Eddington.Accretion_Rate_Msun_Yr (Num (X), S);
               elsif Name = "eddington_accretion_rate_msun_yr" then
                  R := Eddington.Eddington_Accretion_Rate_Msun_Yr (Num (X), S);
               elsif Name = "salpeter_time_yr" then
                  R := Eddington.Salpeter_Time_Yr (Num (X), S);
               elsif Name = "mass_after_growth_msun" then
                  R := Eddington.Mass_After_Growth_Msun
                    (Num (Part (X, 1)), Num (Part (X, 2)), Num (Part (X, 3)), S);
               elsif Name = "eddington_ratio" then
                  R := Eddington.Eddington_Ratio
                    (Num (Part (X, 1)), Num (Part (X, 2)), S);
               else
                  R := Eddington.Eddington_Luminosity_Opacity_Erg_S
                    (Num (Part (X, 1)), Num (Part (X, 2)), S);
               end if;
            end;
            if Is_Ok (R) then
               Check (Field (Line, 1), R.Value, Num (Field (Line, 5)));
            else
               Failed := True;
               Ada.Text_IO.Put_Line ("FAIL " & Field (Line, 1) & ": " & Str (R.Reason));
            end if;
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   if Count = 0 then
      Failed := True;
      Ada.Text_IO.Put_Line ("FAIL: no row replayed");
   end if;
   --  Invalid inputs give a Result, never an exception.
   declare
      R : constant Result := Eddington.Eddington_Luminosity_Erg_S (-1.0);
      E : constant Result := Eddington.Eddington_Ratio (1.0, 0.0);
      Q : constant Result := Eddington.Eddington_Luminosity_Opacity_Erg_S (1.0, 0.0);
   begin
      if R.Status /= Out_Of_Range or else Str (R.Argument) /= "mass_msun"
        or else E.Status /= Out_Of_Range or else Str (E.Argument) /= "mass_msun"
        or else Q.Status /= Out_Of_Range or else Str (Q.Argument) /= "opacity_cm2_g"
      then
         Failed := True;
         Ada.Text_IO.Put_Line ("FAIL: invalid input");
      end if;
   end;
   if Trim (Count'Image, Ada.Strings.Both) = "" or else Failed then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   else
      Ada.Text_IO.Put_Line ("replay ok:" & Count'Image & " rows");
   end if;
end Test_Replay;
pragma Annotate (Gnatcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");
