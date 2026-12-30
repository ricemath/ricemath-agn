with Ada.Long_Float_Text_IO;
with Ada.Text_IO;
with Ricemath_Agn;          use Ricemath_Agn;
with Ricemath_Agn.Eddington;

--  The example of ada/README.md. The gate runs it and compares the output with the page.
procedure Example is
   procedure Show (Label : String; R : Result) is
   begin
      Ada.Text_IO.Put (Label & ": ");
      if Is_Ok (R) then
         Ada.Long_Float_Text_IO.Put (R.Value, Fore => 1, Aft => 3, Exp => 3);
      else
         Ada.Text_IO.Put (Status_Kind'Image (R.Status) & " in " & Str (R.Argument)
                          & ": " & Str (R.Reason));
      end if;
      Ada.Text_IO.New_Line;
   end Show;
begin
   Show ("L_Edd (1e8 Msun, erg/s)", Ricemath_Agn.Eddington.Eddington_Luminosity_Erg_S (1.0e8));
   Show ("Ratio", Ricemath_Agn.Eddington.Eddington_Ratio (1.0e45, 1.0e8));
   Show ("Salpeter time (yr)", Ricemath_Agn.Eddington.Salpeter_Time_Yr (1.0));
   Show ("Bad mass", Ricemath_Agn.Eddington.Eddington_Luminosity_Erg_S (-1.0));
end Example;
