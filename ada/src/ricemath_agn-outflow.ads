with Ricemath_Agn.Settings;
with Ricemath_Agn.Uncertain;

--  Outflows. The forms with an uncertainty (_U, _Propagate) and the _With
--  forms are in the child package Outflow.Forms.
package Ricemath_Agn.Outflow is

   --  |velocity_shift| + k sigma; k is the setting outflow_velocity_sigma_factor.
   function Outflow_Max_Velocity_Km_S
     (Velocity_Shift_Km_S, Sigma_Km_S : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   type Gas_Mass_Line is (Hbeta, Halpha, Oiii_5007);

   --  Ionised gas mass (solar masses) from a Balmer line (Hbeta or Halpha),
   --  a luminosity (erg/s) and a density (cm^-3). Oiii_5007 is a bad line.
   function Ionised_Gas_Mass_Balmer_Msun
     (Line : Gas_Mass_Line; Luminosity_Erg_S, Density_Cm3 : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  Ionised gas mass (solar masses) from [O III]: the luminosity (erg/s),
   --  the density (cm^-3) and the log oxygen abundance to solar.
   function Ionised_Gas_Mass_Oiii_Msun
     (Luminosity_Erg_S, Density_Cm3, Log_Oxygen_To_Solar : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  Mass outflow rate (solar masses per year) from the mass (solar
   --  masses), the velocity (km/s) and the radius (kpc).
   function Mass_Outflow_Rate_Msun_Yr
     (Mass_Msun, Velocity_Km_S, Radius_Kpc : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  Kinetic power (erg/s) from the mass rate (solar masses per year), the
   --  velocity and the sigma (km/s).
   function Outflow_Kinetic_Power_Erg_S
     (Mass_Rate_Msun_Yr, Velocity_Km_S, Sigma_Km_S : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  Momentum rate (dyn) from the mass rate (solar masses per year) and
   --  the velocity (km/s).
   function Outflow_Momentum_Rate_Dyn
     (Mass_Rate_Msun_Yr, Velocity_Km_S : Real;
      S : Ricemath_Agn.Settings.Settings :=
        Ricemath_Agn.Settings.Current_Default) return Result;

   --  The percentile velocities of a line (km/s) and the values that follow.
   type Line_Velocities is record
      Status        : Status_Kind := Ok;
      Argument      : Text;
      Reason        : Text;
      V05_Km_S      : Real := 0.0;
      V10_Km_S      : Real := 0.0;
      V50_Km_S      : Real := 0.0;
      V90_Km_S      : Real := 0.0;
      V95_Km_S      : Real := 0.0;
      W80_Km_S      : Real := 0.0;
      W90_Km_S      : Real := 0.0;
      Offset_Km_S   : Real := 0.0;
      Asymmetry     : Real := 0.0;
   end record;

   --  The velocities of a flux profile (the trapezoid rule). The two arrays
   --  have the same length (2 or more); the velocities rise.
   function Profile_Velocities
     (Velocity_Km_S, Flux : Ricemath_Agn.Uncertain.Real_Array)
      return Line_Velocities;

   type Gaussian_Component is record
      Flux          : Real;
      Velocity_Km_S : Real;
      Sigma_Km_S    : Real;
   end record;
   type Gaussian_Components is array (Positive range <>) of Gaussian_Component;

   --  The velocities of a sum of Gaussian components (one or more).
   function Gaussian_Sum_Velocities
     (Components : Gaussian_Components) return Line_Velocities;

private

   package Unc renames Ricemath_Agn.Uncertain;
   subtype Cfg is Ricemath_Agn.Settings.Settings;

   function Core_Vmax (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Hbeta (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Halpha (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Oiii (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Rate (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Power (S : Cfg; V : Unc.Real_Array) return Unc.Core;
   function Core_Mom (S : Cfg; V : Unc.Real_Array) return Unc.Core;

   function Lim_Vmax return Unc.Limit_Array;
   function Lim_Balmer return Unc.Limit_Array;
   function Lim_Oiii return Unc.Limit_Array;
   function Lim_Rate return Unc.Limit_Array;
   function Lim_Power return Unc.Limit_Array;
   function Lim_Mom return Unc.Limit_Array;

end Ricemath_Agn.Outflow;
