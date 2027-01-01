with Ada.Characters.Handling;
with Ada.Command_Line;
with Ada.Containers.Indefinite_Ordered_Maps;
with Ada.Containers.Indefinite_Ordered_Sets;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Text_IO;

--  Coverage test: each function of the C header is counted by its full name
--  (the endings _u, _propagate, _with, _budget and _batch are not removed).
--  The module of a
--  function is the file of src/ that declares it. The list Open_Modules holds
--  the modules that are still open. The test fails when a function of a
--  module that is not on the list is missing, and when a complete module is
--  on the list. A header with no function found is an error.
procedure Test_Coverage is
   use Ada.Strings.Fixed;
   package Sets is new Ada.Containers.Indefinite_Ordered_Sets (String);
   package Maps is new Ada.Containers.Indefinite_Ordered_Maps (String, String);

   Header_Path : constant String := "../../capi/include/ricemath_agn.h";
   Src_Dir     : constant String := "../src";
   Rust_Dir    : constant String := "../../src";
   Failed      : Boolean := False;

   Empty_Header : exception;

   function Lower (S : String) return String renames Ada.Characters.Handling.To_Lower;

   function Is_Name_Char (C : Character) return Boolean is
     (C in 'a' .. 'z' or else C in '0' .. '9' or else C = '_');

   --  The function name -> module (file of src/) for each "pub fn".
   function Rust_Modules (Dir : String) return Maps.Map is
      Result : Maps.Map;
      Search : Ada.Directories.Search_Type;
      Item   : Ada.Directories.Directory_Entry_Type;
   begin
      Ada.Directories.Start_Search (Search, Dir, "*.rs");
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Item);
         declare
            File   : Ada.Text_IO.File_Type;
            Module : constant String := Ada.Directories.Base_Name (Ada.Directories.Simple_Name (Item));
            Key    : constant String := "pub fn ";
         begin
            Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Ada.Directories.Full_Name (Item));
            while not Ada.Text_IO.End_Of_File (File) loop
               declare
                  Line : constant String := Ada.Text_IO.Get_Line (File);
                  I    : constant Natural := Index (Line, Key);
               begin
                  if I > 0 then
                     declare
                        B : constant Positive := I + Key'Length;
                        E : Natural := B;
                     begin
                        while E <= Line'Last and then Is_Name_Char (Line (E)) loop
                           E := E + 1;
                        end loop;
                        if E > B and then not Result.Contains (Line (B .. E - 1)) then
                           Result.Include (Line (B .. E - 1), Module);
                        end if;
                     end;
                  end if;
               end;
            end loop;
            Ada.Text_IO.Close (File);
         end;
      end loop;
      Ada.Directories.End_Search (Search);
      return Result;
   end Rust_Modules;

   --  The names "rm_agn_<name>(" of the header.
   function Header_Names (Path : String) return Sets.Set is
      File   : Ada.Text_IO.File_Type;
      Result : Sets.Set;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Key  : constant String := "rm_agn_";
            I    : Natural := Line'First;
         begin
            loop
               I := Index (Line, Key, I);
               exit when I = 0;
               declare
                  B : constant Positive := I + Key'Length;
                  E : Natural := B;
               begin
                  while E <= Line'Last and then Is_Name_Char (Line (E)) loop
                     E := E + 1;
                  end loop;
                  declare
                     N : Natural := E;
                  begin
                     while N <= Line'Last and then Line (N) = ' ' loop
                        N := N + 1;
                     end loop;
                     if E > B and then N <= Line'Last and then Line (N) = '('
                       and then (I = Line'First or else not Is_Name_Char (Line (I - 1)))
                     then
                        Result.Include (Line (B .. E - 1));
                     end if;
                  end;
                  I := E;
               end;
            end loop;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Header_Names;

   --  The names of functions and procedures declared in the .ads files.
   function Ada_Names (Dir, Drop : String) return Sets.Set is
      Result : Sets.Set;
      Search : Ada.Directories.Search_Type;
      Item   : Ada.Directories.Directory_Entry_Type;
   begin
      Ada.Directories.Start_Search (Search, Dir, "*.ads");
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Item);
         declare
            File : Ada.Text_IO.File_Type;
         begin
            Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Ada.Directories.Full_Name (Item));
            while not Ada.Text_IO.End_Of_File (File) loop
               declare
                  Line : constant String := Lower (Trim (Ada.Text_IO.Get_Line (File), Ada.Strings.Left));
                  Pos  : Natural := 0;
               begin
                  if Line'Length > 9 and then Line (Line'First .. Line'First + 8) = "function " then
                     Pos := Line'First + 9;
                  elsif Line'Length > 10 and then Line (Line'First .. Line'First + 9) = "procedure " then
                     Pos := Line'First + 10;
                  end if;
                  if Pos > 0 then
                     declare
                        E : Natural := Pos;
                     begin
                        while E <= Line'Last and then Is_Name_Char (Line (E)) loop
                           E := E + 1;
                        end loop;
                        if Line (Pos .. E - 1) /= Drop then
                           Result.Include (Line (Pos .. E - 1));
                        end if;
                     end;
                  end if;
               end;
            end loop;
            Ada.Text_IO.Close (File);
         end;
      end loop;
      Ada.Directories.End_Search (Search);
      return Result;
   end Ada_Names;

   --  The forms of this language come with its own task. Only defer a C
   --  number form when its plain function is also declared in the header.
   function Deferred_Number_Form (Name : String; Names : Sets.Set) return Boolean is
      function Has_Plain (Suffix : String) return Boolean is
        (Name'Length > Suffix'Length
         and then Name (Name'Last - Suffix'Length + 1 .. Name'Last) = Suffix
         and then Names.Contains (Name (Name'First .. Name'Last - Suffix'Length)));
   begin
      return Has_Plain ("_f32") or else Has_Plain ("_ratio") or else Has_Plain ("_i64");
   end Deferred_Number_Form;

   --  The problems of the coverage. Raises Empty_Header.
   function Problems
     (Names : Sets.Set; Modules : Maps.Map; Have : Sets.Set; Open : Sets.Set)
      return Sets.Set
   is
      Result  : Sets.Set;
      Modules_Seen, Incomplete : Sets.Set;
   begin
      if Names.Is_Empty then
         raise Empty_Header;
      end if;
      for Name of Names loop
         if Deferred_Number_Form (Name, Names) then
            null;
         elsif not Modules.Contains (Name) then
            if not (Name'Length >= 9 and then Name (Name'First .. Name'First + 8) = "settings_") then
               Result.Include ("no module in src/ for " & Name);
            end if;
         else
            Modules_Seen.Include (Modules (Name));
            if not Have.Contains (Name) then
               Incomplete.Include (Modules (Name));
               if not Open.Contains (Modules (Name)) then
                  Result.Include ("missing: " & Name & " (module " & Modules (Name) & ")");
               end if;
            end if;
         end if;
      end loop;
      for M of Open loop
         if not Modules_Seen.Contains (M) then
            Result.Include ("the open list names a module with no function: " & M);
         elsif not Incomplete.Contains (M) then
            Result.Include ("the module " & M & " is complete: take it off the open list");
         end if;
      end loop;
      return Result;
   end Problems;

   --  THE list of the modules that are still open (all others are complete).
   function Open_Set return Sets.Set is (Sets.Empty_Set);

   procedure Fail (Message : String) is
   begin
      Failed := True;
      Ada.Text_IO.Put_Line ("FAIL " & Message);
   end Fail;

   procedure Write (Path, Text : String) is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put (File, Text);
      Ada.Text_IO.Close (File);
   end Write;

   Names   : constant Sets.Set := Header_Names (Header_Path);
   Modules : constant Maps.Map := Rust_Modules (Rust_Dir);
   Have    : constant Sets.Set := Ada_Names (Src_Dir, "");
   procedure Check_Removed (Removed : String) is
      Less : Sets.Set := Have;
      Gap  : Sets.Set;
   begin
      if not Less.Contains (Removed) then
         Fail ("the test of the removed function needs " & Removed);
         return;
      end if;
      Less.Exclude (Removed);
      Gap := Problems (Names, Modules, Less, Open_Set);
      if not Gap.Contains ("missing: " & Removed & " (module " & Modules (Removed) & ")") then
         Fail ("a removed function is not named: " & Removed);
      end if;
   end Check_Removed;

begin
   --  Given C number forms, defer only names whose plain C export exists.
   --  An unknown suffix or orphan form must retain the coverage failure.
   declare
      Examples : Sets.Set;
      Gap      : Sets.Set;
   begin
      Examples.Include ("eddington_ratio");
      Examples.Include ("eddington_ratio_f32");
      Examples.Include ("eddington_ratio_ratio");
      Examples.Include ("eddington_ratio_i64");
      if not Problems (Examples, Modules, Have, Open_Set).Is_Empty then
         Fail ("C number forms with a plain export are not deferred");
      end if;
      Examples.Include ("orphan_f32");
      Examples.Include ("orphan_ratio");
      Examples.Include ("orphan_i64");
      Examples.Include ("eddington_ratio_unknown");
      Gap := Problems (Examples, Modules, Have, Open_Set);
      if Natural (Gap.Length) /= 4 then
         Fail ("unknown names or orphan forms escaped coverage");
      end if;
      for Name of Examples loop
         if Name = "orphan_f32" or else Name = "orphan_ratio"
           or else Name = "orphan_i64" or else Name = "eddington_ratio_unknown"
         then
            if not Gap.Contains ("no module in src/ for " & Name) then
               Fail ("unrecognised C name was deferred: " & Name);
            end if;
         end if;
      end loop;
   end;
   --  1. The real header: nothing is missing, and the open list is right.
   declare
      Gap : constant Sets.Set := Problems (Names, Modules, Have, Open_Set);
   begin
      for P of Gap loop
         Fail (P);
      end loop;
   end;
   --  2. A copy of ada/ without one function of a complete module: named.
   Check_Removed ("eddington_luminosity_erg_s");
   Check_Removed ("eddington_ratio_batch");
   Check_Removed ("eddington_luminosity_erg_s_u");
   Check_Removed ("eddington_luminosity_erg_s_propagate");
   Check_Removed ("eddington_luminosity_erg_s_with");
   Check_Removed ("xray_luminosity_erg_s_u");
   Check_Removed ("xray_lf_per_dex_mpc3_propagate");
   Check_Removed ("profile_velocities");
   Check_Removed ("outflow_momentum_rate_dyn_with");
   Check_Removed ("log_luminosity_2_10_kev_from_mir_erg_s_propagate");
   Check_Removed ("radio_luminosity_w_hz");
   Check_Removed ("radio_loudness_u");
   Check_Removed ("log_radio_core_luminosity_erg_s_with");
   Check_Removed ("log_mass_msun_from_fundamental_plane_budget");
   Check_Removed ("log_cavity_power_erg_s_propagate");
   Check_Removed ("virial_product_msun");
   Check_Removed ("single_epoch_log_mass_msun_u");
   Check_Removed ("hbeta_log_radius_light_days_budget");
   Check_Removed ("host_log_mass_msun_budget");
   Check_Removed ("log_mass_msun_from_stellar_mass");
   Check_Removed ("sphere_of_influence_angle_arcsec_u");
   --  3. A header with no function fails.
   Write ("empty_header.h", "/* nothing */" & Character'Val (10));
   begin
      declare
         Gap : constant Sets.Set :=
           Problems (Header_Names ("empty_header.h"), Modules, Have, Open_Set);
      begin
         Fail ("an empty header passed with" & Gap.Length'Image);
      end;
   exception
      when Empty_Header => null;
   end;
   Ada.Directories.Delete_File ("empty_header.h");
   --  4. A complete module on the open list fails.
   declare
      Open : Sets.Set := Open_Set;
   begin
      Open.Include ("eddington");
      Open.Include ("radio");
      Open.Include ("scaling");
      if not Problems (Names, Modules, Have, Open).Contains
        ("the module eddington is complete: take it off the open list")
      then
         Fail ("a complete module on the open list is not found");
      end if;
   end;
   --  5. A missing declaration is allowed only while its module is open.
   declare
      Open : Sets.Set := Open_Set;
      Less : Sets.Set := Have;
   begin
      Less.Exclude ("virial_product_msun");
      Open.Include ("virial");
      if not Problems (Names, Modules, Less, Open).Is_Empty then
         Fail ("a missing function in an open module is not allowed");
      end if;
      Open.Exclude ("virial");
      if not Problems (Names, Modules, Less, Open).Contains
        ("missing: virial_product_msun (module virial)")
      then
         Fail ("an open module off the list is not found");
      end if;
   end;
   if Failed then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   else
      Ada.Text_IO.Put_Line ("coverage ok");
   end if;
end Test_Coverage;
