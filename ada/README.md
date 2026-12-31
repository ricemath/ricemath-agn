<!-- user-page -->
# ricemath_agn for Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-agn/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-agn/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-agn/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-agn/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-agn/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-agn/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-agn/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-agn/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-agn/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-agn/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-agn/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-agn/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-agn/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-agn/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-agn/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-agn/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-agn/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-agn/blob/main/vb/README.md)


`ricemath_agn` is an Ada 2022 library of formulas for active galactic nuclei (AGN): Eddington luminosity, accretion rate, growth time and the settings that hold the cited constants. It is written in Ada. It uses the same settings and the same error kinds as the Python and JavaScript packages.

## Install

You need `alr` (Alire) and `gnat`. From the source folder of the library:

```
cd ada
alr build
```

To use it in your own crate, add a pin to the folder in your `alire.toml`:

```
[[depends-on]]
ricemath_agn = "*"

[[pins]]
ricemath_agn = { path = "path/to/ada" }
```

## Example

This program is `ada/examples/example.adb`:

```ada
with Ada.Long_Float_Text_IO;
with Ada.Text_IO;
with Ricemath_Agn;          use Ricemath_Agn;
with Ricemath_Agn.Eddington;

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
```

Output:

```text
L_Edd (1e8 Msun, erg/s): 1.257E+46
Ratio: 7.955E-02
Salpeter time (yr): 5.005E+07
Bad mass: OUT_OF_RANGE in mass_msun: argument `mass_msun` is outside its range
```

## Errors

A function never raises an exception for a bad input. It gives a `Result` with these parts: `Status` (`Ok`, `Out_Of_Range`, `Not_Finite`, `Bad_Std_Dev` or `Bad_Correlation`), `Value`, `Argument` (the name of the bad argument) and `Reason` (a sentence). Test `Is_Ok (R)` before you use `R.Value`. In the example, the mass -1.0 gives `Out_Of_Range` for the argument `mass_msun`.

## Uncertainty

Each function of the `Eddington`, `Xray`, `Bolometric`, `Diagnostics` and `Virial` packages has the forms of the Rust library. The forms with an uncertainty of `Eddington`, `Xray`, `Bolometric` and `Diagnostics` are in the child packages `Ricemath_Agn.Eddington.Forms`, `Ricemath_Agn.Xray.Forms`, `Ricemath_Agn.Bolometric.Forms` and `Ricemath_Agn.Diagnostics.Forms`; in `Ricemath_Agn.Virial` all forms are in the one package. The types are in `Ricemath_Agn.Uncertain`.

| Form | What it does |
|---|---|
| `Name_With (S, inputs)` | the plain call with the settings `S` first (the plain call takes `S` as an optional last argument) |
| `Name_U (inputs as Measured, S)` | one `Measured` (a value and a standard deviation, `Exact (V)` has 0) for each input; gives an `Uncertain_Result` with `Value`, `Std_Dev` and the note `Warning` (`Near_Limit`, with the input in `Warning_Input`) |
| `Name_Propagate (Values, Std_Devs, Correlation, S)` | the same for arrays; `Correlation` is optional (the inputs are independent when you give none); the result has the gradient in `Gradient (1 .. Count)` |
| `Name_Budget (inputs as Measured, S)` | only for the two thin-disc rates and for the functions of `Virial` with a set: a `Budget_Result` with `From_Inputs`, `From_Settings`, `Scatter` and `Total` |

The standard deviation of the settings (the constants, and the coefficients of a calibration set) is part of the result; give it with `Set` on the key, or with the key name plus `_sd`. A bad standard deviation gives `Bad_Std_Dev` with the name of the input; a bad correlation matrix gives `Bad_Correlation`.

## Settings

A function takes an optional last argument `S` of the type `Ricemath_Agn.Settings.Settings`. When you give none, it uses the package default (the built-in defaults until you call `Set_Default`).

| Call | What it does |
|---|---|
| `Default_Settings` | the built-in defaults |
| `Set`, `Set_Named` | change one number, or select a named calibration set |
| `Set_Fraction (S, Key, Num, Den)` | set a fraction of signed 64 bit integers with zero standard deviation; invalid fractions leave settings unchanged |
| `Fingerprint (S)` | FNV-1a (64 bit) of the Ada `Yaml` text; an Ada settings identifier, not a security hash; number formatting differs from Rust, so fingerprints are not interchangeable |
| `Apply_Yaml`, `Apply_Env_Text`, `Apply_Env_Var` | change settings from text; a call that gives an error changes nothing |
| `From_Yaml`, `From_File` | settings from text, or from a file that you name |
| `From_Environment` | the defaults, then the environment variables `RICEMATH_AGN_*` |
| `Set_Default` | set the package default |
| `Yaml`, `Describe` | write the settings as text; describe each key with its unit and citation |

A variable is named `RICEMATH_AGN_` followed by the key in upper case, with `__` between the parts, for example `RICEMATH_AGN_CONSTANTS__GRAVITATIONAL_CONSTANT=6.7e-11`. Add `_SD` to the name to set the standard deviation. The text format is the same as in `docs/pages/settings.md`. The library never searches a folder for a file.

## Functions

Units: solar masses, erg/s, erg/s/Hz, solar masses per Julian year, years, cm^2/g, keV, Mpc, K, Jy, GHz, W/Hz, km/s, kpc, dyn, parsec, arcsecond. Each function gives a `Result`. An argument outside its range gives `Out_Of_Range`. Each function below also has the forms `_With`, `_U` and `_Propagate` (see Uncertainty).

Package `Ricemath_Agn.Eddington`:

| Function | Result | Valid range |
|---|---|---|
| `Eddington_Luminosity_Erg_S (Mass_Msun)` | `4 pi G M m_p c mu_e / sigma_T`, in erg/s | mass above 0 |
| `Eddington_Luminosity_Opacity_Erg_S (Mass_Msun, Opacity_Cm2_G)` | `4 pi G M c / kappa`, in erg/s | both above 0 |
| `Electron_Scattering_Opacity_Cm2_G (Hydrogen_Mass_Fraction)` | opacity of electron scattering, in cm^2/g | fraction from 0 to 1 |
| `Eddington_Ratio (Luminosity_Bol_Erg_S, Mass_Msun)` | L divided by the Eddington luminosity (no unit) | both above 0 |
| `Accretion_Rate_Msun_Yr (Luminosity_Bol_Erg_S)` | `L / (eta c^2)`, in solar masses per year | L above 0 |
| `Eddington_Accretion_Rate_Msun_Yr (Mass_Msun)` | Eddington luminosity `/ (k c^2)`, in solar masses per year | mass above 0 |
| `Salpeter_Time_Yr (Eddington_Ratio)` | e-folding time of the mass, in years | ratio above 0 |
| `Mass_After_Growth_Msun (Mass_Msun, Eddington_Ratio, Time_Yr)` | `M exp(t / t_Salpeter)`, in solar masses | M and ratio above 0; t from 0 |
| `Accretion_Rate_Thin_Disc_Msun_Yr (Luminosity_Opt_Erg_S, Mass_Msun, Cos_Inclination)` | thin-disc accretion rate from the optical luminosity (the set `thin_disc_rate`), in solar masses per year; also `_Budget` | L and M above 0; cosine above 0 up to 1 |
| `Dimensionless_Accretion_Rate_Thin_Disc (Luminosity_5100_Erg_S, Mass_Msun, Cos_Inclination)` | dimensionless thin-disc rate from the 5100 A luminosity (the set `thin_disc_dimensionless_rate`); also `_Budget` | L and M above 0; cosine above 0 up to 1 |

Package `Ricemath_Agn.Xray`:

| Function | Result | Valid range |
|---|---|---|
| `Power_Law_Band_Ratio (Photon_Index, From_Low_Kev, From_High_Kev, To_Low_Kev, To_High_Kev)` | ratio of the power-law flux in the second band to the first band (no unit); no `_With` form | the energies above 0; each band has low below high |
| `Xray_Luminosity_Erg_S (Flux_Erg_S_Cm2, Luminosity_Distance_Mpc, Redshift, Photon_Index)` | rest-frame luminosity, in erg/s | flux and distance above 0; redshift from 0 |
| `Log_Luminosity_2_10_Kev_From_Mir_Erg_S (Log_Luminosity_12um_Erg_S)` | log10 of the 2-10 keV luminosity (erg/s) from log10 of the nuclear 12 micrometre luminosity (the set `xray_mir`) | any finite number |

Package `Ricemath_Agn.Lf` (luminosity functions; the forms `_With`, `_U` and `_Propagate` are in `Ricemath_Agn.Lf.Forms`):

| Function | Result | Valid range |
|---|---|---|
| `Double_Power_Law_Per_Dex (Log_Luminosity, Log_Luminosity_Star, Phi_Star, Gamma_1, Gamma_2)` | `Phi_Star / (r^Gamma_1 + r^Gamma_2)`, `r = 10^(Log_Luminosity - Log_Luminosity_Star)`, in the unit of `Phi_Star` (per dex); no `_With` form | all finite; `Phi_Star` above 0 |
| `Double_Power_Law_Per_Mag (Absolute_Magnitude, Magnitude_Star, Phi_Star_Per_Mag, Alpha, Beta)` | the same law per magnitude, in the unit of `Phi_Star_Per_Mag`; no `_With` form | all finite; `Phi_Star_Per_Mag` above 0 |
| `Double_Power_Law_Mag_Parameters (Phi_Star_Per_Dex, Gamma_1, Gamma_2)` | a `Mag_Parameters` record: `Phi_Star_Per_Mag = 0.4 Phi_Star_Per_Dex`, `Alpha = -(Gamma_1 + 1)`, `Beta = -(Gamma_2 + 1)`; no `_U` form | `Phi_Star_Per_Dex` above 0; the slopes finite |
| `Bolometric_Lf_Per_Dex_Mpc3 (Log_Luminosity_Bol_Erg_S, Redshift)` | bolometric luminosity function, per dex per Mpc^3 (the set `bolometric_lf`) | luminosity finite; redshift from 0 |
| `Xray_Lf_Per_Dex_Mpc3 (Log_Luminosity_2_10_Kev_Erg_S, Redshift)` | 2-10 keV luminosity function, per dex per Mpc^3 (the set `xray_lf`) | luminosity finite; redshift from 0 |
| `One_Over_Va_Density (Accessible_Volumes_Mpc3, Bin_Width)` | the 1/Va density (sum of 1/Va over the bin width) and its standard deviation, as an `Uncertain_Result`; no `_With` and no `_U` form | one or more volumes above 0 (Mpc^3); bin width above 0 |
| `Binned_Density (Count, Nodes, Accessible_Volumes_Mpc3)` | count over the trapezoid integral of the volume, with the Poisson standard deviation, as an `Uncertain_Result` | count from 1; two or more rising nodes; volumes from 0 with the same length |
| `Irac_Agn_Selected (Flux_Density_Ch1, Flux_Density_Ch2, Flux_Density_Ch3, Flux_Density_Ch4)` | `Value` is 1.0 when the source is inside the IRAC wedge (the set `irac_wedge`), else 0.0; also `_With` | the four flux densities above 0 |

Package `Ricemath_Agn.Outflow` (the forms `_With`, `_U` and `_Propagate` are in `Ricemath_Agn.Outflow.Forms`):

| Function | Result | Valid range |
|---|---|---|
| `Outflow_Max_Velocity_Km_S (Velocity_Shift_Km_S, Sigma_Km_S)` | `abs(shift) + k sigma`, in km/s (the setting `outflow_velocity_sigma_factor`) | shift finite; sigma from 0 |
| `Ionised_Gas_Mass_Balmer_Msun (Line, Luminosity_Erg_S, Density_Cm3)` | ionised gas mass from `Hbeta` or `Halpha`, in solar masses (the sets `gas_mass_hbeta`, `gas_mass_halpha`); `Oiii_5007` gives `Out_Of_Range` for `line` | luminosity and density above 0 |
| `Ionised_Gas_Mass_Oiii_Msun (Luminosity_Erg_S, Density_Cm3, Log_Oxygen_To_Solar)` | ionised gas mass from [O III], in solar masses (the set `gas_mass_oiii`) | luminosity and density above 0; abundance finite |
| `Mass_Outflow_Rate_Msun_Yr (Mass_Msun, Velocity_Km_S, Radius_Kpc)` | `B M v / R`, in solar masses per year (the setting `outflow_geometry_factor`) | mass and velocity from 0; radius above 0 |
| `Outflow_Kinetic_Power_Erg_S (Mass_Rate_Msun_Yr, Velocity_Km_S, Sigma_Km_S)` | kinetic power `Mdot (v^2 + 3 sigma^2) / 2`, in erg/s | all from 0 |
| `Outflow_Momentum_Rate_Dyn (Mass_Rate_Msun_Yr, Velocity_Km_S)` | momentum rate `Mdot v`, in dyn | both from 0 |
| `Profile_Velocities (Velocity_Km_S, Flux)` | a `Line_Velocities` record: the velocities at 5, 10, 50, 90 and 95 per cent of the flux, `W80`, `W90`, the offset and the asymmetry (km/s); no `_With` and no `_U` form | two or more rising velocities; flux from 0, not all 0 |
| `Gaussian_Sum_Velocities (Components)` | the same record for a sum of Gaussian components (`Flux`, `Velocity_Km_S`, `Sigma_Km_S`); no `_With` and no `_U` form | one or more components; flux and sigma above 0 |

Package `Ricemath_Agn.Bolometric` (luminosities in erg/s, monochromatic luminosities in erg/s/Hz). `Continuum_Band` is `Angstrom_5100`, `Angstrom_3000` or `Angstrom_1350`. `Set_Key` is the key of a shipped calibration set; an unknown key gives `Out_Of_Range` with the argument `set`.

| Function | Result | Valid range |
|---|---|---|
| `Bolometric_Luminosity_Constant_Erg_S (Set_Key, Luminosity_Erg_S)` | bolometric luminosity, in erg/s, from the factor of the set (for example `heckman04_oiii`); forms `_U`, `_Propagate`, `_Budget` | luminosity above 0 |
| `Bolometric_Luminosity_Power_Law_Erg_S (Set_Key, Luminosity_Erg_S)` | bolometric luminosity, in erg/s, from the power law of the set (for example `netzer19_5100`); forms `_U`, `_Propagate` | luminosity above 0 |
| `Xray_Bolometric_Correction (Luminosity_Bol_Erg_S)` | correction `K = L_bol / L_2-10keV` (no unit), from the setting `xray_correction_from_bol`; forms `_With`, `_U`, `_Propagate`, `_Budget` | above the solar luminosity |
| `Bolometric_Luminosity_Xray_Erg_S (Luminosity_2_10_Kev_Erg_S)` | bolometric luminosity, in erg/s, from the 2-10 keV luminosity (the setting `xray_correction_from_x`); forms `_With`, `_U`, `_Propagate`, `_Budget` | above the solar luminosity |
| `Alpha_Ox (Luminosity_2500_Erg_S_Hz, Luminosity_2_Kev_Erg_S_Hz)` | spectral index between 2500 Angstrom and 2 keV (no unit); forms `_With`, `_U`, `_Propagate` | both above 0 |
| `Bolometric_Luminosity_Continuum_Erg_S (Band, Luminosity_Erg_S)` | bolometric luminosity, in erg/s, from the continuum luminosity at the band (the setting `continuum_corrections`); forms `_With`, `_U`, `_Propagate` | luminosity above 0 |
| `Log_Luminosity_2_Kev_Erg_S_Hz (Log_Luminosity_2500_Erg_S_Hz)` | log10 of the 2 keV luminosity (erg/s/Hz) from log10 of the 2500 Angstrom luminosity (the setting `lx_luv`); forms `_With`, `_U`, `_Propagate`, `_Budget` | any finite number |
| `Alpha_Ox_Expected (Log_Luminosity_2500_Erg_S_Hz)` | expected `alpha_ox` (no unit) from log10 of the 2500 Angstrom luminosity (the setting `alpha_ox_luv`); forms `_With`, `_U`, `_Propagate` | any finite number |

Package `Ricemath_Agn.Diagnostics` (line ratios as log10 of the ratio, no unit). A `Demarcation_Curve` comes from `Shipped_Curve (Curve_Key)` (for example `k01_maxsb_nii`); an unknown key gives `Out_Of_Range` with the argument `curve`. The class functions give a `Class_Result` with `Status`, `Class` (`Star_Forming`, `Composite`, `Seyfert`, `Liner` or `Ambiguous`), `Argument` and `Reason`.

| Function | Result | Valid range |
|---|---|---|
| `Demarcation_Log_Ratio (Curve, Log_X)` | log10 of the line ratio on the curve at `Log_X`; forms `_U`, `_Propagate` | any finite number; below the pole of a hyperbola |
| `Demarcation_Excess_Dex (Curve, Log_X, Log_Y)` | `Log_Y` minus the curve at `Log_X`, in dex; forms `_U`, `_Propagate` | any finite numbers; `Log_X` below the pole |
| `Nii_Class (Log_Nii_Ha, Log_Oiii_Hb)` | class from the [N II] diagram; form `_With` | finite numbers |
| `Sii_Class (Log_Sii_Ha, Log_Oiii_Hb)` | class from the [S II] diagram (no `Composite`); form `_With` | finite numbers |
| `Oi_Class (Log_Oi_Ha, Log_Oiii_Hb)` | class from the [O I] diagram (no `Composite`); form `_With` | finite numbers |
| `Combined_Class (Log_Nii_Ha, Log_Sii_Ha, Log_Oi_Ha, Log_Oiii_Hb)` | class from the three diagrams, `Ambiguous` when they do not agree; form `_With` | finite numbers |
| `Electron_Density_Cm3 (Doublet, Ratio)` | electron density, in cm^-3, from the line ratio of the doublet (`Sii` or `Oii`); forms `_With`, `_U`, `_Propagate` | ratio inside the range of the set |
| `Electron_Temperature_Oiii_K (Ratio)` | electron temperature, in K, from the [O III] line ratio; forms `_With`, `_U`, `_Propagate` | ratio above 0 on the valid branch |

Package `Ricemath_Agn.Radio` (the forms `_With`, `_U` and `_Propagate` are in `Ricemath_Agn.Radio.Forms`):

| Function | Result | Valid range |
|---|---|---|
| `Radio_Luminosity_W_Hz (Flux_Density_Jy, Luminosity_Distance_Mpc, Redshift, Spectral_Index)` | `4 pi D^2 S (1+z)^-(1+alpha)` for `S ~ nu^alpha`, in W/Hz | flux and distance above 0; redshift from 0; index finite |
| `Radio_Loudness (Flux_Density_Radio_Jy, Frequency_Ghz, Redshift, Spectral_Index, Flux_Density_2500_Jy)` | `R = f(6 cm) / f(2500 A)` of rest-frame flux densities (no unit); the setting is `radio_loudness_frequency_ghz` | fluxes and frequency above 0; redshift from 0; index finite |
| `Log_Radio_Core_Luminosity_Erg_S (Log_Luminosity_2_10_Kev_Erg_S, Log_Mass_Msun)` | log10 of the core luminosity at 5 GHz, in log10 erg/s (the set `fundamental_plane_radio`); also `_Budget` | any finite numbers |
| `Log_Mass_Msun_From_Fundamental_Plane (Log_Radio_Core_Luminosity_Erg_S, Log_Luminosity_2_10_Kev_Erg_S)` | log10 of the mass, in log10 solar masses (the set `fundamental_plane_mass`); also `_Budget` | any finite numbers |
| `Log_Cavity_Power_Erg_S (Set, Log_Radio_Luminosity_Erg_S)` | log10 of the jet (cavity) power, in log10 erg/s; `Set` is the key of a set (`cavagnolo10_14` or `cavagnolo10_200_400`); the forms `_U`, `_Propagate` and `_Budget` take the set first; no `_With` form | any finite number; an unknown key gives the argument `set` |

Package `Ricemath_Agn.Scaling` (the forms `_With`, `_U` and `_Propagate` are in `Ricemath_Agn.Scaling.Forms`):

| Function | Result | Valid range |
|---|---|---|
| `Host_Log_Mass_Msun (Set, Host_Property)` | log10 of the mass from the host property for the set with the key `Set` (for example `kh13_msigma`), in log10 solar masses; the forms `_U`, `_Propagate` and `_Budget` take the set first; no `_With` form | property above 0; an unknown key gives the argument `set` |
| `Log_Mass_Msun_From_Velocity_Dispersion (Host_Property)` | the same with the setting `scaling_velocity_dispersion` (default `kh13_msigma`); the property is in km/s | above 0 |
| `Log_Mass_Msun_From_Bulge_Mass (Host_Property)` | the same with `scaling_bulge_mass` (default `kh13_mbulge`); solar masses | above 0 |
| `Log_Mass_Msun_From_Bulge_Luminosity_K (Host_Property)` | the same with `scaling_bulge_luminosity_k` (default `kh13_mlk`); solar luminosities | above 0 |
| `Log_Mass_Msun_From_Bulge_Luminosity_V (Host_Property)` | the same with `scaling_bulge_luminosity_v` (default `mm13_ml_early`); solar luminosities | above 0 |
| `Log_Mass_Msun_From_Stellar_Mass (Host_Property)` | the same with `scaling_stellar_mass` (default `rv15_mbh_mstar_agn`); solar masses | above 0 |
| `Sphere_Of_Influence_Radius_Pc (Mass_Msun, Velocity_Dispersion_Km_S)` | `G M / sigma^2`, in parsec (the constants of the settings) | both above 0 |
| `Sphere_Of_Influence_Angle_Arcsec (Mass_Msun, Velocity_Dispersion_Km_S, Distance_Mpc)` | the radius over the distance, in arcsecond; the distance is the angular diameter distance in Mpc | all above 0 |

Package `Ricemath_Agn.Virial` (lags in days, line widths in km/s, luminosities in erg/s, masses in solar masses, radii in light-days; `log` is log10). The types `Broad_Line` (`H_Alpha`, `H_Beta`, `Mg_II`, `C_IV`), `Line_Width_Kind` (`Fwhm`, `Line_Dispersion`), `Virial_Calibration` and `Radius_Luminosity` hold a calibration set; `Named_Virial_Set (Key)` and `Named_Radius_Set (Key)` give a shipped set (`Found` is False for an unknown key). A set that is not valid gives `Out_Of_Range` for the argument `set`.

| Function | Result | Valid range |
|---|---|---|
| `Rest_Frame_Lag_Days (Lag_Observed_Days, Redshift)` | observed lag / (1 + z), in days; `_U` and `_Propagate`, no setting | lag above 0; redshift from 0 |
| `Virial_Product_Msun (Lag_Days, Line_Width_Km_S)` | `c tau W^2 / (G Msun)` in solar masses (about 1.95e5 for 1 day and 1000 km/s); `_With`, `_U`, `_Propagate` | both above 0 |
| `Reverberation_Log_Mass_Msun (Width_Kind, Lag_Days, Line_Width_Km_S)` | log10 of the virial product plus the setting `log_virial_factor_fwhm` or `log_virial_factor_line_dispersion`; `_With`, `_U`, `_Propagate` | both above 0 |
| `Virial_Log_Mass_Msun (Set, Line_Width_Km_S, Luminosity_Erg_S)` | log10 of the single-epoch mass from the set of the caller; `_U`, `_Propagate`, `_Budget` | both above 0 |
| `Single_Epoch_Log_Mass_Msun (Line, Line_Width_Km_S, Luminosity_Erg_S)` | the same with the set of the setting for the line (`virial_hbeta`, `virial_mgii`, `virial_civ`, `virial_halpha`); `_With`, `_U`, `_Propagate`, `_Budget` | both above 0 |
| `Radius_Luminosity_Log_Radius_Light_Days (Set, Luminosity_Erg_S)` | log10 of the radius in light-days from the set of the caller; `_U`, `_Propagate`, `_Budget` | luminosity above 0 |
| `Hbeta_Log_Radius_Light_Days (Luminosity_5100_Erg_S)` | the same with the set of the setting `radius_luminosity_hbeta`; `_With`, `_U`, `_Propagate`, `_Budget` | luminosity above 0 |

The `_U` and `_Propagate` forms of a function with a set give the note `Outside_Calibration` when the logarithm of an input is outside the range of the set.

Array calls are in `Ricemath_Agn.Batch`. Each call takes caller-owned output
arrays of `Result` (or `Diagnostics.Class_Result`) and returns a `Batch_Status`.
`Status` and `Failed_Index` identify the first bad row (a zero-based offset);
every row has its own status, argument and reason. Rows after an error are
still evaluated. Arrays may have different lower bounds but must have equal
lengths. A length error leaves the outputs unchanged; empty arrays succeed.
Each row's valid range and units are those of the scalar call above.

| Batch function | Array inputs; other arguments |
|---|---|
| `Eddington_Ratio_Batch` | luminosity in erg/s, mass in solar masses; optional settings |
| `Bolometric_Luminosity_Continuum_Erg_S_Batch` | luminosity in erg/s; continuum band and optional settings |
| `Virial_Log_Mass_Msun_Batch` | width in km/s, luminosity in erg/s; virial calibration |
| `Single_Epoch_Log_Mass_Msun_Batch` | width in km/s, luminosity in erg/s; broad line and optional settings |
| `Nii_Class_Batch` | log [N II]/H alpha, log [O III]/H beta; optional settings |
| `Sii_Class_Batch` | log [S II]/H alpha, log [O III]/H beta; optional settings |
| `Oi_Class_Batch` | log [O I]/H alpha, log [O III]/H beta; optional settings |
| `Double_Power_Law_Per_Dex_Batch` | log luminosity; scalar log break luminosity, normalisation and slopes |
| `Double_Power_Law_Per_Mag_Batch` | absolute magnitude; scalar break magnitude, normalisation and slopes |
| `Bolometric_Lf_Per_Dex_Mpc3_Batch` | log bolometric luminosity in erg/s, redshift; optional settings |

## Release notes

- 0.1.0-dev: first version. The `Eddington`, `Xray`, `Lf`, `Outflow`, `Bolometric`, `Diagnostics`, `Radio`, `Scaling` and `Virial` packages with the forms `_With`, `_U`, `_Propagate` and `_Budget`, the uncertain types (`Ricemath_Agn.Uncertain`), the settings (`RICEMATH_AGN_*` variables, text, file), the calibration tables, and the type `Result`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
