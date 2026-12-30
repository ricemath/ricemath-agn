# Calibration sets

In Fortran, give the key of a set as the first (text) argument of the function; see `fortran/README.md`.

## `davislaor11_mdot` (kind `ThinDiscRate`)

Paper: Davis & Laor 2011, arXiv:1012.3213, Eq. 7. Relation: `Mdot = 2.6 Msun/yr (L_opt,45 / cos i)^(3/2) M_8^-1`,
with `L_opt` = `nu L_nu` at 4861 Angstrom in units of 1e45 erg/s and `M_8` = `M` / 1e8 solar masses. The paper derives
it for a thin disc with a local blackbody, on the part of the spectrum where `nu L_nu` follows `nu^(1/3)`; the paper
uses cos i = 0.8 for its models. The paper gives no scatter and no standard deviation: both are 0. It is the default of
`Settings::thin_disc_rate`; this is a choice, and `set_named("thin_disc_rate", key)` or the config key
`thin_disc_rate` changes it. Coefficients: `coefficient`, `luminosity_exponent`, `mass_exponent`,
`reference_luminosity`, `reference_mass`.

The set `du16_dimensionless_mdot` is not shipped yet (its source is not in `docs/sources/`).

The rule: a set is shipped only when the reading of its source is equal to the planner record in
`spec/calibrations/`. When the two readings are not equal, the set is left out and both readings are named in the
expansion note of the task.

## Kinds `VirialCalibration` and `RadiusLuminosity`

`VirialCalibration`: `log10(M/Msun) = zero_point + log10(coefficient) + log_virial_factor + luminosity_exponent
log10(L/reference_luminosity_erg_s) + width_exponent log10(W/reference_width_km_s)`. `RadiusLuminosity`:
`log10(R/light-day) = zero_point + log10(coefficient radius_unit_light_days) + luminosity_exponent
log10(L/reference_luminosity_erg_s)`. A coefficient that a source does not have is exact and neutral (`coefficient` 1,
`log_virial_factor` 0, `radius_unit_light_days` 1). The width exponent and the references are exact unless a
standard deviation is given. The valid range of each set is not limited (the papers give none for these relations).
The five settings fields choose a default set; the sets can also be given to `virial_log_mass_msun` and
`radius_luminosity_log_radius_light_days`. The defaults are a choice of the library.

Vestergaard & Peterson 2006, arXiv:astro-ph/0601303 (reverberation-mapped AGN; FWHM or line dispersion; the factor is
inside the zero point). `scatter` is the scatter that the paper gives for the zero point.
- `vp06_hbeta_fwhm_l5100` (Eq. 5): H-beta FWHM, `lambda L_lambda` at 5100 A; zero point 6.91 (sd 0.02); scatter 0.43.
- `vp06_hbeta_fwhm_lhbeta` (Eq. 6): H-beta FWHM, the H-beta line luminosity (reference 1e42 erg/s); 6.67 (sd 0.03); 0.43.
- `vp06_civ_fwhm_l1350` (Eq. 7): C IV FWHM, `lambda L_lambda` at 1350 A; 6.66 (sd 0.01); 0.36.
- `vp06_civ_sigma_l1350` (Eq. 8): C IV line dispersion, `lambda L_lambda` at 1350 A; 6.73 (sd 0.01); 0.33.

Vestergaard & Osmer 2009, arXiv:0904.3348 (SDSS DR3 quasars and reverberation anchors):
- `vo09_mgii_fwhm_l3000` (Eq. 1): Mg II FWHM, `lambda L_lambda` at 3000 A; zero point 6.86 (the paper prints no
  error); `scatter` 0.55 is the 1 sigma scatter in the absolute zero points, as the paper gives it.

Shen et al. 2011, arXiv:1006.5178 (SDSS DR7 quasars; reference width 1 km/s). The paper gives no intrinsic scatter of
these relations: `scatter` is 0 (the paper says "about 0.4 dex or more for virial estimates" in general, not per relation).
- `shen11_mgii` (Eq. 8): Mg II FWHM, `lambda L_lambda` at 3000 A; `(a, b) = (0.740, 0.62)`.
- `shen11_eq10_halpha` (Eq. 10): H-alpha FWHM and the total H-alpha line luminosity (reference 1e42 erg/s);
  0.379, luminosity exponent 0.43, width exponent 2.1.

Woo et al. 2015, arXiv:1412.7225 (z < 0.1 narrow-line Seyfert 1 galaxies; H0 = 70). The paper gives no intrinsic
scatter of the relation: `scatter` is 0. `zero_point` is the printed exponent of 10 without f; `log_virial_factor` is
the log f of the record `woo15_f_fwhm_sigma` for the same kind of width (0.05 for FWHM, 0.65 for line dispersion;
sd 0.12). Luminosity: the H-alpha line (reference 1e42 erg/s); luminosity exponent 0.46, width exponent 2.06.
- `woo15_halpha_fwhm` (Eq. 5): zero point 6.544. `woo15_halpha_sigma` (Eq. 6): zero point 6.561.

Bentz et al. 2013, arXiv:1303.1742, Table 14 (reverberation-mapped AGN, host light removed; `lambda L_lambda` at 5100 A;
H0 = 72). The table prints a variance of the scatter about the fit; `scatter` is its square root.
- `bentz13_rl_all` (row All, N = 71): K 1.527 (+0.031/-0.031, sd 0.031), alpha 0.533 (+0.035/-0.033, sd 0.035, the larger
  side); variance 0.036, scatter 0.18973665961010275.
- `bentz13_rl_clean` (row Clean, N = 70): K 1.555 (sd 0.024), alpha 0.542 (+0.027/-0.026, sd 0.027); variance 0.018,
  scatter 0.1341640786499874.

Shen et al. 2024, arXiv:2305.01014 (SDSS-RM, final samples; H0 = 70). Single-epoch sets use Eqs. 3 to 5 and the last block
of Table 4: the luminosity is the continuum luminosity of the mean spectrum (`lambda L_lambda`, host-corrected at 5100 A),
the width is the FWHM of the mean spectrum in km/s (reference width 1 km/s). `zero_point` is the printed constant C
(exact); the exponents are fixed in the paper and exact. `scatter` is the intrinsic scatter of Table 4. The paper gives no
range of the fit for these sets, so the range is not limited. The paper also prints a second value of C, from an MCMC fit
with the exponents fixed; the sets hold the printed default C, not this value.
- `shen24_se_hbeta` (Eq. 3): H-beta, L5100 with pivot 1e44 erg/s; C 0.85 (MCMC fit 0.75, +0.05/-0.05); exponents 0.5 and
  2.0; scatter 0.45 (+0.04/-0.04); N = 80.
- `shen24_se_mgii` (Eq. 4): Mg II, L3000 with pivot 1e45 erg/s; C -2.05 (MCMC fit -1.97, +0.04/-0.04); exponents 0.6 and
  3.0; scatter 0.47 (+0.03/-0.03); N = 124.
- `shen24_se_civ` (Eq. 5): C IV, L1350 with pivot 1e45 erg/s; C 1.40 (MCMC fit 1.31, +0.06/-0.06); exponents 0.5 and 2.0;
  scatter 0.58 (+0.05/-0.04); N = 88.

Shen et al. 2024, Table 4, first row of each line (a rest-frame lag in days is a radius in light-days; fit with the
Bayesian method of Kelly 2007). `valid_min` and `valid_max` are the "X range" of the table (log10 of the luminosity in
erg/s). Where the table prints two sides, the standard deviation is the larger side. The rows with the slope fixed (0.533,
0.39, 0.45) are not sets of the library.
- `shen24_rl_hbeta`: host-corrected L5100, pivot 1e44; a 1.458 (+0.038/-0.038), b 0.41 (+0.07/-0.07); scatter 0.32;
  range 42.87 to 45.40; N = 80. Field `radius_luminosity_hbeta` accepts it.
- `shen24_rl_mgii`: L3000, pivot 1e45; a 2.086 (+0.030/-0.031, sd 0.031), b 0.31 (+0.06/-0.06); scatter 0.32; range
  43.58 to 46.28; N = 124. No settings field; use it as an argument.
- `shen24_rl_civ`: L1350, pivot 1e45; a 1.840 (+0.075/-0.073, sd 0.075), b 0.32 (+0.11/-0.11); scatter 0.51; range
  44.22 to 46.95; N = 89. No settings field; use it as an argument.

The six sets of Shen et al. 2024 that the record file lists are all shipped.

## Bolometric corrections

The defaults are a choice of the library, not a judgment about the papers. The coefficients of a set are treated as
independent. The source of each set below was read again and equals the planner record.

- `heckman04_oiii` (Heckman et al. 2004, Section 2.3.2): `L_bol = 3500 L([O III] 5007)` for the observed line
  luminosity, not corrected for extinction; type 1 AGN. The paper prints a variance of 0.38 dex; `scatter` is 0.38. The
  factor has no printed standard deviation (exact).
- `netzer19_5100`, `netzer19_1400`, `netzer19_xray`, `netzer19_hbeta` (Netzer 2019, Eq. 3, Table 1): lines of the form
  `c (L / 1e42 erg/s)^d` through accretion disc models with a mean inclination, fitted by eye for a spin of 0.7; they are
  not fits to observed objects, and the paper gives no uncertainty. (c, d) = (40, -0.2), (7, -0.1), (7, 0.3), (4580, 0.18).
- `duras20_kx_lbol_type1`, `duras20_kx_lbol_type2`, `duras20_kx_lbol_general` (Duras et al. 2020, Table 1, Eq. 2):
  `K_X(L_bol) = a (1 + (log10(L_bol / L_sun) / b)^c)`, with (a, b, c) and spread (dex): type 1 12.76 (0.13), 12.15 (0.01),
  18.78 (0.14), 0.26; type 2 10.85 (0.08), 11.90 (0.01), 19.93 (0.29), 0.27; general 10.96 (0.06), 11.93 (0.01), 17.79
  (0.10), 0.27. The fit covers about 7 decades of luminosity.
- `duras20_kx_lx_general` (Table 1, Eq. 3): the same form with `L_X` the 2-10 keV luminosity: 15.33 (0.06), 11.48 (0.01),
  16.20 (0.16), spread 0.37.

- `shen11_bc_dr7` (Shen et al. 2011, Section 4): constant corrections of the SDSS DR7 quasar catalogue, 9.26 (5100 A),
  5.15 (3000 A) and 3.81 (1350 A), for `lambda L_lambda`. The paper gives no uncertainty (exact).
- `duras20_ko_lbol` (Duras et al. 2020, Table 2): `K_O = L_bol / L(4400 A)`, `k = 5.13 (0.10)`, spread 0.26 dex; B band,
  type 1 AGN of the paper.
- `just07_alphaox_luv` (Just et al. 2007, Eq. 3): `alpha_ox = 2.705 (0.212) - 0.140 (0.007) log L_2500`, `L_2500` in erg/s/Hz;
  372 radio-quiet quasars (H0 = 70, Omega_M = 0.3). `scatter` is 0: the paper prints a dispersion (0.10) for the 51
  luminous non-BAL quasars only.
- `lusso16_odr_g19`, `lusso16_odr_g16` (Lusso & Risaliti 2016, Table 4, ODR): `log L_2keV = beta + gamma log L_2500`,
  luminosities in erg/s/Hz, SDSS quasars with X-ray detections. g19 (1.9 <= Gamma_X <= 2.8, 743 quasars): gamma 0.667
  (0.013), beta 6.246 (0.378), dispersion 0.24 dex. g16 (1.6 <= Gamma_X <= 2.8, 1298 quasars): gamma 0.634 (0.012),
  beta 7.332 (0.365), dispersion 0.30 dex. The papers print no covariance of slope and intercept.

## X-ray, radio and jet relations

- `asmus15_x_from_mir` (Asmus et al. 2015, Eq. 2): `log(L_X / 1e43) = -0.32 (0.03) + 0.95 (0.03) log(L_12um / 1e43)`;
  intrinsic 2-10 keV luminosity from the nuclear 12 micrometre `nu L_nu`, local AGN. `scatter` is 0: the record gives no
  number. It is not the inverse of the fit for the other direction.
- `merloni03_fundamental_plane` (Merloni et al. 2003, Eq. 5): `log L_R = 7.33 (4.07) + 0.60 (0.11) log L_X + 0.78 (0.11) log M`;
  `L_R` is `nu L_nu` of the core at 5 GHz, `L_X` the 2-10 keV luminosity (erg/s), `M` in solar masses; scatter 0.88 dex.
  The source prints two unequal errors for the intercept (+4.05, -4.07) and the mass slope (+0.11, -0.09): the larger is used.
- `gultekin19_mass_predictor` (Gultekin et al. 2019, Eq. 8): `log(M / 1e8) = 0.55 (0.22) + 1.09 (0.10) log(L_R / 1e38) - 0.59 (0.16) log(L_X / 1e40)`;
  the mass is the dependent variable. The paper prints `ln eps = -0.04`, the natural logarithm of the intrinsic scatter,
  so `scatter` is `exp(-0.04)` dex. The X slope has errors +0.16 and -0.15: the larger is used.
- `cavagnolo10_14` (Cavagnolo et al. 2010, Eq. 1): `log(P_cav / 1e42) = 1.91 (0.18) + 0.75 (0.14) log(P_1.4GHz / 1e40)`,
  scatter 0.78 dex; `nu P_nu` of the total source at 1.4 GHz; radio galaxies in giant ellipticals and clusters.
- `cavagnolo10_200_400` (Cavagnolo et al. 2010, Eq. 2): `1.54 (0.12) + 0.64 (0.09)`, same references, scatter 0.61 dex;
  `nu P_nu` at 200 to 400 MHz.

## Host galaxy scaling relations (kind `HostScaling`)

Form: `log10(M / Msun) = zero_point + log10(coefficient mass_unit_msun) + exponent log10(x / reference)`. The unit of
`reference` is the unit of x. The records give a sample and no numeric range, so both limits of each set are infinite;
the sample is named below. `scatter` is the intrinsic scatter in dex of the record. Where a source prints two sides of an
uncertainty, the standard deviation is the larger side. The papers print no covariance of the coefficients; see the note
at the top of this page. The default of each function is a choice of the library; change it with `set_named`.
The relation is a fit of M on x, so the library has no inverse function.

Kormendy & Ho 2013 (arXiv:1304.7762, arXiv copy): classical bulges and ellipticals, symmetric least squares, H0 = 70.5.
- `kh13_msigma` (log form of Eq. 3): x is the stellar velocity dispersion `sigma_e` in km/s; `-0.510 (0.049)`, `4.377 (0.290)`,
  reference 200 km/s, mass unit 1e9, scatter 0.29. The linear form (`0.309`, +0.037 / -0.033, slope 4.38) gives the same mass at the reference within 1 %.
- `kh13_mbulge` (Eq. 10): x is the bulge mass in Msun (from a K-band mass-to-light calibration of the paper); linear form,
  `A = 0.49` (+0.06 / -0.05, sd 0.06), `1.16 (0.08)`, reference 1e11, mass unit 1e9, scatter 0.29.
- `kh13_mlk` (Eq. 6): x is the K-band bulge luminosity in Lsun (K); `A = 0.542` (+0.069 / -0.061, sd 0.069), `1.21 (0.09)`,
  reference 1e11, mass unit 1e9, scatter 0.31.

McConnell & Ma 2013 (arXiv:1211.2816, Table 2, MPFITEXY, H0 = 70): `alpha + beta log(x / reference)`.
- `mm13_msigma_all` (72 galaxies): `8.32 (0.05)`, `5.64 (0.32)`, scatter 0.38; `mm13_msigma_early` (53): `8.39 (0.06)`, `5.20 (0.36)`, 0.34;
  `mm13_msigma_late` (19): `8.07 (0.21)`, `5.06 (1.16)`, 0.46. x is the velocity dispersion in km/s, reference 200 km/s.
- `mm13_ml_early` (44 early-type galaxies): x is the V-band luminosity in Lsun (V), `9.23 (0.10)`, `1.11 (0.13)`, scatter 0.49, reference 1e11.
- `mm13_mbulge_dyn` (35 galaxies with dynamical bulge masses): x is the dynamical bulge mass in Msun, `8.46 (0.08)`, `1.05 (0.11)`, scatter 0.34, reference 1e11.

Gultekin et al. 2009 (arXiv:0903.4897, maximum likelihood with intrinsic scatter, H0 = 70):
- `gultekin09_msigma_all` (Eq. 7, full sample, 49 galaxies and 18 upper limits): x is `sigma_e` in km/s, `8.12 (0.08)`, `4.24 (0.41)`, scatter 0.44, reference 200 km/s.
- `gultekin09_ml_v` (Eq. 8, early-type galaxies, no upper limits): x is the V-band bulge luminosity in Lsun (V), `8.95 (0.11)`, `1.11 (0.18)`, scatter 0.38, reference 1e11.

Greene, Strader & Ho 2020 (arXiv:1911.09678, Table 9; the fits of the late-type galaxies without limits are not shipped):
- `gsh20_msigma_all_lim` `7.87 (0.06)`, `4.55 (0.23)`, 0.55; `gsh20_msigma_early` `8.03 (0.06)`, `4.24 (0.25)`, 0.43;
  `gsh20_msigma_late_lim` `7.44 (0.12)`, `3.61 (0.50)`, 0.58; x is the velocity dispersion in km/s, reference 160 km/s.
- `gsh20_mstar_all_lim` `7.43 (0.09)`, `1.61 (0.12)`, 0.81; `gsh20_mstar_early` `7.89 (0.09)`, `1.33 (0.12)`, 0.65;
  `gsh20_mstar_late_lim` `6.70 (0.13)`, `1.61 (0.24)`, 0.65; x is the total stellar mass in Msun, reference 3e10 Msun.
  The names with `lim` include upper limits.

Reines & Volonteri 2015 (arXiv:1508.06274, Kelly 2007 linmix_err, H0 = 70; stellar masses from colour mass-to-light ratios, Chabrier IMF):
x is the total stellar mass of the galaxy (not the bulge mass), reference 1e11 Msun. `scatter` is the intrinsic number, not the rms number.
- `rv15_mbh_mstar_agn` (Eqs. 4 and 5, local broad-line AGN host galaxies): `7.45 (0.08)`, `1.05 (0.11)`, intrinsic scatter 0.24 (rms 0.55).
- `rv15_mbh_mstar_ellipticals` (Eqs. 4 and 6, ellipticals and classical bulges with dynamical masses): `8.95 (0.09)`, `1.40 (0.21)`, intrinsic scatter 0.47 (rms 0.60).

van den Bosch 2016 (arXiv:1606.01246, Eq. 2, H0 = 70):
- `vdbosch16_msigma`: x is `sigma_e` in km/s, a compiled sample with upper limits; `8.32 (0.04)`, `5.35 (0.23)`, scatter 0.49, reference 200 km/s.

## Module diagnostics

Kinds: `DemarcationHyperbola` (`y = a / (x + b) + c`, `b` has the sign of the records; the curve exists only on the left of the pole `x = -b`),
`DemarcationLine` (`y = slope x + intercept`), `DoubletDensity` (`ratio = a (b + n) / (c + n)`) and `OiiiTemperature`
(`T = a / (r - b) + c - d r + e r^2`, `r = log10(ratio)`). `y` is log10([O III] 5007 / H-beta) and `x` is log10 of [N II] 6584,
[S II] 6716+6731 or [O I] 6300 over H-alpha. For the curves the valid range of `x` is infinite (the records give none) and `scatter` is 0.

Kewley et al. 2001 (arXiv:astro-ph/0106324; PEGASE 2.0 continuous starburst grids, Z = 0.1 to 3.0 solar, q = 5e6 to 3e8 cm/s). The paper gives a
model error range of +/-0.1 dex about each line (Fig. 16); this is not a scatter and is not in the set:
- `k01_maxsb_nii` (Eq. 5): `a` 0.61, `b` -0.47, `c` 1.19. `k01_maxsb_sii` (Eq. 6): 0.72, -0.32, 1.30. `k01_maxsb_oi` (Eq. 7): 0.73, +0.59, 1.33.

Kauffmann et al. 2003 (arXiv:astro-ph/0304239; SDSS emission-line galaxies with S/N above 3 in the four lines):
- `ka03_sf_nii` (Eq. 1): `a` 0.61, `b` -0.05, `c` 1.3.

Schawinski et al. 2007 (arXiv:0709.3015; SDSS early-type galaxies): `schawinski07_nii` (Eq. 1): slope 1.05, intercept 0.45.

Kewley et al. 2006 (arXiv:astro-ph/0605681; SDSS DR4 galaxies): `ke06_seyfert_liner_sii` (Eq. 10): slope 1.89, intercept 0.76;
`ke06_seyfert_liner_oi` (Eq. 11): slope 1.18, intercept 1.30. The `x_asymptote` of the record of the [O I] line is the pole of `k01_maxsb_oi`; it is not a coefficient of the line.
The three-diagram scheme of this paper (Eqs. 1 to 5) is the form of `combined_class`; its numbers are the sets above.

Sanders et al. 2016 (arXiv:1509.03636, Eq. 6, Table 1; fit for an electron temperature of 10^4 K; at 7000 K the densities are 15 to 20 per cent lower at a fixed ratio):
- `sanders16_sii` (6716/6731): `a` 0.4315, `b` 2107, `c` 627.1, `ratio_min` 0.4375, `ratio_max` 1.4484.
- `sanders16_oii` (3729/3726): `a` 0.3771, `b` 2468, `c` 638.4, `ratio_min` 0.3839, `ratio_max` 1.4558. A ratio outside `(ratio_min, ratio_max)` does not measure a density.

Proxauf, Oettl & Kimeswenger 2014 (arXiv:1311.5041, Eq. 1): `proxauf14_oiii_temperature`: 5294, 0.848, 19047, 7769, 944; valid for results of 5000 to 24000 K
(the range is of the result, not of the ratio) and for densities up to a few 1e4 cm^-3. The form has a minimum at a large ratio and rises again after it.


## Ionised gas mass from a line luminosity (`LineGasMass`)

Form: `M = mass_msun C (L / luminosity_ref_erg_s) / (n / density_ref_cm3)`. The valid ranges are infinite and `scatter` is 0, because the records give none.
The sets are arguments of the settings fields `gas_mass_hbeta`, `gas_mass_halpha` and `gas_mass_oiii`; each is a calibration of one line and a choice of the library as default.

- Carniani et al. 2015 (arXiv:1506.03096): `carniani15_mass_hbeta` (Eq. 7; 1.7e9 Msun at 1e44 erg/s and 500 cm^-3) and `carniani15_mass_oiii` (Eq. 5; 0.8e8; valid for T = 1e4 K, all oxygen as O^2+). C = <n>^2 / <n^2>.
- Fiore et al. 2017 (arXiv:1702.04507): `fiore17_mass_hbeta` (Eq. B.4; 7.8e8 at 1e44 erg/s and 1e3 cm^-3) and `fiore17_mass_oiii` (Eq. B.3; 4.0e7). T = 1e4 K. The paper prints the oxygen term as 10^[O/H]; the library uses `log_oxygen_to_solar` for it.
- Nesvadba et al. 2017 (arXiv:1610.02057): `nesvadba17_mass_hbeta` (Eq. 2; 9.5e8 at 1e43 erg/s and 100 cm^-3) and `nesvadba17_mass_halpha` (Eq. 1; 3.3e8). The numeric form has no C (the same as C = 1). The paper treats the H-beta mass as a lower limit.
- Cano-Diaz et al. 2012 (arXiv:1112.3071): `canodiaz12_mass_oiii` (Eq. B.5; 5.33e7 at 1e44 erg/s and 1e3 cm^-3; the main text prints 5.3e7).

The maximum velocity (`fiore17_vmax`) and the rates (`fiore17_rate`, `carniani15_rate_thin`) are settings, not sets.

## Bolometric quasar luminosity function (`BolometricLf`)

Form: a double power law per dex with `log L* = (log L*)_0 + kL1 xi + kL2 xi^2 + kL3 xi^3`, `xi = log10((1+z)/(1+z_ref))`, `gamma_1 = (g1)_0 10^(kg1 xi)`, `gamma_2 = 2 (g2)_0 / (10^(kg2_1 xi) + 10^(kg2_2 xi))` and a constant `phi*`.
`scatter` is 0 and the valid ranges are infinite, because the record gives none.

- Hopkins, Richards & Hernquist 2007 (arXiv:astro-ph/0605678): `hopkins2007_full_fit_parameters`, the column "Full" of Table 3 (chi^2/nu = 1007/508). Sample: the compilation of the paper. `reference_redshift` is 2 and `luminosity_unit_erg_s` is 3.9e33 (the solar luminosity of the paper). The paper also lists a pure luminosity evolution fit (column "PLE"); the library ships no set from it. The default is a choice of the library; change it with `bolometric_lf`.

## X-ray luminosity function (`LddeLf`)

Form: luminosity-dependent density evolution (Eq. 14 to 19 of the paper); luminosities are log10 of erg/s; the density is for h70. The set is the Compton-thin 2-10 keV column. `scatter` is 0 and the valid ranges are infinite.

- Ueda, Akiyama, Hasinger, Miyaji & Watson 2014 (arXiv:1402.1836): `ueda2014_parameters` (Table 4, 2-10 keV row, and its note). `density` is 2.91e-6 (sd 0.07e-6) per Mpc^3 for h70. The paper fixed `p2` = -1.5, `p3` = -6.2, `redshift_2` = 3.0, `log_luminosity_p` = `log_luminosity_a2` = 44 and `alpha_2` = -0.1: their standard deviation is 0. The bolometric column of the same table is not shipped.

## IRAC wedge (`IracWedge`)

- Donley et al. 2012 (arXiv:1201.3899): `donley2012_irac_wedge` (Eq. 1 and 2): `x_min` 0.08, `y_min` 0.15, `slope` 1.21, `offset_lower` -0.27, `offset_upper` 0.27, each exact. `x = log10(f5.8/f3.6)`, `y = log10(f8.0/f4.5)`.

## Java

In Java a function with a calibration set takes the key of the set as its first argument (a `String`). See `java/README.md`.

## Excel

A function with a calibration set takes the key of the set (text) as its first argument, for example `=RMAGN_VIRIAL_LOG_MASS_MSUN("vp06_hbeta_fwhm_l5100", 4000, 1E44)`. An unknown key gives `#VALUE!`. See `excel-xll/README.md`.

## Perl

Perl functions with a `set_key` take the keys of the sets on this page; `Settings->set_named($slot, $key)` takes a set
for a slot of the settings. See `perl/README.md`.

## C#

C#: a calibration set is a `setKey` argument of the method, with the same keys as Python; see `csharp/README.md`.

## Excel (Office.js)

In Excel, a function that takes a set gives the name of the set as text, for example `RICEMATH.AGN.BOLOMETRIC_LUMINOSITY_POWER_LAW_ERG_S("netzer19_5100", 1e44)`. See `excel/README.md`.

## COBOL

The calibration sets are the same in COBOL: give the key in `RM-TEXT-SET-KEY` and its length in `RM-SET-KEY-LEN`. An unknown key gives the status `RM-AGN-CONFIG-UNKNOWN-SET`. See `cobol/README.md`.

## MATLAB and GNU Octave

A function that uses a calibration set takes the key of the set as its first argument, as in the other languages. See `matlab/README.md`.

## Go

The calibration sets are the same in Go: choose one with `Settings.SetNamed(field, setKey)`, or look it up with `ConstantCorrectionByKey`, `PowerLawCorrectionByKey`, `DemarcationByKey` or `RelationByKey`. See `go/README.md`.

## Ada

The calibration sets are in the package `Ricemath_Agn.Tables`. Select a set with `Ricemath_Agn.Settings.Set_Named (S, Field, Set_Key)`. An unknown key gives the error kind `Unknown_Set`. The sets of the fields `thin_disc_rate`, `thin_disc_dimensionless_rate`, `xray_mir`, `bolometric_lf`, `xray_lf`, `irac_wedge`, `gas_mass_hbeta`, `gas_mass_halpha`, `gas_mass_oiii`, `fundamental_plane_radio`, `fundamental_plane_mass`, `cavity_power_radio` and the `scaling_*` fields and the sets `virial_hbeta`, `virial_mgii`, `virial_civ`, `virial_halpha` and `radius_luminosity_hbeta` are used by the Ada functions of the same names as in Rust. `Ricemath_Agn.Virial.Named_Virial_Set` and `Named_Radius_Set` give any shipped virial or radius-luminosity set by key, to pass to `Virial_Log_Mass_Msun` or `Radius_Luminosity_Log_Radius_Light_Days`. `Host_Log_Mass_Msun`, `Log_Cavity_Power_Erg_S`, `Bolometric_Luminosity_Constant_Erg_S`, `Bolometric_Luminosity_Power_Law_Erg_S` and `Ricemath_Agn.Diagnostics.Shipped_Curve` take the key of a set or curve as a text. See `ada/README.md`.
