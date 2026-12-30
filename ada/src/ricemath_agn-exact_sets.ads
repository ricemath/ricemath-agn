with Ricemath_Agn.Settings;

--  A helper of the _Budget forms: the settings with the coefficients of one
--  calibration field exact (standard deviation 0).
package Ricemath_Agn.Exact_Sets is

   --  Names is a list of coefficient names with commas between them. The
   --  settings are unchanged when a name is not a coefficient of the field.
   function Exact_Field
     (S : Ricemath_Agn.Settings.Settings; Field, Names : String)
      return Ricemath_Agn.Settings.Settings;

end Ricemath_Agn.Exact_Sets;
