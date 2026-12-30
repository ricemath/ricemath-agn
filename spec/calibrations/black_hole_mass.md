# Planner records: black hole mass

The rules for this file are in `spec/calibrations/README.md`. A record gives what the planner read.
It is not yet a value of the library: a task reads the source again before it uses a record.

### virial_product_definition
- quantity: virial product and black hole mass from a reverberation or single-epoch radius and line width
- form: VP = c * tau * dV^2 / G ; M_BH = f * VP ; R_BLR = c * tau (tau = rest-frame time lag, dV = line width, f = virial factor)
- constants: none fitted (c and G*M_sun are physical constants)
- units: in solar-mass form: G in M_sun, light-days and km/s, i.e. VP[M_sun] = (c * 1 day) * (tau/day) * (dV)^2 / (G M_sun) with all lengths and speeds in one unit system
- scatter: none given
- valid: virialised broad-line region (assumption)
- source: Newtonian gravity
- locator: -
- planner_read: derived (no source text; from the definition)
- notes: circular orbit: v^2 = G M / R, so M = R v^2 / G. The geometry and orientation of the broad-line region are put into f. dV is either line dispersion or FWHM and f must match that choice.

### vp06_hbeta_fwhm_l5100
- quantity: M_BH from H-beta FWHM and 5100 A luminosity
- form: log(M/M_sun) = log[(FWHM(Hbeta)/1000)^2 * (lambda L_lambda(5100)/1e44)^0.50] + zp
- constants: zp=6.91 (sd 0.02); L exponent=0.50; width exponent=2
- units: widths in km/s; continuum luminosity lambda*L_lambda or line luminosity in erg/s; M in M_sun
- scatter: 0.43 dex (sample standard deviation)
- valid: reverberation-mapped AGN sample of the paper
- source: Vestergaard & Peterson 2006, arXiv:astro-ph/0601303
- locator: Eq. (5)
- planner_read: text
- notes: Cosmology of the fit: H0=70, Omega_L=0.7, Omega_m=0.3 (Paper I used H0=75). The scatter is the sample standard deviation of the weighted-average zero point; the +/- on the zero point is its standard error.

### vp06_hbeta_fwhm_lhbeta
- quantity: M_BH from H-beta FWHM and H-beta line luminosity
- form: log(M/M_sun) = log[(FWHM(Hbeta)/1000)^2 * (L(Hbeta)/1e42)^0.63] + zp
- constants: zp=6.67 (sd 0.03); L exponent=0.63; width exponent=2
- units: widths in km/s; continuum luminosity lambda*L_lambda or line luminosity in erg/s; M in M_sun
- scatter: 0.43 dex (sample standard deviation)
- valid: reverberation-mapped AGN sample of the paper
- source: Vestergaard & Peterson 2006, arXiv:astro-ph/0601303
- locator: Eq. (6)
- planner_read: text
- notes: Cosmology of the fit: H0=70, Omega_L=0.7, Omega_m=0.3 (Paper I used H0=75). The scatter is the sample standard deviation of the weighted-average zero point; the +/- on the zero point is its standard error. L(Hbeta) is the line luminosity.

### vp06_civ_fwhm_l1350
- quantity: M_BH from C IV FWHM and 1350 A luminosity
- form: log(M/M_sun) = log[(FWHM(CIV)/1000)^2 * (lambda L_lambda(1350)/1e44)^0.53] + zp
- constants: zp=6.66 (sd 0.01); L exponent=0.53; width exponent=2
- units: widths in km/s; continuum luminosity lambda*L_lambda or line luminosity in erg/s; M in M_sun
- scatter: 0.36 dex (sample standard deviation)
- valid: reverberation-mapped AGN sample of the paper
- source: Vestergaard & Peterson 2006, arXiv:astro-ph/0601303
- locator: Eq. (7)
- planner_read: text
- notes: Cosmology of the fit: H0=70, Omega_L=0.7, Omega_m=0.3 (Paper I used H0=75). The scatter is the sample standard deviation of the weighted-average zero point; the +/- on the zero point is its standard error.

### vp06_civ_sigma_l1350
- quantity: M_BH from C IV line dispersion and 1350 A luminosity
- form: log(M/M_sun) = log[(sigma_l(CIV)/1000)^2 * (lambda L_lambda(1350)/1e44)^0.53] + zp
- constants: zp=6.73 (sd 0.01); L exponent=0.53; width exponent=2
- units: widths in km/s; continuum luminosity lambda*L_lambda or line luminosity in erg/s; M in M_sun
- scatter: 0.33 dex (sample standard deviation)
- valid: reverberation-mapped AGN sample of the paper
- source: Vestergaard & Peterson 2006, arXiv:astro-ph/0601303
- locator: Eq. (8)
- planner_read: text
- notes: Cosmology of the fit: H0=70, Omega_L=0.7, Omega_m=0.3 (Paper I used H0=75). The scatter is the sample standard deviation of the weighted-average zero point; the +/- on the zero point is its standard error. Width is the line dispersion sigma_l, not FWHM.

### vo09_mgii_fwhm_l1350
- quantity: M_BH from Mg II FWHM and 1350 A luminosity
- form: M/M_sun = 10^zp * (FWHM(MgII)/1000)^2 * (lambda L_lambda(1350)/1e44)^0.5
- constants: zp=6.72; L exponent=0.5; width exponent=2
- units: FWHM in km/s; lambda L_lambda at 1350 A in erg/s; M in M_sun
- scatter: 0.55 dex: 1 sigma scatter in the absolute zero points (includes the factor ~2.9 uncertainty of the reverberation masses)
- valid: not stated as a range; calibrated on SDSS DR3 quasars and reverberation anchors
- source: Vestergaard & Osmer 2009, arXiv:0904.3348
- locator: Eq. 1
- planner_read: text
- notes: No error on zp is printed. The 3000 A form is the one usually quoted (Shen et al. 2011 rewrite it as a=0.860, b=0.50).

### vo09_mgii_fwhm_l2100
- quantity: M_BH from Mg II FWHM and 2100 A luminosity
- form: M/M_sun = 10^zp * (FWHM(MgII)/1000)^2 * (lambda L_lambda(2100)/1e44)^0.5
- constants: zp=6.79; L exponent=0.5; width exponent=2
- units: FWHM in km/s; lambda L_lambda at 2100 A in erg/s; M in M_sun
- scatter: 0.55 dex: 1 sigma scatter in the absolute zero points (includes the factor ~2.9 uncertainty of the reverberation masses)
- valid: not stated as a range; calibrated on SDSS DR3 quasars and reverberation anchors
- source: Vestergaard & Osmer 2009, arXiv:0904.3348
- locator: Eq. 1
- planner_read: text
- notes: No error on zp is printed. The 3000 A form is the one usually quoted (Shen et al. 2011 rewrite it as a=0.860, b=0.50).

### vo09_mgii_fwhm_l3000
- quantity: M_BH from Mg II FWHM and 3000 A luminosity
- form: M/M_sun = 10^zp * (FWHM(MgII)/1000)^2 * (lambda L_lambda(3000)/1e44)^0.5
- constants: zp=6.86; L exponent=0.5; width exponent=2
- units: FWHM in km/s; lambda L_lambda at 3000 A in erg/s; M in M_sun
- scatter: 0.55 dex: 1 sigma scatter in the absolute zero points (includes the factor ~2.9 uncertainty of the reverberation masses)
- valid: not stated as a range; calibrated on SDSS DR3 quasars and reverberation anchors
- source: Vestergaard & Osmer 2009, arXiv:0904.3348
- locator: Eq. 1
- planner_read: text
- notes: No error on zp is printed. The 3000 A form is the one usually quoted (Shen et al. 2011 rewrite it as a=0.860, b=0.50).

### vo09_mgii_fwhm_l5100
- quantity: M_BH from Mg II FWHM and 5100 A luminosity
- form: M/M_sun = 10^zp * (FWHM(MgII)/1000)^2 * (lambda L_lambda(5100)/1e44)^0.5
- constants: zp=6.96; L exponent=0.5; width exponent=2
- units: FWHM in km/s; lambda L_lambda at 5100 A in erg/s; M in M_sun
- scatter: 0.55 dex: 1 sigma scatter in the absolute zero points (includes the factor ~2.9 uncertainty of the reverberation masses)
- valid: not stated as a range; calibrated on SDSS DR3 quasars and reverberation anchors
- source: Vestergaard & Osmer 2009, arXiv:0904.3348
- locator: Eq. 1
- planner_read: text
- notes: No error on zp is printed. The 3000 A form is the one usually quoted (Shen et al. 2011 rewrite it as a=0.860, b=0.50).

### md04_mgii_fwhm_l3000
- quantity: M_BH from Mg II FWHM and 3000 A luminosity
- form: M/M_sun = 3.2 * (lambda L_lambda(3000)/1e37 W)^0.62 * (FWHM(MgII)/(km/s))^2
- constants: K=3.2; L exponent=0.62; width exponent=2
- units: FWHM in km/s (not 1000 km/s); luminosity in units of 1e37 W = 1e44 erg/s; M in M_sun
- scatter: none given for this equation
- valid: z and luminosity range of the calibration sample, see paper
- source: McLure & Dunlop 2004, arXiv:astro-ph/0310267
- locator: Eq. A6
- planner_read: text
- notes: Cosmology H0=70, Omega_m=0.3, Omega_L=0.7. No errors on K or the exponents in this equation. Shen 2011 writes the same as a=0.505, b=0.62 in the log form with FWHM in km/s.

### md04_hbeta_fwhm_l5100
- quantity: M_BH from H-beta FWHM and 5100 A luminosity
- form: M/M_sun = 4.7 * (lambda L_lambda(5100)/1e37 W)^0.61 * (FWHM(Hbeta)/(km/s))^2
- constants: K=4.7; L exponent=0.61; width exponent=2
- units: FWHM in km/s; luminosity in units of 1e37 W = 1e44 erg/s; M in M_sun
- scatter: none given for this equation
- valid: see paper
- source: McLure & Dunlop 2004, arXiv:astro-ph/0310267
- locator: Eq. A7
- planner_read: text
- notes: Stated to be unchanged from McLure & Jarvis (2002). Cosmology H0=70. Shen 2011: a=0.672, b=0.61.

### md04_rl_hbeta_l5100
- quantity: H-beta BLR radius from 5100 A luminosity
- form: R_BLR = 26.4 * (lambda L_lambda(5100)/1e37 W)^0.61
- constants: K=26.4 (sd 4.4); alpha=0.61 (sd 0.10)
- units: R in light-days; L in 1e37 W (= 1e44 erg/s)
- scatter: none given
- valid: 34 reverberation-mapped AGN, 1e34 to 1e37 W
- source: McLure & Dunlop 2004, arXiv:astro-ph/0310267
- locator: Eq. A3
- planner_read: text
- notes: H0=70.

### md04_rl_mgii_l3000
- quantity: BLR radius (H-beta lags) from 3000 A luminosity, used for Mg II
- form: R_BLR = K * (lambda L_lambda(3000)/1e37 W)^0.62 (values in constants)
- constants: K=18.5 (sd 6.6); alpha=0.62 (sd 0.14)
- units: R in light-days; L in 1e37 W (= 1e44 erg/s)
- scatter: none given
- valid: 34 reverberation-mapped AGN
- source: McLure & Dunlop 2004, arXiv:astro-ph/0310267
- locator: Eq. A4
- planner_read: text
- notes: H0=70. The equation just before it in the paper (A2) is the earlier, flatter McLure & Jarvis (2002) fit with exponent 0.47.

### gh05_lhalpha_l5100
- quantity: H-alpha line luminosity from 5100 A continuum luminosity
- form: L_Halpha = 5.25e42 * (L_5100/1e44)^1.157 erg/s
- constants: K=5.25e42 (sd 0.02e42); exponent=1.157 (sd 0.005)
- units: L_5100 = lambda L_lambda in erg/s
- scatter: rms ~0.2 dex
- valid: the paper AGN sample
- source: Greene & Ho 2005, arXiv:astro-ph/0508335
- locator: Eq. 1
- planner_read: text
- notes: Cosmology H0=71, Omega_m=0.27, Omega_L=0.75 (as printed).

### gh05_lhbeta_l5100
- quantity: H-beta line luminosity from 5100 A continuum luminosity
- form: L_Hbeta = 1.425e42 * (L_5100/1e44)^1.133 erg/s
- constants: K=1.425e42 (sd 0.007e42); exponent=1.133 (sd 0.005)
- units: L_5100 = lambda L_lambda in erg/s
- scatter: rms ~0.2 dex
- valid: the paper AGN sample
- source: Greene & Ho 2005, arXiv:astro-ph/0508335
- locator: Eq. 2
- planner_read: text
- notes: Cosmology H0=71, Omega_m=0.27, Omega_L=0.75 (as printed).

### gh05_fwhm_hbeta_halpha
- quantity: H-beta FWHM from H-alpha FWHM
- form: FWHM_Hbeta = 1.07e3 * (FWHM_Halpha/1e3 km/s)^1.03 km/s
- constants: K=1.07e3 (sd 0.07e3); exponent=1.03 (sd 0.03)
- units: km/s
- scatter: rms ~0.1 dex
- valid: the paper sample without radio-loud selection, see Section 4
- source: Greene & Ho 2005, arXiv:astro-ph/0508335
- locator: Eq. 3
- planner_read: text
- notes: Cosmology H0=71, Omega_m=0.27, Omega_L=0.75 (as printed).

### gh05_rl_hbeta_l5100
- quantity: BLR radius from 5100 A luminosity as used by Greene & Ho (refit of Bentz et al. data)
- form: R_BLR = 30.2 * (L_5100/1e44)^0.64 lt-days
- constants: K=30.2 (sd 1.4); exponent=0.64 (sd 0.02)
- units: lt-days; L_5100 = lambda L_lambda in erg/s
- scatter: none given
- valid: reverberation-mapped AGN
- source: Greene & Ho 2005, arXiv:astro-ph/0508335
- locator: Eq. 4
- planner_read: text
- notes: Cosmology H0=71, Omega_m=0.27, Omega_L=0.75 (as printed). Ordinary least squares with errors in both variables.

### gh05_hbeta_fwhm_l5100
- quantity: M_BH from H-beta FWHM and L5100
- form: M/M_sun = 4.4e6 * (L_5100/1e44)^0.64 * (FWHM_Hbeta/1e3)^2
- constants: K=4.4e6 (sd 0.2e6); L exponent=0.64 (sd 0.02); width exponent=2
- units: FWHM in km/s; L in erg/s; M in M_sun
- scatter: none given
- valid: see paper
- source: Greene & Ho 2005, arXiv:astro-ph/0508335
- locator: Eq. 5
- planner_read: text
- notes: Cosmology H0=71, Omega_m=0.27, Omega_L=0.75 (as printed). Virial factor assumed f=0.75 (v = sqrt(3)/2 * FWHM).

### gh05_halpha_fwhm_lhalpha
- quantity: M_BH from H-alpha FWHM and H-alpha luminosity
- form: M/M_sun = 2.0e6 * (L_Halpha/1e42)^0.55 * (FWHM_Halpha/1e3)^2.06
- constants: K=2.0e6 (sd +0.4e6/-0.3e6); L exponent=0.55 (sd 0.02); width exponent=2.06 (sd 0.06)
- units: FWHM in km/s; L_Halpha line luminosity in erg/s; M in M_sun
- scatter: none given
- valid: see paper
- source: Greene & Ho 2005, arXiv:astro-ph/0508335
- locator: Eq. 6
- planner_read: text
- notes: Cosmology H0=71, Omega_m=0.27, Omega_L=0.75 (as printed). f=0.75 (v = sqrt(3)/2 FWHM).

### gh05_hbeta_fwhm_lhbeta
- quantity: M_BH from H-beta FWHM and H-beta luminosity
- form: M/M_sun = 3.6e6 * (L_Hbeta/1e42)^0.56 * (FWHM_Hbeta/1e3)^2
- constants: K=3.6e6 (sd 0.2e6); L exponent=0.56 (sd 0.02); width exponent=2
- units: FWHM km/s; L erg/s; M in M_sun
- scatter: none given
- valid: see paper
- source: Greene & Ho 2005, arXiv:astro-ph/0508335
- locator: Eq. 7
- planner_read: text
- notes: Cosmology H0=71, Omega_m=0.27, Omega_L=0.75 (as printed). f=0.75.

### gh05_rl_kaspi05_quoted
- quantity: Kaspi et al. 2005 H-beta R-L relation as quoted by Greene & Ho
- form: R_BLR = 20.0 * (L_5100/1e44)^0.67 lt-days
- constants: K=20.0 (sd +2.8/-2.4); exponent=0.67 (sd 0.07)
- units: lt-days; erg/s
- scatter: none given
- valid: H-beta lags only
- source: Greene & Ho 2005, arXiv:astro-ph/0508335
- locator: Eq. 8
- planner_read: text
- notes: Cosmology H0=71, Omega_m=0.27, Omega_L=0.75 (as printed). A secondary quotation; the primary Kaspi 2005 fits are separate blocks.

### gh05_halpha_kaspi_variant
- quantity: M_BH from H-alpha with the Kaspi 2005 H-beta R-L slope
- form: M/M_sun = 1.3e6 * (L_Halpha/1e42)^0.57 * (FWHM_Halpha/1e3)^2.06
- constants: K=1.3e6 (sd 0.3e6); L exponent=0.57 (sd 0.06); width exponent=2.06 (sd 0.06)
- units: FWHM km/s; L erg/s; M in M_sun
- scatter: none given
- valid: see paper
- source: Greene & Ho 2005, arXiv:astro-ph/0508335
- locator: Eq. 9
- planner_read: text
- notes: Cosmology H0=71, Omega_m=0.27, Omega_L=0.75 (as printed). Alternative to Eq. 6.

### gh05_hbeta_kaspi_variant
- quantity: M_BH from H-beta luminosity with the Kaspi 2005 R-L slope
- form: M/M_sun = 2.4e6 * (L_Hbeta/1e42)^0.59 * (FWHM_Hbeta/1e3)^2
- constants: K=2.4e6 (sd 0.3e6); L exponent=0.59 (sd 0.06); width exponent=2
- units: FWHM km/s; L erg/s; M in M_sun
- scatter: none given
- valid: see paper
- source: Greene & Ho 2005, arXiv:astro-ph/0508335
- locator: Eq. 10
- planner_read: text
- notes: Cosmology H0=71, Omega_m=0.27, Omega_L=0.75 (as printed). Alternative to Eq. 7.

### shen11_md04_hbeta
- quantity: M_BH (H-beta, L5100), MD04 calibration in Shen et al. form
- form: log(M/M_sun) = a + b*log(lambda L_lambda/1e44 erg/s) + 2*log(FWHM/(km/s))
- constants: a=0.672; b=0.61; width coefficient=2
- units: FWHM km/s; lambda L_lambda erg/s; M in M_sun
- scatter: about 0.4 dex or more for virial estimates (general statement, not per calibration)
- valid: SDSS DR7 quasars; calibrations as cited
- source: Shen et al. 2011, arXiv:1006.5178
- locator: Eq. 3
- planner_read: text
- notes: No errors on a, b. Cosmology h=0.7, Omega_0=0.3, Omega_L=0.7. Each calibration needs the FWHM measurement recipe of its source.

### shen11_md04_mgii
- quantity: M_BH (Mg II, L3000), MD04 calibration in Shen et al. form
- form: log(M/M_sun) = a + b*log(lambda L_lambda/1e44 erg/s) + 2*log(FWHM/(km/s))
- constants: a=0.505; b=0.62; width coefficient=2
- units: FWHM km/s; lambda L_lambda erg/s; M in M_sun
- scatter: about 0.4 dex or more for virial estimates (general statement, not per calibration)
- valid: SDSS DR7 quasars; calibrations as cited
- source: Shen et al. 2011, arXiv:1006.5178
- locator: Eq. 4
- planner_read: text
- notes: No errors on a, b. Cosmology h=0.7, Omega_0=0.3, Omega_L=0.7. Each calibration needs the FWHM measurement recipe of its source.

### shen11_vp06_hbeta
- quantity: M_BH (H-beta, L5100), VP06 calibration in Shen et al. form
- form: log(M/M_sun) = a + b*log(lambda L_lambda/1e44 erg/s) + 2*log(FWHM/(km/s))
- constants: a=0.910; b=0.50; width coefficient=2
- units: FWHM km/s; lambda L_lambda erg/s; M in M_sun
- scatter: about 0.4 dex or more for virial estimates (general statement, not per calibration)
- valid: SDSS DR7 quasars; calibrations as cited
- source: Shen et al. 2011, arXiv:1006.5178
- locator: Eq. 5
- planner_read: text
- notes: No errors on a, b. Cosmology h=0.7, Omega_0=0.3, Omega_L=0.7. Each calibration needs the FWHM measurement recipe of its source. The paper adopts VP06 for H-beta and C IV and this S10 fit for Mg II as fiducial.

### shen11_vp06_civ
- quantity: M_BH (C IV, L1350), VP06 calibration in Shen et al. form
- form: log(M/M_sun) = a + b*log(lambda L_lambda/1e44 erg/s) + 2*log(FWHM/(km/s))
- constants: a=0.660; b=0.53; width coefficient=2
- units: FWHM km/s; lambda L_lambda erg/s; M in M_sun
- scatter: about 0.4 dex or more for virial estimates (general statement, not per calibration)
- valid: SDSS DR7 quasars; calibrations as cited
- source: Shen et al. 2011, arXiv:1006.5178
- locator: Eq. 6
- planner_read: text
- notes: No errors on a, b. Cosmology h=0.7, Omega_0=0.3, Omega_L=0.7. Each calibration needs the FWHM measurement recipe of its source. The paper adopts VP06 for H-beta and C IV and this S10 fit for Mg II as fiducial.

### shen11_vo09_mgii
- quantity: M_BH (Mg II, L3000), VO09 calibration in Shen et al. form
- form: log(M/M_sun) = a + b*log(lambda L_lambda/1e44 erg/s) + 2*log(FWHM/(km/s))
- constants: a=0.860; b=0.50; width coefficient=2
- units: FWHM km/s; lambda L_lambda erg/s; M in M_sun
- scatter: about 0.4 dex or more for virial estimates (general statement, not per calibration)
- valid: SDSS DR7 quasars; calibrations as cited
- source: Shen et al. 2011, arXiv:1006.5178
- locator: Eq. 7
- planner_read: text
- notes: No errors on a, b. Cosmology h=0.7, Omega_0=0.3, Omega_L=0.7. Each calibration needs the FWHM measurement recipe of its source.

### shen11_mgii
- quantity: M_BH (Mg II, L3000), S10 (this paper) calibration in Shen et al. form
- form: log(M/M_sun) = a + b*log(lambda L_lambda/1e44 erg/s) + 2*log(FWHM/(km/s))
- constants: a=0.740; b=0.62; width coefficient=2
- units: FWHM km/s; lambda L_lambda erg/s; M in M_sun
- scatter: about 0.4 dex or more for virial estimates (general statement, not per calibration)
- valid: SDSS DR7 quasars; calibrations as cited
- source: Shen et al. 2011, arXiv:1006.5178
- locator: Eq. 8
- planner_read: text
- notes: No errors on a, b. Cosmology h=0.7, Omega_0=0.3, Omega_L=0.7. Each calibration needs the FWHM measurement recipe of its source. The paper adopts VP06 for H-beta and C IV and this S10 fit for Mg II as fiducial.

### shen11_eq10_halpha
- quantity: M_BH from H-alpha FWHM and H-alpha line luminosity
- form: log(M/M_sun) = 0.379 + 0.43*log(L_Halpha/1e42 erg/s) + 2.1*log(FWHM_Halpha/(km/s))
- constants: a=0.379; b=0.43; width coefficient=2.1
- units: FWHM km/s; total H-alpha line luminosity erg/s; M in M_sun
- scatter: mean offset ~0.08 dex, dispersion ~0.18 dex relative to VP06 H-beta masses
- valid: SDSS quasars
- source: Shen et al. 2011, arXiv:1006.5178
- locator: Eq. 10
- planner_read: text
- notes: No errors are printed on the three constants.

### shen11_fwhm_hbeta_halpha
- quantity: H-beta FWHM from H-alpha FWHM
- form: log(FWHM_Hbeta/(km/s)) = -0.11 + 1.05*log(FWHM_Halpha/(km/s))
- constants: intercept=-0.11 (sd 0.03); slope=1.05 (sd 0.01)
- units: km/s
- scatter: none given
- valid: ~2400 SDSS quasars with FWHM errors < 500 km/s
- source: Shen et al. 2011, arXiv:1006.5178
- locator: Eq. 9
- planner_read: text
- notes: BCES bisector.

### shen11_bolometric_corrections
- quantity: bolometric corrections from monochromatic luminosity
- form: L_bol = BC * lambda L_lambda
- constants: BC_5100=9.26; BC_3000=5.15; BC_1350=3.81
- units: dimensionless; erg/s
- scatter: none given
- valid: average corrections only
- source: Shen et al. 2011, arXiv:1006.5178
- locator: Section (catalog column description, bolometric luminosity)
- planner_read: text
- notes: From the Richards et al. 2006 composite SED.

### sl12_halpha_l5100
- quantity: M_BH from Halpha FWHM and L_5100
- form: log(M/M_sun) = a + b*log(L/1e44 erg/s) + c*log(FWHM/(km/s))
- constants: a=1.390; b=0.555; c=1.873; offset to fiducial=0.01 dex
- units: L = L_5100 in erg/s (continuum: lambda L_lambda); FWHM km/s; M in M_sun
- scatter: 0.12 dex (scatter of residuals against VP06 H-beta masses)
- valid: L5100 > 1e45.4 erg/s, 60 quasars, z = 1.5 to 2.2
- source: Shen & Liu 2012, arXiv:1203.0601
- locator: Table 5, "This work"
- planner_read: text
- notes: Fiducial mass is VP06 H-beta + L5100 (0.91, 0.5, 2). No coefficient errors printed. Bayesian regression of Kelly (2007). Cosmology H0=70, Omega_L=0.7.

### sl12_halpha_lhalpha
- quantity: M_BH from Halpha FWHM and L_Halpha
- form: log(M/M_sun) = a + b*log(L/1e44 erg/s) + c*log(FWHM/(km/s))
- constants: a=2.216; b=0.564; c=1.821; offset to fiducial=0.008 dex
- units: L = L_Halpha in erg/s (continuum: lambda L_lambda); FWHM km/s; M in M_sun
- scatter: 0.15 dex (scatter of residuals against VP06 H-beta masses)
- valid: L5100 > 1e45.4 erg/s, 60 quasars, z = 1.5 to 2.2
- source: Shen & Liu 2012, arXiv:1203.0601
- locator: Table 5, "This work"
- planner_read: text
- notes: Fiducial mass is VP06 H-beta + L5100 (0.91, 0.5, 2). No coefficient errors printed. Bayesian regression of Kelly (2007). Cosmology H0=70, Omega_L=0.7.

### sl12_hbeta_lhbeta
- quantity: M_BH from Hbeta FWHM and L_Hbeta
- form: log(M/M_sun) = a + b*log(L/1e44 erg/s) + c*log(FWHM/(km/s))
- constants: a=1.963; b=0.401; c=1.959; offset to fiducial=0.02 dex
- units: L = L_Hbeta in erg/s (continuum: lambda L_lambda); FWHM km/s; M in M_sun
- scatter: 0.04 dex (scatter of residuals against VP06 H-beta masses)
- valid: L5100 > 1e45.4 erg/s, 60 quasars, z = 1.5 to 2.2
- source: Shen & Liu 2012, arXiv:1203.0601
- locator: Table 5, "This work"
- planner_read: text
- notes: Fiducial mass is VP06 H-beta + L5100 (0.91, 0.5, 2). No coefficient errors printed. Bayesian regression of Kelly (2007). Cosmology H0=70, Omega_L=0.7.

### sl12_mgii_l3000
- quantity: M_BH from MgII FWHM and L_3000
- form: log(M/M_sun) = a + b*log(L/1e44 erg/s) + c*log(FWHM/(km/s))
- constants: a=1.816; b=0.584; c=1.712; offset to fiducial=0.02 dex
- units: L = L_3000 in erg/s (continuum: lambda L_lambda); FWHM km/s; M in M_sun
- scatter: 0.16 dex (scatter of residuals against VP06 H-beta masses)
- valid: L5100 > 1e45.4 erg/s, 60 quasars, z = 1.5 to 2.2
- source: Shen & Liu 2012, arXiv:1203.0601
- locator: Table 5, "This work"
- planner_read: text
- notes: Fiducial mass is VP06 H-beta + L5100 (0.91, 0.5, 2). No coefficient errors printed. Bayesian regression of Kelly (2007). Cosmology H0=70, Omega_L=0.7.

### sl12_mgii_lmgii
- quantity: M_BH from MgII FWHM and L_MgII
- form: log(M/M_sun) = a + b*log(L/1e44 erg/s) + c*log(FWHM/(km/s))
- constants: a=3.979; b=0.698; c=1.382; offset to fiducial=0.03 dex
- units: L = L_MgII in erg/s (continuum: lambda L_lambda); FWHM km/s; M in M_sun
- scatter: 0.15 dex (scatter of residuals against VP06 H-beta masses)
- valid: L5100 > 1e45.4 erg/s, 60 quasars, z = 1.5 to 2.2
- source: Shen & Liu 2012, arXiv:1203.0601
- locator: Table 5, "This work"
- planner_read: text
- notes: Fiducial mass is VP06 H-beta + L5100 (0.91, 0.5, 2). No coefficient errors printed. Bayesian regression of Kelly (2007). Cosmology H0=70, Omega_L=0.7.

### sl12_civ_l1350
- quantity: M_BH from CIV FWHM and L_1350
- form: log(M/M_sun) = a + b*log(L/1e44 erg/s) + c*log(FWHM/(km/s))
- constants: a=7.295; b=0.471; c=0.242; offset to fiducial=0.03 dex
- units: L = L_1350 in erg/s (continuum: lambda L_lambda); FWHM km/s; M in M_sun
- scatter: 0.28 dex (scatter of residuals against VP06 H-beta masses)
- valid: L5100 > 1e45.4 erg/s, 60 quasars, z = 1.5 to 2.2
- source: Shen & Liu 2012, arXiv:1203.0601
- locator: Table 5, "This work"
- planner_read: text
- notes: Fiducial mass is VP06 H-beta + L5100 (0.91, 0.5, 2). No coefficient errors printed. Bayesian regression of Kelly (2007). Cosmology H0=70, Omega_L=0.7.

### sl12_civ_lciv
- quantity: M_BH from CIV FWHM and L_CIV
- form: log(M/M_sun) = a + b*log(L/1e44 erg/s) + c*log(FWHM/(km/s))
- constants: a=7.535; b=0.639; c=0.319; offset to fiducial=0.002 dex
- units: L = L_CIV in erg/s (continuum: lambda L_lambda); FWHM km/s; M in M_sun
- scatter: 0.26 dex (scatter of residuals against VP06 H-beta masses)
- valid: L5100 > 1e45.4 erg/s, 60 quasars, z = 1.5 to 2.2
- source: Shen & Liu 2012, arXiv:1203.0601
- locator: Table 5, "This work"
- planner_read: text
- notes: Fiducial mass is VP06 H-beta + L5100 (0.91, 0.5, 2). No coefficient errors printed. Bayesian regression of Kelly (2007). Cosmology H0=70, Omega_L=0.7.

### sl12_mgii_l3000_combined
- quantity: M_BH from MgII FWHM and L_3000
- form: log(M/M_sun) = a + b*log(L/1e44 erg/s) + c*log(FWHM/(km/s))
- constants: a=0.963; b=0.468; c=2.010; offset to fiducial=0.02 dex
- units: L = L_3000 in erg/s (continuum: lambda L_lambda); FWHM km/s; M in M_sun
- scatter: 0.16 dex (scatter of residuals against VP06 H-beta masses)
- valid: ~900 SDSS quasars with L5100 > 1e45 plus the 60 objects; works for 1e45 < ... see paper
- source: Shen & Liu 2012, arXiv:1203.0601
- locator: Table 5, "This work" last row
- planner_read: text
- notes: Fiducial mass is VP06 H-beta + L5100 (0.91, 0.5, 2). No coefficient errors printed. Bayesian regression of Kelly (2007). Cosmology H0=70, Omega_L=0.7.

### tn12_rl_hbeta
- quantity: H-beta BLR radius from L5100 (high-luminosity subsample)
- form: R_BLR = 538.2 * (L_5100/1e46 erg/s)^0.65 lt-days
- constants: K=538.2; alpha=0.65
- units: lt-days; L in erg/s
- scatter: none given
- valid: L5100 >~ 1e44 erg/s
- source: Trakhtenbrot & Netzer 2012, arXiv:1209.1096
- locator: Eq. 2
- planner_read: text
- notes: Update of Kaspi 2005 with Bentz 2009 data. No errors printed. Cosmology H0=70.

### tn12_hbeta_fwhm_l5100
- quantity: M_BH from H-beta FWHM and L5100
- form: M/M_sun = 1.05e8 * (L_5100/1e46)^0.65 * (FWHM_Hbeta/1e3)^2
- constants: K=1.05e8; L exponent=0.65; width exponent=2
- units: L erg/s; FWHM km/s; M in M_sun
- scatter: none given
- valid: L5100 >~ 1e44 erg/s
- source: Trakhtenbrot & Netzer 2012, arXiv:1209.1096
- locator: Eq. 3
- planner_read: text
- notes: f=1. H0=70. Mejia-Restrepo 2016 writes the same as 5.26e6 (L/1e44)^0.65.

### tn12_mgii_fwhm_l3000
- quantity: M_BH from Mg II FWHM and L3000
- form: M/M_sun = 5.6e6 * (L_3000/1e44)^0.62 * (FWHM_MgII/1e3)^2
- constants: K=5.6e6; L exponent=0.62; width exponent=2
- units: L erg/s; FWHM km/s; M in M_sun
- scatter: 0.32 dex standard deviation of f(Mg II) used to set K
- valid: z<2 samples of the paper
- source: Trakhtenbrot & Netzer 2012, arXiv:1209.1096
- locator: Eq. 12
- planner_read: text
- notes: BCES-based R-L parameters. FWHM(Mg II) uses the Fe II treatment of the paper. About 1.75 times higher than MD04.

### tn12_rl_civ_l1450
- quantity: BLR radius from L1450 (used for C IV)
- form: R_BLR = 107.2 * (L_1450/1e46 erg/s)^0.55 lt-days
- constants: K=107.2; alpha=0.55
- units: lt-days; L erg/s
- scatter: none given
- valid: see paper
- source: Trakhtenbrot & Netzer 2012, arXiv:1209.1096
- locator: Eq. 4
- planner_read: text
- notes: The paper takes this relation from Kaspi et al. 2007. No errors printed.

### tn12_rl_mgii_l3000
- quantity: BLR radius from L3000
- form: R_BLR = 21.38 * (L_3000/1e44 erg/s)^0.62 lt-days
- constants: K=21.38; alpha=0.62
- units: lt-days; L erg/s
- scatter: none given
- valid: L3000 above the limit stated in the paper
- source: Trakhtenbrot & Netzer 2012, arXiv:1209.1096
- locator: Eq. 7
- planner_read: text
- notes: BCES-based; Table 2 of the paper lists other fits.

### mr16_eq4_hbeta_local
- quantity: M_BH(H-beta), local continuum reference expression
- form: M = 5.26e6 M_sun * (L_5100/1e44)^0.65 * (FWHM_Hbeta/1e3)^2
- constants: K=5.26e6; alpha=0.65
- units: L erg/s; FWHM km/s; M in M_sun
- scatter: none given
- valid: intermediate and high luminosity AGN at z~1.55 sample
- source: Mejia-Restrepo et al. 2016, arXiv:1603.03437
- locator: Eq. 4
- planner_read: text
- notes: f=1. Eq. 4 is the TN12 expression. The Eq.

### mr16_eq5_hbeta_global
- quantity: M_BH(H-beta), global continuum reference expression
- form: M = 7.17e6 M_sun * (L_5100/1e44)^0.58 * (FWHM_Hbeta/1e3)^2
- constants: K=7.17e6; alpha=0.58
- units: L erg/s; FWHM km/s; M in M_sun
- scatter: none given
- valid: intermediate and high luminosity AGN at z~1.55 sample
- source: Mejia-Restrepo et al. 2016, arXiv:1603.03437
- locator: Eq. 5
- planner_read: text
- notes: f=1. Eq. 4 is the TN12 expression. The Eq.

### mr16_halpha_l5100_local
- quantity: M_BH from FWHM(Hα), L5100, local continuum fit
- form: M_BH = K * (lambda L_lambda or L_line / 1e44 erg/s)^alpha * (FWHM/1000 km/s)^2 M_sun
- constants: log K=6.779; alpha=0.650
- units: FWHM(Hα), L5100; L in 1e44 erg/s; FWHM in 1000 km/s; M in M_sun
- scatter: 0.16 dex (against the H-beta reference; 0.00 marks the reference itself)
- valid: 32 to 39 type-I AGN at z~1.55 (X-Shooter)
- source: Mejia-Restrepo et al. 2016, arXiv:1603.03437
- locator: Table 7, row "FWHM(Hα), L5100"
- planner_read: text
- notes: f=1. L in units of 1e44 erg/s, FWHM in 1000 km/s. Table gives log K. Cosmology H0=70. read from the arXiv PDF. Column order in the row: local (log K, alpha, scatter), global, local corrected. The paper says local corrected removes small offsets against global masses.

### mr16_halpha_l5100_global
- quantity: M_BH from FWHM(Hα), L5100, global continuum fit
- form: M_BH = K * (lambda L_lambda or L_line / 1e44 erg/s)^alpha * (FWHM/1000 km/s)^2 M_sun
- constants: log K=6.958; alpha=0.569
- units: FWHM(Hα), L5100; L in 1e44 erg/s; FWHM in 1000 km/s; M in M_sun
- scatter: 0.19 dex (against the H-beta reference; 0.00 marks the reference itself)
- valid: 32 to 39 type-I AGN at z~1.55 (X-Shooter)
- source: Mejia-Restrepo et al. 2016, arXiv:1603.03437
- locator: Table 7, row "FWHM(Hα), L5100"
- planner_read: text
- notes: f=1. L in units of 1e44 erg/s, FWHM in 1000 km/s. Table gives log K. Cosmology H0=70. read from the arXiv PDF. Column order in the row: local (log K, alpha, scatter), global, local corrected. The paper says local corrected removes small offsets against global masses.

### mr16_halpha_l5100_local_corr
- quantity: M_BH from FWHM(Hα), L5100, local corr continuum fit
- form: M_BH = K * (lambda L_lambda or L_line / 1e44 erg/s)^alpha * (FWHM/1000 km/s)^2 M_sun
- constants: log K=6.845; alpha=0.650
- units: FWHM(Hα), L5100; L in 1e44 erg/s; FWHM in 1000 km/s; M in M_sun
- scatter: 0.16 dex (against the H-beta reference; 0.00 marks the reference itself)
- valid: 32 to 39 type-I AGN at z~1.55 (X-Shooter)
- source: Mejia-Restrepo et al. 2016, arXiv:1603.03437
- locator: Table 7, row "FWHM(Hα), L5100"
- planner_read: text
- notes: f=1. L in units of 1e44 erg/s, FWHM in 1000 km/s. Table gives log K. Cosmology H0=70. read from the arXiv PDF. Column order in the row: local (log K, alpha, scatter), global, local corrected. The paper says local corrected removes small offsets against global masses.

### mr16_halpha_l6200_local
- quantity: M_BH from FWHM(Hα), L6200, local continuum fit
- form: M_BH = K * (lambda L_lambda or L_line / 1e44 erg/s)^alpha * (FWHM/1000 km/s)^2 M_sun
- constants: log K=6.842; alpha=0.634
- units: FWHM(Hα), L6200; L in 1e44 erg/s; FWHM in 1000 km/s; M in M_sun
- scatter: 0.16 dex (against the H-beta reference; 0.00 marks the reference itself)
- valid: 32 to 39 type-I AGN at z~1.55 (X-Shooter)
- source: Mejia-Restrepo et al. 2016, arXiv:1603.03437
- locator: Table 7, row "FWHM(Hα), L6200"
- planner_read: text
- notes: f=1. L in units of 1e44 erg/s, FWHM in 1000 km/s. Table gives log K. Cosmology H0=70. read from the arXiv PDF. Column order in the row: local (log K, alpha, scatter), global, local corrected. The paper says local corrected removes small offsets against global masses.

### mr16_halpha_l6200_global
- quantity: M_BH from FWHM(Hα), L6200, global continuum fit
- form: M_BH = K * (lambda L_lambda or L_line / 1e44 erg/s)^alpha * (FWHM/1000 km/s)^2 M_sun
- constants: log K=7.062; alpha=0.524
- units: FWHM(Hα), L6200; L in 1e44 erg/s; FWHM in 1000 km/s; M in M_sun
- scatter: 0.22 dex (against the H-beta reference; 0.00 marks the reference itself)
- valid: 32 to 39 type-I AGN at z~1.55 (X-Shooter)
- source: Mejia-Restrepo et al. 2016, arXiv:1603.03437
- locator: Table 7, row "FWHM(Hα), L6200"
- planner_read: text
- notes: f=1. L in units of 1e44 erg/s, FWHM in 1000 km/s. Table gives log K. Cosmology H0=70. read from the arXiv PDF. Column order in the row: local (log K, alpha, scatter), global, local corrected. The paper says local corrected removes small offsets against global masses.

### mr16_halpha_l6200_local_corr
- quantity: M_BH from FWHM(Hα), L6200, local corr continuum fit
- form: M_BH = K * (lambda L_lambda or L_line / 1e44 erg/s)^alpha * (FWHM/1000 km/s)^2 M_sun
- constants: log K=6.891; alpha=0.634
- units: FWHM(Hα), L6200; L in 1e44 erg/s; FWHM in 1000 km/s; M in M_sun
- scatter: 0.16 dex (against the H-beta reference; 0.00 marks the reference itself)
- valid: 32 to 39 type-I AGN at z~1.55 (X-Shooter)
- source: Mejia-Restrepo et al. 2016, arXiv:1603.03437
- locator: Table 7, row "FWHM(Hα), L6200"
- planner_read: text
- notes: f=1. L in units of 1e44 erg/s, FWHM in 1000 km/s. Table gives log K. Cosmology H0=70. read from the arXiv PDF. Column order in the row: local (log K, alpha, scatter), global, local corrected. The paper says local corrected removes small offsets against global masses.

### mr16_halpha_lhalpha_local
- quantity: M_BH from FWHM(Hα), L (Hα), local continuum fit
- form: M_BH = K * (lambda L_lambda or L_line / 1e44 erg/s)^alpha * (FWHM/1000 km/s)^2 M_sun
- constants: log K=7.072; alpha=0.563
- units: FWHM(Hα), L (Hα); L in 1e44 erg/s; FWHM in 1000 km/s; M in M_sun
- scatter: 0.18 dex (against the H-beta reference; 0.00 marks the reference itself)
- valid: 32 to 39 type-I AGN at z~1.55 (X-Shooter)
- source: Mejia-Restrepo et al. 2016, arXiv:1603.03437
- locator: Table 7, row "FWHM(Hα), L (Hα)"
- planner_read: text
- notes: f=1. L in units of 1e44 erg/s, FWHM in 1000 km/s. Table gives log K. Cosmology H0=70. read from the arXiv PDF. Column order in the row: local (log K, alpha, scatter), global, local corrected. The paper says local corrected removes small offsets against global masses.

### mr16_halpha_lhalpha_global
- quantity: M_BH from FWHM(Hα), L (Hα), global continuum fit
- form: M_BH = K * (lambda L_lambda or L_line / 1e44 erg/s)^alpha * (FWHM/1000 km/s)^2 M_sun
- constants: log K=7.373; alpha=0.514
- units: FWHM(Hα), L (Hα); L in 1e44 erg/s; FWHM in 1000 km/s; M in M_sun
- scatter: 0.23 dex (against the H-beta reference; 0.00 marks the reference itself)
- valid: 32 to 39 type-I AGN at z~1.55 (X-Shooter)
- source: Mejia-Restrepo et al. 2016, arXiv:1603.03437
- locator: Table 7, row "FWHM(Hα), L (Hα)"
- planner_read: text
- notes: f=1. L in units of 1e44 erg/s, FWHM in 1000 km/s. Table gives log K. Cosmology H0=70. read from the arXiv PDF. Column order in the row: local (log K, alpha, scatter), global, local corrected. The paper says local corrected removes small offsets against global masses.

### mr16_halpha_lhalpha_local_corr
- quantity: M_BH from FWHM(Hα), L (Hα), local corr continuum fit
- form: M_BH = K * (lambda L_lambda or L_line / 1e44 erg/s)^alpha * (FWHM/1000 km/s)^2 M_sun
- constants: log K=7.389; alpha=0.563
- units: FWHM(Hα), L (Hα); L in 1e44 erg/s; FWHM in 1000 km/s; M in M_sun
- scatter: 0.18 dex (against the H-beta reference; 0.00 marks the reference itself)
- valid: 32 to 39 type-I AGN at z~1.55 (X-Shooter)
- source: Mejia-Restrepo et al. 2016, arXiv:1603.03437
- locator: Table 7, row "FWHM(Hα), L (Hα)"
- planner_read: text
- notes: f=1. L in units of 1e44 erg/s, FWHM in 1000 km/s. Table gives log K. Cosmology H0=70. read from the arXiv PDF. Column order in the row: local (log K, alpha, scatter), global, local corrected. The paper says local corrected removes small offsets against global masses.

### mr16_hbeta_l5100_local
- quantity: M_BH from FWHM(Hβ), L5100, local continuum fit
- form: M_BH = K * (lambda L_lambda or L_line / 1e44 erg/s)^alpha * (FWHM/1000 km/s)^2 M_sun
- constants: log K=6.721; alpha=0.650
- units: FWHM(Hβ), L5100; L in 1e44 erg/s; FWHM in 1000 km/s; M in M_sun
- scatter: 0.00 dex (against the H-beta reference; 0.00 marks the reference itself)
- valid: 32 to 39 type-I AGN at z~1.55 (X-Shooter)
- source: Mejia-Restrepo et al. 2016, arXiv:1603.03437
- locator: Table 7, row "FWHM(Hβ), L5100"
- planner_read: text
- notes: f=1. L in units of 1e44 erg/s, FWHM in 1000 km/s. Table gives log K. Cosmology H0=70. read from the arXiv PDF. Column order in the row: local (log K, alpha, scatter), global, local corrected. The paper says local corrected removes small offsets against global masses.

### mr16_hbeta_l5100_global
- quantity: M_BH from FWHM(Hβ), L5100, global continuum fit
- form: M_BH = K * (lambda L_lambda or L_line / 1e44 erg/s)^alpha * (FWHM/1000 km/s)^2 M_sun
- constants: log K=6.864; alpha=0.568
- units: FWHM(Hβ), L5100; L in 1e44 erg/s; FWHM in 1000 km/s; M in M_sun
- scatter: 0.00 dex (against the H-beta reference; 0.00 marks the reference itself)
- valid: 32 to 39 type-I AGN at z~1.55 (X-Shooter)
- source: Mejia-Restrepo et al. 2016, arXiv:1603.03437
- locator: Table 7, row "FWHM(Hβ), L5100"
- planner_read: text
- notes: f=1. L in units of 1e44 erg/s, FWHM in 1000 km/s. Table gives log K. Cosmology H0=70. read from the arXiv PDF. Column order in the row: local (log K, alpha, scatter), global, local corrected. The paper says local corrected removes small offsets against global masses.

### mr16_hbeta_l5100_local_corr
- quantity: M_BH from FWHM(Hβ), L5100, local corr continuum fit
- form: M_BH = K * (lambda L_lambda or L_line / 1e44 erg/s)^alpha * (FWHM/1000 km/s)^2 M_sun
- constants: log K=6.740; alpha=0.650
- units: FWHM(Hβ), L5100; L in 1e44 erg/s; FWHM in 1000 km/s; M in M_sun
- scatter: 0.00 dex (against the H-beta reference; 0.00 marks the reference itself)
- valid: 32 to 39 type-I AGN at z~1.55 (X-Shooter)
- source: Mejia-Restrepo et al. 2016, arXiv:1603.03437
- locator: Table 7, row "FWHM(Hβ), L5100"
- planner_read: text
- notes: f=1. L in units of 1e44 erg/s, FWHM in 1000 km/s. Table gives log K. Cosmology H0=70. read from the arXiv PDF. Column order in the row: local (log K, alpha, scatter), global, local corrected. The paper says local corrected removes small offsets against global masses.

### mr16_mgii_l3000_local
- quantity: M_BH from FWHM(Mg II), L3000, local continuum fit
- form: M_BH = K * (lambda L_lambda or L_line / 1e44 erg/s)^alpha * (FWHM/1000 km/s)^2 M_sun
- constants: log K=6.906; alpha=0.609
- units: FWHM(Mg II), L3000; L in 1e44 erg/s; FWHM in 1000 km/s; M in M_sun
- scatter: 0.25 dex (against the H-beta reference; 0.00 marks the reference itself)
- valid: 32 to 39 type-I AGN at z~1.55 (X-Shooter)
- source: Mejia-Restrepo et al. 2016, arXiv:1603.03437
- locator: Table 7, row "FWHM(Mg II), L3000"
- planner_read: text
- notes: f=1. L in units of 1e44 erg/s, FWHM in 1000 km/s. Table gives log K. Cosmology H0=70. read from the arXiv PDF. Column order in the row: local (log K, alpha, scatter), global, local corrected. The paper says local corrected removes small offsets against global masses.

### mr16_mgii_l3000_global
- quantity: M_BH from FWHM(Mg II), L3000, global continuum fit
- form: M_BH = K * (lambda L_lambda or L_line / 1e44 erg/s)^alpha * (FWHM/1000 km/s)^2 M_sun
- constants: log K=6.955; alpha=0.599
- units: FWHM(Mg II), L3000; L in 1e44 erg/s; FWHM in 1000 km/s; M in M_sun
- scatter: 0.29 dex (against the H-beta reference; 0.00 marks the reference itself)
- valid: 32 to 39 type-I AGN at z~1.55 (X-Shooter)
- source: Mejia-Restrepo et al. 2016, arXiv:1603.03437
- locator: Table 7, row "FWHM(Mg II), L3000"
- planner_read: text
- notes: f=1. L in units of 1e44 erg/s, FWHM in 1000 km/s. Table gives log K. Cosmology H0=70. read from the arXiv PDF. Column order in the row: local (log K, alpha, scatter), global, local corrected. The paper says local corrected removes small offsets against global masses.

### mr16_mgii_l3000_local_corr
- quantity: M_BH from FWHM(Mg II), L3000, local corr continuum fit
- form: M_BH = K * (lambda L_lambda or L_line / 1e44 erg/s)^alpha * (FWHM/1000 km/s)^2 M_sun
- constants: log K=6.925; alpha=0.609
- units: FWHM(Mg II), L3000; L in 1e44 erg/s; FWHM in 1000 km/s; M in M_sun
- scatter: 0.25 dex (against the H-beta reference; 0.00 marks the reference itself)
- valid: 32 to 39 type-I AGN at z~1.55 (X-Shooter)
- source: Mejia-Restrepo et al. 2016, arXiv:1603.03437
- locator: Table 7, row "FWHM(Mg II), L3000"
- planner_read: text
- notes: f=1. L in units of 1e44 erg/s, FWHM in 1000 km/s. Table gives log K. Cosmology H0=70. read from the arXiv PDF. Column order in the row: local (log K, alpha, scatter), global, local corrected. The paper says local corrected removes small offsets against global masses.

### mr16_civ_l1450_local
- quantity: M_BH from FWHM(C IV), L1450, local continuum fit
- form: M_BH = K * (lambda L_lambda or L_line / 1e44 erg/s)^alpha * (FWHM/1000 km/s)^2 M_sun
- constants: log K=6.331; alpha=0.599
- units: FWHM(C IV), L1450; L in 1e44 erg/s; FWHM in 1000 km/s; M in M_sun
- scatter: 0.33 dex (against the H-beta reference; 0.00 marks the reference itself)
- valid: 32 to 39 type-I AGN at z~1.55 (X-Shooter)
- source: Mejia-Restrepo et al. 2016, arXiv:1603.03437
- locator: Table 7, row "FWHM(C IV), L1450"
- planner_read: text
- notes: f=1. L in units of 1e44 erg/s, FWHM in 1000 km/s. Table gives log K. Cosmology H0=70. read from the arXiv PDF. Column order in the row: local (log K, alpha, scatter), global, local corrected. The paper says local corrected removes small offsets against global masses.

### mr16_civ_l1450_global
- quantity: M_BH from FWHM(C IV), L1450, global continuum fit
- form: M_BH = K * (lambda L_lambda or L_line / 1e44 erg/s)^alpha * (FWHM/1000 km/s)^2 M_sun
- constants: log K=6.349; alpha=0.588
- units: FWHM(C IV), L1450; L in 1e44 erg/s; FWHM in 1000 km/s; M in M_sun
- scatter: 0.38 dex (against the H-beta reference; 0.00 marks the reference itself)
- valid: 32 to 39 type-I AGN at z~1.55 (X-Shooter)
- source: Mejia-Restrepo et al. 2016, arXiv:1603.03437
- locator: Table 7, row "FWHM(C IV), L1450"
- planner_read: text
- notes: f=1. L in units of 1e44 erg/s, FWHM in 1000 km/s. Table gives log K. Cosmology H0=70. read from the arXiv PDF. Column order in the row: local (log K, alpha, scatter), global, local corrected. The paper says local corrected removes small offsets against global masses.

### mr16_civ_l1450_local_corr
- quantity: M_BH from FWHM(C IV), L1450, local corr continuum fit
- form: M_BH = K * (lambda L_lambda or L_line / 1e44 erg/s)^alpha * (FWHM/1000 km/s)^2 M_sun
- constants: log K=6.353; alpha=0.599
- units: FWHM(C IV), L1450; L in 1e44 erg/s; FWHM in 1000 km/s; M in M_sun
- scatter: 0.33 dex (against the H-beta reference; 0.00 marks the reference itself)
- valid: 32 to 39 type-I AGN at z~1.55 (X-Shooter)
- source: Mejia-Restrepo et al. 2016, arXiv:1603.03437
- locator: Table 7, row "FWHM(C IV), L1450"
- planner_read: text
- notes: f=1. L in units of 1e44 erg/s, FWHM in 1000 km/s. Table gives log K. Cosmology H0=70. read from the arXiv PDF. Column order in the row: local (log K, alpha, scatter), global, local corrected. The paper says local corrected removes small offsets against global masses.

### rgg13_eq5_halpha
- quantity: M_BH from H-alpha FWHM and luminosity
- form: log(M/M_sun) = log(eps) + 6.57 + 0.47*log(L_Halpha/1e42 erg/s) + 2.06*log(FWHM_Halpha/1e3 km/s)
- constants: 6.57; 0.47; 2.06; eps=1 adopted
- units: L erg/s; FWHM km/s; M in M_sun
- scatter: none given here (paper adopts uncertainties elsewhere)
- valid: dwarf-galaxy broad-line AGN
- source: Reines, Greene & Geha 2013, arXiv:1308.0328
- locator: Eq. 5
- planner_read: text
- notes: Built from GH05 Eqs. (L_Halpha-L5100, FWHM Hbeta-Halpha) and Bentz 2013 R-L. eps is the scale factor for FWHM; the paper cites a range ~0.75-1.4. No errors printed.

### rv15_eq1_halpha
- quantity: M_BH from H-alpha, with eps=1.075
- form: log(M/M_sun) = log(eps) + 6.57 + 0.47*log(L_Halpha/1e42) + 2.06*log(FWHM_Halpha/1e3 km/s)
- constants: 6.57; 0.47; 2.06; eps=1.075 (= f/4 with <f>=4.3 of Grier et al. 2013)
- units: L erg/s; FWHM km/s; M in M_sun
- scatter: 0.5 dex adopted uncertainty on the virial masses
- valid: 244 local broad-line AGN, z<=0.055
- source: Reines & Volonteri 2015, arXiv:1508.06274
- locator: Eq. 1 and Section 2.3
- planner_read: text
- notes: Same equation as RGG13 Eq.

### rv15_mbh_mstar_agn
- quantity: M_BH from total galaxy stellar mass, local broad-line AGN
- form: log(M_BH/M_sun) = alpha + beta*log(M_stellar/1e11 M_sun)
- constants: alpha=7.45 (sd 0.08); beta=1.05 (sd 0.11)
- units: M_sun
- scatter: intrinsic 0.24 dex; rms 0.55 dex (includes 0.50 dex adopted measurement error)
- valid: local broad-line AGN host galaxies (dwarfs to massive)
- source: Reines & Volonteri 2015, arXiv:1508.06274
- locator: Eqs. 4 and 5
- planner_read: text
- notes: Regression: Kelly (2007) linmix_err, y = BH mass. Stellar masses: Zibetti et al. 2009 colour M/L, Chabrier IMF. H0=70.

### rv15_mbh_mstar_ellipticals
- quantity: M_BH from total stellar mass, ellipticals and classical bulges
- form: log(M_BH/M_sun) = alpha + beta*log(M_stellar/1e11 M_sun)
- constants: alpha=8.95 (sd 0.09); beta=1.40 (sd 0.21)
- units: M_sun
- scatter: intrinsic 0.47 dex; rms 0.60 dex
- valid: ellipticals and classical bulges with dynamical masses
- source: Reines & Volonteri 2015, arXiv:1508.06274
- locator: Eqs. 4 and 6
- planner_read: text
- notes: Regression: Kelly (2007) linmix_err, y = BH mass. Stellar masses: Zibetti et al. 2009 colour M/L, Chabrier IMF. H0=70.

### woo15_halpha_fwhm
- quantity: M_BH from H-alpha luminosity and FWHM_Halpha
- form: M_BH = f * 10^6.544 * (L_Halpha/1e42)^0.46 * (FWHM_Halpha/1e3 km/s)^2.06 M_sun
- constants: 6.544; 0.46; 2.06; f=1.12
- units: L erg/s; width km/s; M in M_sun
- scatter: none given
- valid: z<0.1 narrow-line Seyfert 1 galaxies
- source: Woo et al. 2015, arXiv:1412.7225
- locator: Eq. 5
- planner_read: text
- notes: H0=70. The line-width kind selects f.

### woo15_halpha_sigma
- quantity: M_BH from H-alpha luminosity and sigma_Halpha
- form: M_BH = f * 10^6.561 * (L_Halpha/1e42)^0.46 * (sigma_Halpha/1e3 km/s)^2.06 M_sun
- constants: 6.561; 0.46; 2.06; f=4.47
- units: L erg/s; width km/s; M in M_sun
- scatter: none given
- valid: z<0.1 narrow-line Seyfert 1 galaxies
- source: Woo et al. 2015, arXiv:1412.7225
- locator: Eq. 6
- planner_read: text
- notes: H0=70. The line-width kind selects f.

### woo15_f_fwhm_sigma
- quantity: virial factor for FWHM-based and dispersion-based H-beta masses
- form: M_BH = f * VP
- constants: log f=0.05 (sd 0.12), f=1.12 [FWHM]; log f=0.65 (sd 0.12), f=4.47 [sigma_line]
- units: dimensionless
- scatter: uncertainty 0.12 dex on log f
- valid: reverberation AGN plus quiescent galaxies on M-sigma
- source: Woo et al. 2015, arXiv:1412.7225
- locator: Section 3.2 and Appendix
- planner_read: text
- notes: the correct id is 1412.7225. Values confirmed.

### bentzkatz15_f
- quantity: default virial factor of the AGN Black Hole Mass Database
- form: M_BH = <f> * VP, VP = c tau sigma_line^2 / G
- constants: <f>=4.3 (from Grier et al. 2013)
- units: dimensionless; sigma_line
- scatter: see Grier et al. 2013
- valid: database default
- source: Bentz & Katz 2015, arXiv:1411.2596
- locator: text, default scaling factor
- planner_read: text
- notes: Database uses line dispersion for V.

### park17_civ_sigma
- quantity: M_BH from C IV sigma_line(CIV) and L1350
- form: log(M/M_sun) = alpha + beta*log(lambda L_lambda(1350)/1e44) + gamma*log(sigma_line(CIV)/1000 km/s)
- constants: alpha=6.73 (sd 0.07); beta=0.43 (sd 0.06); gamma=2 (fixed)
- units: L erg/s; width km/s; M in M_sun
- scatter: 0.33 dex (overall scatter against RM masses)
- valid: extended RM AGN sample down to low luminosity
- source: Park et al. 2017, arXiv:1703.09867
- locator: Eq. 3
- planner_read: text
- notes: H0=70, Omega_m=0.3, Omega_L=0.7. y = RM mass; Bayesian regression.

### park17_civ_fwhm
- quantity: M_BH from C IV FWHM(CIV) and L1350
- form: log(M/M_sun) = alpha + beta*log(lambda L_lambda(1350)/1e44) + gamma*log(FWHM(CIV)/1000 km/s)
- constants: alpha=7.54 (sd +0.26/-0.27); beta=0.45 (sd 0.08); gamma=0.50 (sd +0.55/-0.53)
- units: L erg/s; width km/s; M in M_sun
- scatter: 0.37 dex (overall scatter against RM masses)
- valid: extended RM AGN sample down to low luminosity
- source: Park et al. 2017, arXiv:1703.09867
- locator: Eq. 4
- planner_read: text
- notes: H0=70, Omega_m=0.3, Omega_L=0.7. y = RM mass; Bayesian regression.

### park17_civ_mad
- quantity: M_BH from C IV MAD(CIV) and L1350
- form: log(M/M_sun) = alpha + beta*log(lambda L_lambda(1350)/1e44) + gamma*log(MAD(CIV)/1000 km/s)
- constants: alpha=7.01 (sd 0.07); beta=0.41 (sd 0.06); gamma=2 (fixed)
- units: L erg/s; width km/s; M in M_sun
- scatter: 0.33 dex (overall scatter against RM masses)
- valid: extended RM AGN sample down to low luminosity
- source: Park et al. 2017, arXiv:1703.09867
- locator: Eq. 5
- planner_read: text
- notes: H0=70, Omega_m=0.3, Omega_L=0.7. y = RM mass; Bayesian regression.

### coatman17_fwhm_corr_halpha
- quantity: blueshift-corrected C IV FWHM (H-alpha calibration)
- form: FWHM_corr = FWHM_meas / [0.41*(blueshift/1000 km/s) + 0.62]
- constants: 0.41 (sd 0.02); 0.62 (sd 0.04)
- units: km/s
- scatter: scatter of corrected C IV vs Balmer masses 0.24 dex at blueshift ~0, 0.10 dex at ~3000 km/s (0.40 before)
- valid: high-z quasars of the sample
- source: Coatman et al. 2017, arXiv:1610.08977
- locator: Eq. 4
- planner_read: text
- notes: Cosmology h0=0.71, Omega_m=0.27, Omega_L=0.73. Blueshift positive toward the blue; see the paper for its definition. This is the recommended form (used with Eq. 6).

### coatman17_fwhm_corr_hbeta
- quantity: blueshift-corrected C IV FWHM (H-beta calibration)
- form: FWHM_corr = FWHM_meas / [0.36*(blueshift/1000 km/s) + 0.61]
- constants: 0.36 (sd 0.03); 0.61 (sd 0.04)
- units: km/s
- scatter: none given separately
- valid: H-beta subsample
- source: Coatman et al. 2017, arXiv:1610.08977
- locator: Eq. 5
- planner_read: text
- notes: Cosmology h0=0.71, Omega_m=0.27, Omega_L=0.73. Blueshift positive toward the blue; see the paper for its definition.

### coatman17_civ_mbh
- quantity: M_BH from corrected C IV FWHM and L1350
- form: M = 10^6.71 * (FWHM_corr/1000)^2 * (lambda L_lambda(1350)/1e44)^0.53 M_sun
- constants: zp=6.71; exponent=0.53 (taken from VP06); width exponent=2
- units: km/s; erg/s; M in M_sun
- scatter: see Eq. 4 block
- valid: as above
- source: Coatman et al. 2017, arXiv:1610.08977
- locator: Eq. 6
- planner_read: text
- notes: Cosmology h0=0.71, Omega_m=0.27, Omega_L=0.73. Blueshift positive toward the blue; see the paper for its definition. No error on 6.71.

### woo18_sigfid_l3000_sigma
- quantity: M_BH from Mg II sigma_MgII and l3000 (Scheme 2), fiducial mass from sigma(H-beta) and L5100
- form: log(M/M_sun) = alpha + 2*log(sigma_MgII/1000 km/s) + 0.5*log(L_3000/1e44 erg/s)
- constants: alpha=7.56 (sd 0.03); beta=2.00 (fixed); gamma=0.50 (fixed)
- units: km/s; erg/s; M in M_sun
- scatter: intrinsic 0.17 dex; rms 0.21 dex
- valid: 52 moderate-luminosity AGN sample (N=47 used)
- source: Woo et al. 2018, arXiv:1804.02798
- locator: Table 3, Case 2
- planner_read: text
- notes: Paper chooses Case 2 as best (bold in the PDF); best pair is sigma_MgII with L3000. Luminosity units 1e44 (continuum) and 1e42 (line), V in 1000 km/s. H0=70. The L3000/L_MgII row is identified by column position: see the table header.

### woo18_sigfid_l3000_fwhm
- quantity: M_BH from Mg II FWHM_MgII and l3000 (Scheme 2), fiducial mass from sigma(H-beta) and L5100
- form: log(M/M_sun) = alpha + 2*log(FWHM_MgII/1000 km/s) + 0.5*log(L_3000/1e44 erg/s)
- constants: alpha=7.02 (sd 0.04); beta=2.00 (fixed); gamma=0.50 (fixed)
- units: km/s; erg/s; M in M_sun
- scatter: intrinsic 0.23 dex; rms 0.26 dex
- valid: 52 moderate-luminosity AGN sample (N=47 used)
- source: Woo et al. 2018, arXiv:1804.02798
- locator: Table 3, Case 2
- planner_read: text
- notes: Paper chooses Case 2 as best (bold in the PDF); best pair is sigma_MgII with L3000. Luminosity units 1e44 (continuum) and 1e42 (line), V in 1000 km/s. H0=70. The L3000/L_MgII row is identified by column position: see the table header.

### woo18_sigfid_lmgii_sigma
- quantity: M_BH from Mg II sigma_MgII and lmgii (Scheme 2), fiducial mass from sigma(H-beta) and L5100
- form: log(M/M_sun) = alpha + 2*log(sigma_MgII/1000 km/s) + 0.5*log(L_MgII/1e42 erg/s)
- constants: alpha=7.50 (sd 0.04); beta=2.00 (fixed); gamma=0.50 (fixed)
- units: km/s; erg/s; M in M_sun
- scatter: intrinsic 0.21 dex; rms 0.24 dex
- valid: 52 moderate-luminosity AGN sample (N=47 used)
- source: Woo et al. 2018, arXiv:1804.02798
- locator: Table 3, Case 2
- planner_read: text
- notes: Paper chooses Case 2 as best (bold in the PDF); best pair is sigma_MgII with L3000. Luminosity units 1e44 (continuum) and 1e42 (line), V in 1000 km/s. H0=70. The L3000/L_MgII row is identified by column position: see the table header.

### woo18_sigfid_lmgii_fwhm
- quantity: M_BH from Mg II FWHM_MgII and lmgii (Scheme 2), fiducial mass from sigma(H-beta) and L5100
- form: log(M/M_sun) = alpha + 2*log(FWHM_MgII/1000 km/s) + 0.5*log(L_MgII/1e42 erg/s)
- constants: alpha=6.97 (sd 0.04); beta=2.00 (fixed); gamma=0.50 (fixed)
- units: km/s; erg/s; M in M_sun
- scatter: intrinsic 0.25 dex; rms 0.28 dex
- valid: 52 moderate-luminosity AGN sample (N=47 used)
- source: Woo et al. 2018, arXiv:1804.02798
- locator: Table 3, Case 2
- planner_read: text
- notes: Paper chooses Case 2 as best (bold in the PDF); best pair is sigma_MgII with L3000. Luminosity units 1e44 (continuum) and 1e42 (line), V in 1000 km/s. H0=70. The L3000/L_MgII row is identified by column position: see the table header.

### woo18_fwhmfid_l3000_sigma
- quantity: M_BH from Mg II sigma_MgII and l3000 (Scheme 2), fiducial mass from FWHM(H-beta) and L5100
- form: log(M/M_sun) = alpha + 2*log(sigma_MgII/1000 km/s) + 0.5*log(L_3000/1e44 erg/s)
- constants: alpha=7.54 (sd 0.03); beta=2.00 (fixed); gamma=0.50 (fixed)
- units: km/s; erg/s; M in M_sun
- scatter: intrinsic 0.21 dex; rms 0.24 dex
- valid: as Table 3
- source: Woo et al. 2018, arXiv:1804.02798
- locator: Table 4, Case 2
- planner_read: text
- notes: Alternative fiducial; the paper prefers the sigma-based one (Table 3).

### woo18_fwhmfid_l3000_fwhm
- quantity: M_BH from Mg II FWHM_MgII and l3000 (Scheme 2), fiducial mass from FWHM(H-beta) and L5100
- form: log(M/M_sun) = alpha + 2*log(FWHM_MgII/1000 km/s) + 0.5*log(L_3000/1e44 erg/s)
- constants: alpha=7.01 (sd 0.04); beta=2.00 (fixed); gamma=0.50 (fixed)
- units: km/s; erg/s; M in M_sun
- scatter: intrinsic 0.26 dex; rms 0.29 dex
- valid: as Table 3
- source: Woo et al. 2018, arXiv:1804.02798
- locator: Table 4, Case 2
- planner_read: text
- notes: Alternative fiducial; the paper prefers the sigma-based one (Table 3).

### woo18_fwhmfid_lmgii_sigma
- quantity: M_BH from Mg II sigma_MgII and lmgii (Scheme 2), fiducial mass from FWHM(H-beta) and L5100
- form: log(M/M_sun) = alpha + 2*log(sigma_MgII/1000 km/s) + 0.5*log(L_MgII/1e42 erg/s)
- constants: alpha=7.49 (sd 0.04); beta=2.00 (fixed); gamma=0.50 (fixed)
- units: km/s; erg/s; M in M_sun
- scatter: intrinsic 0.21 dex; rms 0.25 dex
- valid: as Table 3
- source: Woo et al. 2018, arXiv:1804.02798
- locator: Table 4, Case 2
- planner_read: text
- notes: Alternative fiducial; the paper prefers the sigma-based one (Table 3).

### woo18_fwhmfid_lmgii_fwhm
- quantity: M_BH from Mg II FWHM_MgII and lmgii (Scheme 2), fiducial mass from FWHM(H-beta) and L5100
- form: log(M/M_sun) = alpha + 2*log(FWHM_MgII/1000 km/s) + 0.5*log(L_MgII/1e42 erg/s)
- constants: alpha=6.96 (sd 0.04); beta=2.00 (fixed); gamma=0.50 (fixed)
- units: km/s; erg/s; M in M_sun
- scatter: intrinsic 0.26 dex; rms 0.29 dex
- valid: as Table 3
- source: Woo et al. 2018, arXiv:1804.02798
- locator: Table 4, Case 2
- planner_read: text
- notes: Alternative fiducial; the paper prefers the sigma-based one (Table 3).

### le20_sigfid_l3000_sigma
- quantity: M_BH from Mg II sigma_MgII and l3000 (Scheme 2), fiducial mass from sigma(H-beta) and L5100
- form: log(M/M_sun) = alpha + 2*log(sigma_MgII/1000 km/s) + 0.5*log(L_3000/1e44 erg/s)
- constants: alpha=7.61 (sd 0.01); beta=2.00 (fixed); gamma=0.50 (fixed)
- units: km/s; erg/s; M in M_sun
- scatter: intrinsic 0.11 dex; rms 0.19 dex
- valid: log L5100 41.3-46.5 erg/s, 31+47+425 AGN
- source: Le, Woo & Xue 2020, arXiv:2008.02990
- locator: Table 2, Scheme 2
- planner_read: text
- notes: Recommended: Scheme 2 (the paper says so). The paper also gives a line-shape correction term Delta M = -1.14 log(FWHM_MgII/sigma_MgII) + 0.33 (abstract; Eq. 13). H0=70. Units: V/1000 km/s, L3000/1e44, L_MgII/1e42.

### le20_sigfid_l3000_fwhm
- quantity: M_BH from Mg II FWHM_MgII and l3000 (Scheme 2), fiducial mass from sigma(H-beta) and L5100
- form: log(M/M_sun) = alpha + 2*log(FWHM_MgII/1000 km/s) + 0.5*log(L_3000/1e44 erg/s)
- constants: alpha=7.04 (sd 0.01); beta=2.00 (fixed); gamma=0.50 (fixed)
- units: km/s; erg/s; M in M_sun
- scatter: intrinsic 0.13 dex; rms 0.19 dex
- valid: log L5100 41.3-46.5 erg/s, 31+47+425 AGN
- source: Le, Woo & Xue 2020, arXiv:2008.02990
- locator: Table 2, Scheme 2
- planner_read: text
- notes: Recommended: Scheme 2 (the paper says so). The paper also gives a line-shape correction term Delta M = -1.14 log(FWHM_MgII/sigma_MgII) + 0.33 (abstract; Eq. 13). H0=70. Units: V/1000 km/s, L3000/1e44, L_MgII/1e42.

### le20_sigfid_lmgii_sigma
- quantity: M_BH from Mg II sigma_MgII and lmgii (Scheme 2), fiducial mass from sigma(H-beta) and L5100
- form: log(M/M_sun) = alpha + 2*log(sigma_MgII/1000 km/s) + 0.5*log(L_MgII/1e42 erg/s)
- constants: alpha=7.62 (sd 0.01); beta=2.00 (fixed); gamma=0.50 (fixed)
- units: km/s; erg/s; M in M_sun
- scatter: intrinsic 0.18 dex; rms 0.23 dex
- valid: log L5100 41.3-46.5 erg/s, 31+47+425 AGN
- source: Le, Woo & Xue 2020, arXiv:2008.02990
- locator: Table 2, Scheme 2
- planner_read: text
- notes: Recommended: Scheme 2 (the paper says so). The paper also gives a line-shape correction term Delta M = -1.14 log(FWHM_MgII/sigma_MgII) + 0.33 (abstract; Eq. 13). H0=70. Units: V/1000 km/s, L3000/1e44, L_MgII/1e42.

### le20_sigfid_lmgii_fwhm
- quantity: M_BH from Mg II FWHM_MgII and lmgii (Scheme 2), fiducial mass from sigma(H-beta) and L5100
- form: log(M/M_sun) = alpha + 2*log(FWHM_MgII/1000 km/s) + 0.5*log(L_MgII/1e42 erg/s)
- constants: alpha=7.05 (sd 0.01); beta=2.00 (fixed); gamma=0.50 (fixed)
- units: km/s; erg/s; M in M_sun
- scatter: intrinsic 0.18 dex; rms 0.22 dex
- valid: log L5100 41.3-46.5 erg/s, 31+47+425 AGN
- source: Le, Woo & Xue 2020, arXiv:2008.02990
- locator: Table 2, Scheme 2
- planner_read: text
- notes: Recommended: Scheme 2 (the paper says so). The paper also gives a line-shape correction term Delta M = -1.14 log(FWHM_MgII/sigma_MgII) + 0.33 (abstract; Eq. 13). H0=70. Units: V/1000 km/s, L3000/1e44, L_MgII/1e42.

### le20_fwhmfid_l3000_sigma
- quantity: M_BH from Mg II sigma_MgII and l3000 (Scheme 2), fiducial mass from FWHM(H-beta) and L5100
- form: log(M/M_sun) = alpha + 2*log(sigma_MgII/1000 km/s) + 0.5*log(L_3000/1e44 erg/s)
- constants: alpha=7.58 (sd 0.01); beta=2.00 (fixed); gamma=0.50 (fixed)
- units: km/s; erg/s; M in M_sun
- scatter: intrinsic 0.16 dex; rms 0.22 dex
- valid: as Table 2
- source: Le, Woo & Xue 2020, arXiv:2008.02990
- locator: Table 3, Scheme 2
- planner_read: text
- notes: Recommended: Scheme 2 (the paper says so). The paper also gives a line-shape correction term Delta M = -1.14 log(FWHM_MgII/sigma_MgII) + 0.33 (abstract; Eq. 13). H0=70. Units: V/1000 km/s, L3000/1e44, L_MgII/1e42. The two L3000 and L_MgII rows carry equal alpha values;

### le20_fwhmfid_l3000_fwhm
- quantity: M_BH from Mg II FWHM_MgII and l3000 (Scheme 2), fiducial mass from FWHM(H-beta) and L5100
- form: log(M/M_sun) = alpha + 2*log(FWHM_MgII/1000 km/s) + 0.5*log(L_3000/1e44 erg/s)
- constants: alpha=7.00 (sd 0.01); beta=2.00 (fixed); gamma=0.50 (fixed)
- units: km/s; erg/s; M in M_sun
- scatter: intrinsic 0.16 dex; rms 0.21 dex
- valid: as Table 2
- source: Le, Woo & Xue 2020, arXiv:2008.02990
- locator: Table 3, Scheme 2
- planner_read: text
- notes: Recommended: Scheme 2 (the paper says so). The paper also gives a line-shape correction term Delta M = -1.14 log(FWHM_MgII/sigma_MgII) + 0.33 (abstract; Eq. 13). H0=70. Units: V/1000 km/s, L3000/1e44, L_MgII/1e42. The two L3000 and L_MgII rows carry equal alpha values;

### le20_fwhmfid_lmgii_sigma
- quantity: M_BH from Mg II sigma_MgII and lmgii (Scheme 2), fiducial mass from FWHM(H-beta) and L5100
- form: log(M/M_sun) = alpha + 2*log(sigma_MgII/1000 km/s) + 0.5*log(L_MgII/1e42 erg/s)
- constants: alpha=7.58 (sd 0.01); beta=2.00 (fixed); gamma=0.50 (fixed)
- units: km/s; erg/s; M in M_sun
- scatter: intrinsic 0.19 dex; rms 0.25 dex
- valid: as Table 2
- source: Le, Woo & Xue 2020, arXiv:2008.02990
- locator: Table 3, Scheme 2
- planner_read: text
- notes: Recommended: Scheme 2 (the paper says so). The paper also gives a line-shape correction term Delta M = -1.14 log(FWHM_MgII/sigma_MgII) + 0.33 (abstract; Eq. 13). H0=70. Units: V/1000 km/s, L3000/1e44, L_MgII/1e42. The two L3000 and L_MgII rows carry equal alpha values;

### le20_fwhmfid_lmgii_fwhm
- quantity: M_BH from Mg II FWHM_MgII and lmgii (Scheme 2), fiducial mass from FWHM(H-beta) and L5100
- form: log(M/M_sun) = alpha + 2*log(FWHM_MgII/1000 km/s) + 0.5*log(L_MgII/1e42 erg/s)
- constants: alpha=7.00 (sd 0.01); beta=2.00 (fixed); gamma=0.50 (fixed)
- units: km/s; erg/s; M in M_sun
- scatter: intrinsic 0.18 dex; rms 0.23 dex
- valid: as Table 2
- source: Le, Woo & Xue 2020, arXiv:2008.02990
- locator: Table 3, Scheme 2
- planner_read: text
- notes: Recommended: Scheme 2 (the paper says so). The paper also gives a line-shape correction term Delta M = -1.14 log(FWHM_MgII/sigma_MgII) + 0.33 (abstract; Eq. 13). H0=70. Units: V/1000 km/s, L3000/1e44, L_MgII/1e42. The two L3000 and L_MgII rows carry equal alpha values;

### bentz13_rl_all
- quantity: H-beta BLR radius from L5100, fit "All"
- form: log(R_BLR/lt-day) = K + alpha*log(lambda L_lambda,AGN(5100)/1e44 erg/s)
- constants: K=1.527 (sd +0.031/-0.031); alpha=0.533 (sd +0.035/-0.033); N=71
- units: R lt-days; host-subtracted AGN luminosity erg/s
- scatter: variance sigma^2=0.036 (scatter about the fit; standard deviation = sqrt)
- valid: reverberation-mapped AGN, host light removed with HST images
- source: Bentz et al. 2013, arXiv:1303.1742
- locator: Table 14, row All
- planner_read: text
- notes: all measurements; the fit the abstract quotes. Regression: linmix_err (Kelly 2007); FITEXY and BCES consistent. H0=72, Omega_m=0.3, Omega_L=0.7. Abstract quotes the All fit (slope 0.533); many papers call it "Clean".

### bentz13_rl_clean
- quantity: H-beta BLR radius from L5100, fit "Clean"
- form: log(R_BLR/lt-day) = K + alpha*log(lambda L_lambda,AGN(5100)/1e44 erg/s)
- constants: K=1.555 (sd +0.024/-0.024); alpha=0.542 (sd +0.027/-0.026); N=70
- units: R lt-days; host-subtracted AGN luminosity erg/s
- scatter: variance sigma^2=0.018 (scatter about the fit; standard deviation = sqrt)
- valid: reverberation-mapped AGN, host light removed with HST images
- source: Bentz et al. 2013, arXiv:1303.1742
- locator: Table 14, row Clean
- planner_read: text
- notes: Mrk 142 excluded, PG 2130+099 lag replaced by 31+/-4 d. Regression: linmix_err (Kelly 2007); FITEXY and BCES consistent. H0=72, Omega_m=0.3, Omega_L=0.7. Abstract quotes the All fit (slope 0.533); many papers call it "Clean".

### bentz13_rl_clean2
- quantity: H-beta BLR radius from L5100, fit "Clean2"
- form: log(R_BLR/lt-day) = K + alpha*log(lambda L_lambda,AGN(5100)/1e44 erg/s)
- constants: K=1.560 (sd +0.024/-0.024); alpha=0.546 (sd +0.027/-0.027); N=69
- units: R lt-days; host-subtracted AGN luminosity erg/s
- scatter: variance sigma^2=0.018 (scatter about the fit; standard deviation = sqrt)
- valid: reverberation-mapped AGN, host light removed with HST images
- source: Bentz et al. 2013, arXiv:1303.1742
- locator: Table 14, row Clean2
- planner_read: text
- notes: both excluded. Regression: linmix_err (Kelly 2007); FITEXY and BCES consistent. H0=72, Omega_m=0.3, Omega_L=0.7. Abstract quotes the All fit (slope 0.533); many papers call it "Clean".

### bentz13_rl_extcorr
- quantity: H-beta BLR radius from L5100, fit "ExtCorr"
- form: log(R_BLR/lt-day) = K + alpha*log(lambda L_lambda,AGN(5100)/1e44 erg/s)
- constants: K=1.526 (sd +0.030/-0.031); alpha=0.537 (sd +0.034/-0.035); N=71
- units: R lt-days; host-subtracted AGN luminosity erg/s
- scatter: variance sigma^2=0.037 (scatter about the fit; standard deviation = sqrt)
- valid: reverberation-mapped AGN, host light removed with HST images
- source: Bentz et al. 2013, arXiv:1303.1742
- locator: Table 14, row ExtCorr
- planner_read: text
- notes: NGC 3227 extinction corrected. Regression: linmix_err (Kelly 2007); FITEXY and BCES consistent. H0=72, Omega_m=0.3, Omega_L=0.7. Abstract quotes the All fit (slope 0.533); many papers call it "Clean".

### bentz13_rl_clean_extcorr
- quantity: H-beta BLR radius from L5100, fit "Clean+ExtCorr"
- form: log(R_BLR/lt-day) = K + alpha*log(lambda L_lambda,AGN(5100)/1e44 erg/s)
- constants: K=1.554 (sd +0.024/-0.024); alpha=0.546 (sd +0.027/-0.028); N=70
- units: R lt-days; host-subtracted AGN luminosity erg/s
- scatter: variance sigma^2=0.018 (scatter about the fit; standard deviation = sqrt)
- valid: reverberation-mapped AGN, host light removed with HST images
- source: Bentz et al. 2013, arXiv:1303.1742
- locator: Table 14, row Clean+ExtCorr
- planner_read: text
- notes: Clean plus ExtCorr. Regression: linmix_err (Kelly 2007); FITEXY and BCES consistent. H0=72, Omega_m=0.3, Omega_L=0.7. Abstract quotes the All fit (slope 0.533); many papers call it "Clean".

### bentz13_rl_clean2_extcorr
- quantity: H-beta BLR radius from L5100, fit "Clean2+ExtCorr"
- form: log(R_BLR/lt-day) = K + alpha*log(lambda L_lambda,AGN(5100)/1e44 erg/s)
- constants: K=1.559 (sd +0.024/-0.024); alpha=0.549 (sd +0.028/-0.027); N=69
- units: R lt-days; host-subtracted AGN luminosity erg/s
- scatter: variance sigma^2=0.018 (scatter about the fit; standard deviation = sqrt)
- valid: reverberation-mapped AGN, host light removed with HST images
- source: Bentz et al. 2013, arXiv:1303.1742
- locator: Table 14, row Clean2+ExtCorr
- planner_read: text
- notes: Clean2 plus ExtCorr. Regression: linmix_err (Kelly 2007); FITEXY and BCES consistent. H0=72, Omega_m=0.3, Omega_L=0.7. Abstract quotes the All fit (slope 0.533); many papers call it "Clean".

### kaspi05_rl_l5100_mean
- quantity: H-beta/Balmer BLR radius from L5100, averaged FITEXY+BCES, one point per object
- form: R_BLR/(10 lt-day) = 2.23 * (lambda L_lambda(5100)/1e44 erg/s)^0.69
- constants: A=2.23 (sd 0.21); B=0.69 (sd 0.05)
- units: R in 10 lt-days; L erg/s
- scatter: intrinsic ~40%
- valid: reverberation-mapped AGN
- source: Kaspi et al. 2005, arXiv:astro-ph/0504484
- locator: Eq. 2
- planner_read: text
- notes: H0=70, Omega_m=0.3, Omega_L=0.7. Using all measurements per object gives slope 0.65+/-0.04, A=2.55+/-0.13. Text says the choice depends on application (Table 3).

### kaspi05_rl_l5100_all
- quantity: same, all individual measurements
- form: R_BLR/(10 lt-day) = 2.55 * (L5100/1e44)^0.65
- constants: A=2.55 (sd 0.13); B=0.65 (sd 0.04)
- units: 10 lt-days; erg/s
- scatter: intrinsic ~40%
- valid: as above
- source: Kaspi et al. 2005, arXiv:astro-ph/0504484
- locator: text after Eq. 2 (Table 3 fifth line)
- planner_read: text
- notes: H0=70.

### kaspi05_t3_mean_balmer_l5100_fitexy
- quantity: R-L relation, L5100, mean Balmer lags, FITEXY
- form: R_BLR/(10 lt-day) = A * (lambda L_lambda(5100)/1e44)^B
- constants: A=2.45; B=0.608
- units: 10 lt-days; erg/s
- scatter: see the source
- valid: as above
- source: Kaspi et al. 2005, arXiv:astro-ph/0504484
- locator: Table 3, first object-averaged pair of rows
- planner_read: text
- notes: Columns: N, A_FITEXY, B_FITEXY, scatter %, A_BCES, B_BCES. The row used here is the first of two rows (all measurements).

### kaspi05_t3_mean_balmer_l5100_bces
- quantity: R-L relation, L5100, mean Balmer lags, BCES
- form: R_BLR/(10 lt-day) = A * (lambda L_lambda(5100)/1e44)^B
- constants: A=2.65; B=0.694
- units: 10 lt-days; erg/s
- scatter: see the source
- valid: as above
- source: Kaspi et al. 2005, arXiv:astro-ph/0504484
- locator: Table 3, first object-averaged pair of rows
- planner_read: text
- notes: Columns: N, A_FITEXY, B_FITEXY, scatter %, A_BCES, B_BCES. The row used here is the first of two rows (all measurements).

### kaspi05_t3_hbeta_l5100_fitexy
- quantity: R-L relation, L5100, H-beta lags only, FITEXY
- form: R_BLR/(10 lt-day) = A * (lambda L_lambda(5100)/1e44)^B
- constants: A=2.43; B=0.601
- units: 10 lt-days; erg/s
- scatter: see the source
- valid: as above
- source: Kaspi et al. 2005, arXiv:astro-ph/0504484
- locator: Table 3, first object-averaged pair of rows
- planner_read: text
- notes: Columns: N, A_FITEXY, B_FITEXY, scatter %, A_BCES, B_BCES. The row used here is the first of two rows (all measurements).

### kaspi05_t3_hbeta_l5100_bces
- quantity: R-L relation, L5100, H-beta lags only, BCES
- form: R_BLR/(10 lt-day) = A * (lambda L_lambda(5100)/1e44)^B
- constants: A=2.69; B=0.670
- units: 10 lt-days; erg/s
- scatter: see the source
- valid: as above
- source: Kaspi et al. 2005, arXiv:astro-ph/0504484
- locator: Table 3, first object-averaged pair of rows
- planner_read: text
- notes: Columns: N, A_FITEXY, B_FITEXY, scatter %, A_BCES, B_BCES. The row used here is the first of two rows (all measurements).

### kaspi05_t3_uv1450
- quantity: R-L relation against 1450 A (mean Balmer lags)
- form: R_BLR/(10 lt-day) = A * (L/norm)^B (L = 1450 A; norm 1e44 erg/s for continuum, 1e43 for H-beta)
- constants: see the source
- units: 10 lt-days; erg/s
- scatter: see the source
- valid: as above
- source: Kaspi et al. 2005, arXiv:astro-ph/0504484
- locator: Table 3
- planner_read: text
- notes: Columns: N, A_FITEXY, B_FITEXY, scatter %, A_BCES, B_BCES.

### kaspi05_t3_uv1350
- quantity: R-L relation against 1350 A (mean Balmer lags)
- form: R_BLR/(10 lt-day) = A * (L/norm)^B (L = 1350 A; norm 1e44 erg/s for continuum, 1e43 for H-beta)
- constants: see the source
- units: 10 lt-days; erg/s
- scatter: see the source
- valid: as above
- source: Kaspi et al. 2005, arXiv:astro-ph/0504484
- locator: Table 3
- planner_read: text
- notes: Columns: N, A_FITEXY, B_FITEXY, scatter %, A_BCES, B_BCES.

### kaspi05_t3_lhbeta
- quantity: R-L relation against H-beta luminosity /1e43 (mean Balmer lags)
- form: R_BLR/(10 lt-day) = A * (L/norm)^B (L = H-beta luminosity /1e43; norm 1e44 erg/s for continuum, 1e43 for H-beta)
- constants: see the source
- units: 10 lt-days; erg/s
- scatter: see the source
- valid: as above
- source: Kaspi et al. 2005, arXiv:astro-ph/0504484
- locator: Table 3
- planner_read: text
- notes: Columns: N, A_FITEXY, B_FITEXY, scatter %, A_BCES, B_BCES.

### kaspi21_rl_civ_fitexy
- quantity: C IV BLR radius from L1350
- form: R_BLR/(10 lt-day) = 0.25 * (lambda L_lambda(1350)/1e43 erg/s)^0.45
- constants: A=0.25 (sd 0.05); B=0.45 (sd 0.03)
- units: 10 lt-days; L in 1e43 erg/s
- scatter: intrinsic 58% (Tremaine procedure)
- valid: L1350 ~1e40 to 1e48 erg/s
- source: Kaspi et al. 2021, arXiv:2106.00691
- locator: Eq. 1
- planner_read: text
- notes: H0=70. Pivot is 1e43, not 1e44. Without NGC 4395 the slope is 0.40+/-0.04 (FITEXY), 0.38+/-0.05 (BCES).

### kaspi21_rl_civ_bces
- quantity: C IV BLR radius from L1350, BCES
- form: R_BLR/(10 lt-day) = 0.34 * (lambda L_lambda(1350)/1e43)^0.45
- constants: A=0.34 (sd 0.11); B=0.45 (sd 0.05)
- units: 10 lt-days; erg/s
- scatter: none given
- valid: as above
- source: Kaspi et al. 2021, arXiv:2106.00691
- locator: Eq. 2
- planner_read: text
- notes: H0=70.

### grier19_rl_civ_full
- quantity: C IV BLR radius from L1350, entire sample of significant lags
- form: log(R_BLR/lt-day) = a + b*log(lambda L_lambda(1350)/1e44 erg/s)
- constants: a=1.15 (sd 0.08); b=0.51 (sd 0.05)
- units: lt-days; erg/s
- scatter: intrinsic 0.15 (sd 0.03) dex
- valid: entire sample of significant lags
- source: Grier et al. 2019, arXiv:1904.03199
- locator: Eq. 2 and Section 4.2
- planner_read: text
- notes: LINMIX. H0=70 assumed by SDSS-RM (not re-checked in this paper). The authors say: preliminary relation, not recommended for single-epoch masses.

### grier19_rl_civ_gold
- quantity: C IV BLR radius from L1350, gold sample plus previous measurements
- form: log(R_BLR/lt-day) = a + b*log(lambda L_lambda(1350)/1e44 erg/s)
- constants: a=0.92 (sd 0.08); b=0.52 (sd 0.04)
- units: lt-days; erg/s
- scatter: intrinsic 0.11 (sd 0.04) dex
- valid: gold sample plus previous measurements
- source: Grier et al. 2019, arXiv:1904.03199
- locator: Eq. 2 and Section 4.2
- planner_read: text
- notes: LINMIX. H0=70 assumed by SDSS-RM (not re-checked in this paper). The authors say: preliminary relation, not recommended for single-epoch masses.

### homayouni20_rl_mgii
- quantity: Mg II BLR radius from L3000, gold sample
- form: log(R_BLR/lt-day) = beta + alpha*log(lambda L_lambda(3000)/1e44 erg/s)
- constants: alpha=0.31 (sd +0.09/-0.10); beta (intercept at 1e44): not printed in that normalisation
- units: lt-days; erg/s
- scatter: intrinsic 0.36 dex
- valid: 24 gold-sample SDSS-RM quasars plus 3 earlier lags
- source: Homayouni et al. 2020, arXiv:2005.03663
- locator: Section 5.2, Eq. 2, Table 1
- planner_read: text
- notes: H0=70. SLOPE ONLY is usable: Table 1 prints beta=-11.69 (+7.34/-16.07) with alpha=0.31, which is not the intercept of Eq. 2 as written (it would fit a luminosity in erg/s without the 1e44 pivot). Table 1 gives alpha=0.31+/-0.10.

### shen24_rl_hbeta
- quantity: H-beta rest lag from host-corrected L5100
- form: log(tau_rest/day) = a + b*log(L_5100/1e44)
- constants: a=1.458 (sd 0.038); b=0.41 (sd 0.07)
- units: days; erg/s
- scatter: intrinsic 0.32 dex
- valid: log L 42.87-45.40, N=80
- source: Shen et al. 2024, arXiv:2305.01014
- locator: Table 4
- planner_read: text
- notes: H0=70. A second fit with b fixed at 0.533 gives a=1.445. Pivot of 1e44 per the table note.

### shen24_rl_mgii
- quantity: Mg II rest lag from L3000
- form: log(tau_rest/day) = a + b*log(L_3000/1e45)
- constants: a=2.086 (sd +0.030/-0.031); b=0.31 (sd 0.06)
- units: days; erg/s
- scatter: intrinsic 0.32 dex
- valid: log L 43.58-46.28, N=124
- source: Shen et al. 2024, arXiv:2305.01014
- locator: Table 4
- planner_read: text
- notes: Pivot 1e45.

### shen24_rl_civ
- quantity: C IV rest lag from L1350
- form: log(tau_rest/day) = a + b*log(L_1350/1e45)
- constants: a=1.840 (sd +0.075/-0.073); b=0.32 (sd 0.11)
- units: days; erg/s
- scatter: intrinsic 0.51 dex
- valid: log L 44.22-46.95, N=89
- source: Shen et al. 2024, arXiv:2305.01014
- locator: Table 4
- planner_read: text
- notes: Pivot 1e45.

### shen24_se_hbeta
- quantity: single-epoch mass, H-beta (L5100 host-corrected /1e44)
- form: log(M_SE/M_sun) = alpha*log(L/L0) + beta*log(FWHM_mean/(km/s)) + C
- constants: alpha=0.5; beta=2.0; C=0.85; MCMC C=0.75 (sd 0.05)
- units: km/s; erg/s; M in M_sun
- scatter: intrinsic 0.45 (sd 0.04) dex
- valid: SDSS-RM final sample, N=80
- source: Shen et al. 2024, arXiv:2305.01014
- locator: Eq. 3 (C) and the single-epoch table
- planner_read: text
- notes: alpha and beta fixed; C is the printed default, the value in parentheses is the MCMC fit. L0 = 1e44 (5100) or 1e45 (3000, 1350). FWHM from the mean spectrum.

### shen24_se_mgii
- quantity: single-epoch mass, Mg II (L3000 /1e45)
- form: log(M_SE/M_sun) = alpha*log(L/L0) + beta*log(FWHM_mean/(km/s)) + C
- constants: alpha=0.6; beta=3.0; C=-2.05; MCMC C=-1.97 (sd 0.04)
- units: km/s; erg/s; M in M_sun
- scatter: intrinsic 0.47 (sd 0.03) dex
- valid: SDSS-RM final sample, N=124
- source: Shen et al. 2024, arXiv:2305.01014
- locator: Eq. 4 (C) and the single-epoch table
- planner_read: text
- notes: alpha and beta fixed; C is the printed default, the value in parentheses is the MCMC fit. L0 = 1e44 (5100) or 1e45 (3000, 1350). FWHM from the mean spectrum.

### shen24_se_civ
- quantity: single-epoch mass, C IV (L1350 /1e45)
- form: log(M_SE/M_sun) = alpha*log(L/L0) + beta*log(FWHM_mean/(km/s)) + C
- constants: alpha=0.5; beta=2.0; C=1.40; MCMC C=1.31 (sd 0.06)
- units: km/s; erg/s; M in M_sun
- scatter: intrinsic 0.58 (sd +0.05/-0.04) dex
- valid: SDSS-RM final sample, N=88
- source: Shen et al. 2024, arXiv:2305.01014
- locator: Eq. 5 (C) and the single-epoch table
- planner_read: text
- notes: alpha and beta fixed; C is the printed default, the value in parentheses is the MCMC fit. L0 = 1e44 (5100) or 1e45 (3000, 1350). FWHM from the mean spectrum.

### duwang19_rl_rfe
- quantity: H-beta BLR radius with iron-strength term
- form: log(R_Hbeta/lt-day) = alpha + beta*log(L_5100/1e44) + gamma*R_Fe; R_Fe = F(FeII 4434-4684)/F(Hbeta)
- constants: alpha=1.65 (sd 0.06); beta=0.45 (sd 0.03); gamma=-0.35 (sd 0.08)
- units: lt-days; erg/s; R_Fe dimensionless
- scatter: 0.196 dex
- valid: reverberation AGN with R_Fe
- source: Du & Wang 2019, arXiv:1909.06735
- locator: Eqs. 5 and 6
- planner_read: text
- notes: H0=67, Omega_L=0.68, Omega_m=0.32. Bootstrap uncertainties.

### duwang19_residual_rfe
- quantity: deviation from the R-L relation against R_Fe
- form: Delta R_Hbeta = -0.42*R_Fe + 0.17 ; Delta R = log(R_Hbeta/R_Hbeta,R-L)
- constants: -0.42 (sd 0.06); 0.17 (sd 0.05)
- units: dex
- scatter: none given
- valid: as above
- source: Du & Wang 2019, arXiv:1909.06735
- locator: Eq. 4
- planner_read: text
- notes: H0=67.

### woo24_samp_rl_case1
- quantity: H-beta R-L relation (SAMP) case1
- form: log(R_BLR/lt-day) = K + alpha*log(lambda L_lambda(5100)/1e44)
- constants: alpha=0.402 (sd +0.020/-0.022); K=1.405 (sd +0.018/-0.023)
- units: lt-days; erg/s
- scatter: intrinsic 0.232 (sd 0.013) dex
- valid: Case 1: 240 AGN (SAMP+literature); Case 2: 24 SAMP + 23 LAMP
- source: Woo et al. 2024, arXiv:2311.15518
- locator: Table 7
- planner_read: text
- notes: H0=72, Omega_m=0.3.

### woo24_samp_rl_case2
- quantity: H-beta R-L relation (SAMP) case2
- form: log(R_BLR/lt-day) = K + alpha*log(lambda L_lambda(5100)/1e44)
- constants: alpha=0.444 (sd +0.036/-0.035); K=1.401 (sd 0.034)
- units: lt-days; erg/s
- scatter: intrinsic 0.177 (sd 0.028) dex
- valid: Case 1: 240 AGN (SAMP+literature); Case 2: 24 SAMP + 23 LAMP
- source: Woo et al. 2024, arXiv:2311.15518
- locator: Table 7
- planner_read: text
- notes: H0=72, Omega_m=0.3.

### onken04_f
- quantity: virial factor (sigma_line)
- form: M_BH = f * VP
- constants: <f>=5.5 (sd 1.9) with the Ferrarese 2002 slope; <f>=5.5 (sd 1.7) with the Tremaine 2002 slope; log<f>=0.74
- units: dimensionless; sigma_line
- scatter: see constants
- valid: reverberation AGN against the quiescent M-sigma relation
- source: Onken et al. 2004, arXiv:astro-ph/0407297
- locator: Section 3
- planner_read: text
- notes: Slope fixed, mean f found. Applies to line dispersion only, not FWHM.

### woo10_f
- quantity: virial factor (sigma_line)
- form: M_BH = f * VP
- constants: log f=0.72 (sd +0.09/-0.10) (f=5.2), Gultekin 2009 M-sigma
- units: dimensionless; sigma_line
- scatter: intrinsic 0.44 (sd 0.07) dex
- valid: reverberation AGN against the quiescent M-sigma relation
- source: Woo et al. 2010, arXiv:1004.0252
- locator: Section on the virial coefficient
- planner_read: text, but a table or figure value is not in the lines that the planner kept: 5.2
- notes: Intrinsic scatter 0.44+/-0.07 dex. With Ferrarese & Ford 2005 log f=0.71+/-0.10. f=5.2+/-1.2 is how Woo 2013 and Graham 2011 quote it.

### woo13_f_agn
- quantity: virial factor (sigma_line)
- form: M_BH = f * VP
- constants: log f=0.71 (sd 0.11); f=5.1 (sd +1.5/-1.1); intrinsic scatter 0.49 (sd 0.05)
- units: dimensionless; sigma_line
- scatter: intrinsic 0.49 dex
- valid: reverberation AGN against the quiescent M-sigma relation
- source: Woo et al. 2013, arXiv:1305.2946
- locator: Section 4.3
- planner_read: text
- notes: FITEXY, log f = alpha_quiescent - alpha_AGN. VP uses sigma_line^2 R_BLR/G.

### woo13_f_joint
- quantity: virial factor (sigma_line)
- form: M_BH = f * VP
- constants: log f=0.77 (sd 0.13); f=5.9 (sd +2.1/-1.5) (modified FITEXY, joint fit)
- units: dimensionless; sigma_line
- scatter: see constants
- valid: reverberation AGN against the quiescent M-sigma relation
- source: Woo et al. 2013, arXiv:1305.2946
- locator: Section 4.3
- planner_read: text
- notes: Joint fit of quiescent and active samples. A second method in the paper gives log f=0.79+/-0.13.

### graham11_f_optimal
- quantity: virial factor (sigma_line)
- form: M_BH = f * VP
- constants: f=2.8 (sd +0.7/-0.5); 2.6 (+0.6/-0.4) without NGC 5548
- units: dimensionless; sigma_line
- scatter: see constants
- valid: reverberation AGN against the quiescent M-sigma relation
- source: Graham et al. 2011, arXiv:1007.3834
- locator: Conclusions
- planner_read: text
- notes: The abstract value; regressions of the non-barred galaxies; authors call it an upper limit.

### graham11_f_eq1
- quantity: virial factor (sigma_line)
- form: M_BH = f * VP
- constants: f=3.8 (sd +0.7/-0.6); 3.6 without NGC 5548
- units: dimensionless; sigma_line
- scatter: see constants
- valid: reverberation AGN against the quiescent M-sigma relation
- source: Graham et al. 2011, arXiv:1007.3834
- locator: Section with Figure 4a
- planner_read: text
- notes: Uses the paper Eq. 1 M-sigma relation.

### grier13_f
- quantity: virial factor (sigma_line (rms spectrum))
- form: M_BH = f * VP
- constants: <f>=4.31 (sd 1.05)
- units: dimensionless; sigma_line (rms spectrum)
- scatter: see constants
- valid: reverberation AGN against the quiescent M-sigma relation
- source: Grier et al. 2013, arXiv:1305.2447
- locator: Abstract
- planner_read: text
- notes: Line dispersion of the rms H-beta spectrum (virial product table column sigma_line (rms)). This is the f behind eps=1.075.

### batiste17_f
- quantity: virial factor (line width of the AGN database virial products (paper text does not say sigma or FWHM))
- form: M_BH = f * VP
- constants: f=4.82 (sd 1.67)
- units: dimensionless; line width of the AGN database virial products (paper text does not say sigma or FWHM)
- scatter: see constants
- valid: reverberation AGN against the quiescent M-sigma relation
- source: Batiste et al. 2017, arXiv:1612.02815
- locator: Summary (ii)
- planner_read: text
- notes: Spatially resolved sigma_star. VPs come from the AGN Black Hole Mass Database, whose default is sigma_line (see bentzkatz15_f); that link is an inference.

### hokim14_f_classical
- quantity: virial factor (sigma_line (rms H-beta))
- form: M_BH = f * VP
- constants: f=6.3 (sd 1.5) classical bulges and ellipticals
- units: dimensionless; sigma_line (rms H-beta)
- scatter: see constants
- valid: classical bulges and ellipticals
- source: Ho & Kim 2014, arXiv:1406.6137
- locator: Abstract
- planner_read: text
- notes: Zero point fit with the Kormendy & Ho slopes fixed. FITEXY as modified by Tremaine.

### hokim14_f_pseudo
- quantity: virial factor (sigma_line (rms H-beta))
- form: M_BH = f * VP
- constants: f=3.2 (sd 0.7) pseudobulges
- units: dimensionless; sigma_line (rms H-beta)
- scatter: see constants
- valid: pseudobulges
- source: Ho & Kim 2014, arXiv:1406.6137
- locator: Abstract
- planner_read: text
- notes: As above.

### mejia18_f_fwhm
- quantity: virial factor that depends on the line FWHM
- form: f = (FWHM_obs(line)/4550 km/s)^(-1.17) for H-beta (table has other lines)
- constants: FWHM0=4550 (sd 1000) km/s; beta=-1.17 (sd 0.11) (H-beta); Mg II: 3200 (sd 800), -1.21 (sd 0.24)
- units: km/s
- scatter: see paper
- valid: accretion-disc-based masses
- source: Mejia-Restrepo et al. 2018, arXiv:1709.05345
- locator: Table (f against FWHM) rows H-beta, Mg II
- planner_read: text
- notes: The C IV row (5650 +/- 3000) is in the same table; its exponent was not recorded.

### shen24_f
- quantity: mean virial factor from dynamical-modelling masses
- form: log M = log f + log VP
- constants: <log f>=0.62 (sd 0.07); intrinsic dispersion 0.31 (sd 0.07) dex
- units: sigma_line,rms
- scatter: 0.31 dex intrinsic
- valid: 30 low-z RM AGN
- source: Shen et al. 2024, arXiv:2305.01014
- locator: Summary
- planner_read: text
- notes: The HTML drops the angle brackets around log f.

### gultekin19_fp_xray_inverse
- quantity: X-ray luminosity from mass and radio luminosity (separate regression)
- form: X = 0.58 - 0.59*mu + 0.99*R ; symbols as in gultekin19_fp_mass
- constants: 0.58 (sd 0.23); -0.59 (sd 0.15); 0.99 (sd +0.12/-0.13)
- units: erg/s; M_sun
- scatter: see paper
- valid: as gultekin19_fp_mass
- source: Gultekin et al. 2019, arXiv:1901.02530
- locator: Text with the X form
- planner_read: text
- notes: A separate fit with X as dependent variable, not the algebraic inverse of Eq. 8.

### tremaine02_msigma
- quantity: M-sigma relation
- form: log(M/M_sun) = alpha + beta*log(sigma/200 km/s)
- constants: alpha=8.13 (sd 0.06); beta=4.02 (sd 0.32)
- units: sigma km/s; M in M_sun
- scatter: intrinsic dispersion no larger than 0.3 dex
- valid: 31 galaxies
- source: Tremaine et al. 2002, arXiv:astro-ph/0203468
- locator: Eq. 19
- planner_read: text
- notes: Symmetrized chi^2 (Tremaine/FITEXY type) regression. sigma = luminosity-weighted within effective radius (sigma_e).

### gultekin09_msigma_all
- quantity: M-sigma, Full sample
- form: log(M/M_sun) = alpha + beta*log(sigma_e/200 km/s)
- constants: alpha=8.12 (sd 0.08); beta=4.24 (sd 0.41); eps0=0.44 (sd 0.06)
- units: km/s; M in M_sun
- scatter: intrinsic rms 0.44 (sd 0.06) dex
- valid: Full sample, N=49 + 18 limits
- source: Gultekin et al. 2009, arXiv:0903.4897
- locator: Table of fits and Eq. 7
- planner_read: text
- notes: Maximum likelihood with intrinsic scatter, y = log M; H0=70.

### gultekin09_msigma_early
- quantity: M-sigma, Early type
- form: log(M/M_sun) = alpha + beta*log(sigma_e/200 km/s)
- constants: alpha=8.22 (sd 0.073); beta=3.86 (sd 0.380); eps0=0.35 (sd 0.031)
- units: km/s; M in M_sun
- scatter: intrinsic rms 0.35 (sd 0.031) dex
- valid: Early type, N=38
- source: Gultekin et al. 2009, arXiv:0903.4897
- locator: Table of fits
- planner_read: text
- notes: Maximum likelihood with intrinsic scatter, y = log M; H0=70.

### gultekin09_msigma_late
- quantity: M-sigma, Late type
- form: log(M/M_sun) = alpha + beta*log(sigma_e/200 km/s)
- constants: alpha=7.95 (sd 0.286); beta=4.58 (sd 1.583); eps0=0.56 (sd 0.141)
- units: km/s; M in M_sun
- scatter: intrinsic rms 0.56 (sd 0.141) dex
- valid: Late type, N=11
- source: Gultekin et al. 2009, arXiv:0903.4897
- locator: Table of fits
- planner_read: text
- notes: Maximum likelihood with intrinsic scatter, y = log M; H0=70.

### gultekin09_msigma_ellipticals
- quantity: M-sigma, ellipticals
- form: log(M/M_sun) = 8.23 + 3.96*log(sigma_e/200)
- constants: alpha=8.23 (sd 0.08); beta=3.96 (sd 0.42); eps0=0.31 (sd 0.06)
- units: km/s; M in M_sun
- scatter: intrinsic 0.31 dex
- valid: ellipticals
- source: Gultekin et al. 2009, arXiv:0903.4897
- locator: Abstract
- planner_read: text
- notes: Maximum likelihood with intrinsic scatter, y = log M; H0=70.

### gultekin09_ml_v
- quantity: M-L relation (V band bulge luminosity)
- form: log(M/M_sun) = 8.95 + 1.11*log(L_V/1e11 L_sun,V)
- constants: alpha=8.95 (sd 0.11); beta=1.11 (sd 0.18); eps0=0.38 (sd 0.09)
- units: L_sun,V; M in M_sun
- scatter: intrinsic 0.38 dex
- valid: early-type galaxies only
- source: Gultekin et al. 2009, arXiv:0903.4897
- locator: Eq. 5 (Eq. 8)
- planner_read: text
- notes: Maximum likelihood with intrinsic scatter, y = log M; H0=70. Upper limits not used in this fit.

### mm13_msigma_all
- quantity: M-sigma, all galaxies
- form: log(M/M_sun) = alpha + beta*log(sigma/200 km/s)
- constants: alpha=8.32 (sd 0.05); beta=5.64 (sd 0.32); eps0=0.38; N=72
- units: km/s, L_sun,V or M_sun as in the form; M in M_sun
- scatter: intrinsic 0.38 dex
- valid: M-sigma, all galaxies
- source: McConnell & Ma 2013, arXiv:1211.2816
- locator: Table 2
- planner_read: text
- notes: MPFITEXY, y = log M. H0=70. LINMIX_ERR gives 8.31+/-0.06, 5.67+/-0.33, 0.40+/-0.04.

### mm13_msigma_early
- quantity: M-sigma, early type
- form: log(M/M_sun) = alpha + beta*log(sigma/200 km/s)
- constants: alpha=8.39 (sd 0.06); beta=5.20 (sd 0.36); eps0=0.34; N=53
- units: km/s, L_sun,V or M_sun as in the form; M in M_sun
- scatter: intrinsic 0.34 dex
- valid: M-sigma, early type
- source: McConnell & Ma 2013, arXiv:1211.2816
- locator: Table 2
- planner_read: text
- notes: MPFITEXY, y = log M. H0=70.

### mm13_msigma_late
- quantity: M-sigma, late type
- form: log(M/M_sun) = alpha + beta*log(sigma/200 km/s)
- constants: alpha=8.07 (sd 0.21); beta=5.06 (sd 1.16); eps0=0.46; N=19
- units: km/s, L_sun,V or M_sun as in the form; M in M_sun
- scatter: intrinsic 0.46 dex
- valid: M-sigma, late type
- source: McConnell & Ma 2013, arXiv:1211.2816
- locator: Table 2
- planner_read: text
- notes: MPFITEXY, y = log M. H0=70.

### mm13_ml_early
- quantity: M-L_V, early type
- form: log(M/M_sun) = alpha + beta*log(L_V/1e11 L_sun)
- constants: alpha=9.23 (sd 0.10); beta=1.11 (sd 0.13); eps0=0.49; N=44
- units: km/s, L_sun,V or M_sun as in the form; M in M_sun
- scatter: intrinsic 0.49 dex
- valid: M-L_V, early type
- source: McConnell & Ma 2013, arXiv:1211.2816
- locator: Table 2
- planner_read: text
- notes: MPFITEXY, y = log M. H0=70. LINMIX_ERR gives 9.23+/-0.10, 1.11+/-0.14, 0.52.

### mm13_mbulge_dyn
- quantity: M-M_bulge, dynamical masses
- form: log(M/M_sun) = alpha + beta*log(M_bulge/1e11 M_sun)
- constants: alpha=8.46 (sd 0.08); beta=1.05 (sd 0.11); eps0=0.34; N=35
- units: km/s, L_sun,V or M_sun as in the form; M in M_sun
- scatter: intrinsic 0.34 dex
- valid: M-M_bulge, dynamical masses
- source: McConnell & Ma 2013, arXiv:1211.2816
- locator: Table 2
- planner_read: text
- notes: MPFITEXY, y = log M. H0=70. No early/late split is given for M_bulge; early-type only sample is used.

### mm13_mbulge_stellar
- quantity: M-M_bulge, stellar masses
- form: log(M/M_sun) = alpha + beta*log(M_bulge/1e11 M_sun)
- constants: alpha=8.56 (sd 0.10); beta=1.34 (sd 0.15); eps0=0.17; N=18
- units: km/s, L_sun,V or M_sun as in the form; M in M_sun
- scatter: intrinsic 0.17 dex
- valid: M-M_bulge, stellar masses
- source: McConnell & Ma 2013, arXiv:1211.2816
- locator: Table 2
- planner_read: text
- notes: MPFITEXY, y = log M. H0=70. No early/late split is given for M_bulge; early-type only sample is used.

### kh13_msigma
- quantity: M-sigma
- form: M/1e9 M_sun = 0.309 * (sigma/200 km/s)^4.38 ; log form: log(M/1e9) = -0.510 + 4.377 log(sigma/200)
- constants: A=0.309 (sd +0.037/-0.033); beta=4.38 (sd 0.29); log form: -0.510 (sd 0.049), 4.377 (sd 0.290)
- units: km/s; M in M_sun
- scatter: intrinsic 0.29 dex
- valid: classical bulges and ellipticals
- source: Kormendy & Ho 2013, arXiv:1304.7762
- locator: Section 6.6, physical form of Eq. 3
- planner_read: text
- notes: arXiv copy (not the journal copy). Classical bulges and ellipticals only; pseudobulges, monsters and some objects omitted. Symmetric least squares (Tremaine et al. 2002). H0=70.5.

### kh13_mlk
- quantity: M-L_K,bulge
- form: M/1e9 M_sun = 0.542 * (L_K,bulge/1e11 L_K,sun)^1.21
- constants: A=0.542 (sd +0.069/-0.061); beta=1.21 (sd 0.09)
- units: L_K,sun; M in M_sun
- scatter: intrinsic 0.31 dex
- valid: classical bulges and ellipticals
- source: Kormendy & Ho 2013, arXiv:1304.7762
- locator: Section 6.6, physical form of Eq. 2
- planner_read: text
- notes: arXiv copy (not the journal copy). Classical bulges and ellipticals only; pseudobulges, monsters and some objects omitted. Symmetric least squares (Tremaine et al. 2002). H0=70.5.

### kh13_mbulge
- quantity: M-M_bulge
- form: M/1e9 M_sun = 0.49 * (M_bulge/1e11 M_sun)^1.16
- constants: A=0.49 (sd +0.06/-0.05); beta=1.16 (sd 0.08)
- units: M_sun
- scatter: intrinsic 0.29 dex
- valid: classical bulges and ellipticals; monsters, ionized-gas-only masses of NGC 4459/4596 omitted
- source: Kormendy & Ho 2013, arXiv:1304.7762
- locator: Section 6.6.1
- planner_read: text
- notes: arXiv copy (not the journal copy). Classical bulges and ellipticals only; pseudobulges, monsters and some objects omitted. Symmetric least squares (Tremaine et al. 2002). H0=70.5. Bulge masses from a K-band M/L calibration of the paper (Eqs. 8, 9 average), tied to dynamical mass-to-light ratios.

### hr04_mbulge
- quantity: M-M_bulge
- form: log(M/M_sun) = 8.20 + 1.12*log(M_bulge/1e11 M_sun)
- constants: alpha=8.20 (sd 0.10); beta=1.12 (sd 0.06)
- units: M_sun
- scatter: observed <~0.30 dex; intrinsic 0.3 dex assumed in the fit
- valid: 30 galaxies
- source: Haring & Rix 2004, arXiv:astro-ph/0402376
- locator: Section 4 equation
- planner_read: text
- notes: Bivariate fit with errors on both variables (see the paper section 4 for the estimator). H0=70 for distances without other measurements. Bulge masses from Jeans modelling.

### gsh20_msigma_all_nolim
- quantity: M-sigma, All, no limits
- form: log(M/M_sun) = alpha + beta*log(sigma/160 km/s)
- constants: alpha=7.88 (sd 0.05); beta=4.34 (sd 0.24); eps=0.53 (sd 0.04)
- units: km/s or M_sun; M in M_sun
- scatter: intrinsic 0.53 (sd 0.04) dex
- valid: All, no limits
- source: Greene, Strader & Ho 2020, arXiv:1911.09678
- locator: Supplemental Table 9
- planner_read: text
- notes: The late-type no-limit fits are flattened by selection (paper text). Regression method: not recorded from the text.

### gsh20_msigma_all_lim
- quantity: M-sigma, All, limits
- form: log(M/M_sun) = alpha + beta*log(sigma/160 km/s)
- constants: alpha=7.87 (sd 0.06); beta=4.55 (sd 0.23); eps=0.55 (sd 0.04)
- units: km/s or M_sun; M in M_sun
- scatter: intrinsic 0.55 (sd 0.04) dex
- valid: All, limits (upper limits included)
- source: Greene, Strader & Ho 2020, arXiv:1911.09678
- locator: Supplemental Table 9
- planner_read: text
- notes: The late-type no-limit fits are flattened by selection (paper text). Regression method: not recorded from the text.

### gsh20_msigma_early
- quantity: M-sigma, Early
- form: log(M/M_sun) = alpha + beta*log(sigma/160 km/s)
- constants: alpha=8.03 (sd 0.06); beta=4.24 (sd 0.25); eps=0.43 (sd 0.04)
- units: km/s or M_sun; M in M_sun
- scatter: intrinsic 0.43 (sd 0.04) dex
- valid: Early
- source: Greene, Strader & Ho 2020, arXiv:1911.09678
- locator: Supplemental Table 9
- planner_read: text
- notes: The late-type no-limit fits are flattened by selection (paper text). Regression method: not recorded from the text.

### gsh20_msigma_late_nolim
- quantity: M-sigma, Late, no limits
- form: log(M/M_sun) = alpha + beta*log(sigma/160 km/s)
- constants: alpha=7.40 (sd 0.10); beta=2.54 (sd 0.50); eps=0.50 (sd 0.07)
- units: km/s or M_sun; M in M_sun
- scatter: intrinsic 0.50 (sd 0.07) dex
- valid: Late, no limits
- source: Greene, Strader & Ho 2020, arXiv:1911.09678
- locator: Supplemental Table 9
- planner_read: text
- notes: The late-type no-limit fits are flattened by selection (paper text). Regression method: not recorded from the text.

### gsh20_msigma_late_lim
- quantity: M-sigma, Late, limits
- form: log(M/M_sun) = alpha + beta*log(sigma/160 km/s)
- constants: alpha=7.44 (sd 0.12); beta=3.61 (sd 0.50); eps=0.58 (sd 0.09)
- units: km/s or M_sun; M in M_sun
- scatter: intrinsic 0.58 (sd 0.09) dex
- valid: Late, limits (upper limits included)
- source: Greene, Strader & Ho 2020, arXiv:1911.09678
- locator: Supplemental Table 9
- planner_read: text
- notes: The late-type no-limit fits are flattened by selection (paper text). Regression method: not recorded from the text.

### gsh20_mstar_all_nolim
- quantity: M-M_star (total), All, no limits
- form: log(M/M_sun) = alpha + beta*log(M_star/3e10 M_sun)
- constants: alpha=7.56 (sd 0.09); beta=1.39 (sd 0.13); eps=0.79 (sd 0.05)
- units: km/s or M_sun; M in M_sun
- scatter: intrinsic 0.79 (sd 0.05) dex
- valid: All, no limits
- source: Greene, Strader & Ho 2020, arXiv:1911.09678
- locator: Supplemental Table 9
- planner_read: text
- notes: The late-type no-limit fits are flattened by selection (paper text). Regression method: not recorded from the text.

### gsh20_mstar_all_lim
- quantity: M-M_star (total), All, limits
- form: log(M/M_sun) = alpha + beta*log(M_star/3e10 M_sun)
- constants: alpha=7.43 (sd 0.09); beta=1.61 (sd 0.12); eps=0.81 (sd 0.06)
- units: km/s or M_sun; M in M_sun
- scatter: intrinsic 0.81 (sd 0.06) dex
- valid: All, limits (upper limits included)
- source: Greene, Strader & Ho 2020, arXiv:1911.09678
- locator: Supplemental Table 9
- planner_read: text
- notes: The late-type no-limit fits are flattened by selection (paper text). Regression method: not recorded from the text.

### gsh20_mstar_early
- quantity: M-M_star (total), Early
- form: log(M/M_sun) = alpha + beta*log(M_star/3e10 M_sun)
- constants: alpha=7.89 (sd 0.09); beta=1.33 (sd 0.12); eps=0.65 (sd 0.05)
- units: km/s or M_sun; M in M_sun
- scatter: intrinsic 0.65 (sd 0.05) dex
- valid: Early
- source: Greene, Strader & Ho 2020, arXiv:1911.09678
- locator: Supplemental Table 9
- planner_read: text
- notes: The late-type no-limit fits are flattened by selection (paper text). Regression method: not recorded from the text.

### gsh20_mstar_late_nolim
- quantity: M-M_star (total), Late, no limits
- form: log(M/M_sun) = alpha + beta*log(M_star/3e10 M_sun)
- constants: alpha=6.94 (sd 0.13); beta=0.98 (sd 0.27); eps=0.60 (sd 0.08)
- units: km/s or M_sun; M in M_sun
- scatter: intrinsic 0.60 (sd 0.08) dex
- valid: Late, no limits
- source: Greene, Strader & Ho 2020, arXiv:1911.09678
- locator: Supplemental Table 9
- planner_read: text
- notes: The late-type no-limit fits are flattened by selection (paper text). Regression method: not recorded from the text.

### gsh20_mstar_late_lim
- quantity: M-M_star (total), Late, limits
- form: log(M/M_sun) = alpha + beta*log(M_star/3e10 M_sun)
- constants: alpha=6.70 (sd 0.13); beta=1.61 (sd 0.24); eps=0.65 (sd 0.09)
- units: km/s or M_sun; M in M_sun
- scatter: intrinsic 0.65 (sd 0.09) dex
- valid: Late, limits (upper limits included)
- source: Greene, Strader & Ho 2020, arXiv:1911.09678
- locator: Supplemental Table 9
- planner_read: text
- notes: The late-type no-limit fits are flattened by selection (paper text). Regression method: not recorded from the text.

### saglia16_msigma_all
- quantity: M-sigma, sample All
- form: log(M/M_sun) = a*log(sigma/(km/s)) + ZP
- constants: a=5.246 (sd 0.274); ZP=-3.77 (sd 0.631); eps=0.417 (sd 0.037); N=96
- units: km/s or M_sun; no pivot; M in M_sun
- scatter: intrinsic 0.417 (sd 0.037) dex
- valid: All
- source: Saglia et al. 2016, arXiv:1601.00974
- locator: Table 11
- planner_read: text
- notes: Bayesian likelihood regression of the paper. No pivot: ZP and a are strongly correlated.

### saglia16_msigma_classical
- quantity: M-sigma, sample CorePowerEClass
- form: log(M/M_sun) = a*log(sigma/(km/s)) + ZP
- constants: a=4.546 (sd 0.33); ZP=-2.03 (sd 0.78); eps=0.348 (sd 0.037); N=71
- units: km/s or M_sun; no pivot; M in M_sun
- scatter: intrinsic 0.348 (sd 0.037) dex
- valid: CorePowerEClass = core and power-law ellipticals plus classical bulges, without NGC 4486b
- source: Saglia et al. 2016, arXiv:1601.00974
- locator: Table 11
- planner_read: text
- notes: Bayesian likelihood regression of the paper. No pivot: ZP and a are strongly correlated.

### saglia16_mbulge_all
- quantity: M-M_bulge, sample All
- form: log(M/M_sun) = a*log(M_bulge/M_sun) + ZP
- constants: a=0.962 (sd 0.066); ZP=-2.099 (sd 0.716); eps=0.535 (sd 0.044); N=96
- units: km/s or M_sun; no pivot; M in M_sun
- scatter: intrinsic 0.535 (sd 0.044) dex
- valid: All
- source: Saglia et al. 2016, arXiv:1601.00974
- locator: Table 11
- planner_read: text
- notes: Bayesian likelihood regression of the paper. No pivot: ZP and a are strongly correlated.

### saglia16_mbulge_classical
- quantity: M-M_bulge, sample CorePowerEClass
- form: log(M/M_sun) = a*log(M_bulge/M_sun) + ZP
- constants: a=0.885 (sd 0.08); ZP=-1.155 (sd 0.887); eps=0.424 (sd 0.043); N=71
- units: km/s or M_sun; no pivot; M in M_sun
- scatter: intrinsic 0.424 (sd 0.043) dex
- valid: CorePowerEClass = core and power-law ellipticals plus classical bulges, without NGC 4486b
- source: Saglia et al. 2016, arXiv:1601.00974
- locator: Table 11
- planner_read: text
- notes: Bayesian likelihood regression of the paper. No pivot: ZP and a are strongly correlated.

### vdbosch16_msigma
- quantity: M-sigma
- form: log(M/M_sun) = 8.32 + 5.35*log(sigma_e/200 km/s)
- constants: alpha=8.32 (sd 0.04); beta=5.35 (sd 0.23); eps=0.49 (sd 0.03)
- units: km/s; M in M_sun
- scatter: intrinsic 0.49 (sd 0.03) dex
- valid: compiled sample including upper limits
- source: van den Bosch 2016, arXiv:1606.01246
- locator: Eq. 2
- planner_read: text
- notes: H0=70 in the paper.

### mhd03_fp
- quantity: fundamental plane of black hole activity
- form: log L_R = 0.60*log L_X + 0.78*log M + 7.33
- constants: xi_RX=0.60 (sd 0.11); xi_RM=0.78 (sd +0.11/-0.09); b_R=7.33 (sd +4.05/-4.07)
- units: L_R = nu L_nu at 5 GHz, L_X 2-10 keV, erg/s; M in M_sun
- scatter: sigma_R=0.88 dex
- valid: Galactic black holes and supermassive black holes
- source: Merloni, Heinz & Di Matteo 2003, arXiv:astro-ph/0305261
- locator: Eq. 5
- planner_read: text
- notes: H0=75. y = L_R: do not invert algebraically to predict M.

### gultekin19_fp_mass
- quantity: black hole mass from radio and X-ray luminosity
- form: mu = 0.55 + 1.09*R - 0.59*X ; mu=log(M/1e8 M_sun), R=log(L_R/1e38 erg/s) 5 GHz, X=log(L_X/1e40 erg/s) 2-10 keV
- constants: mu0=0.55 (sd 0.22); xi_R=1.09 (sd 0.10); xi_X=-0.59 (sd +0.16/-0.15)
- units: erg/s; M_sun
- scatter: ln eps_mu = -0.04 (sd +0.14/-0.13): natural log of the Gaussian intrinsic scatter in log mass
- valid: active galaxies and X-ray binaries of the paper
- source: Gultekin et al. 2019, arXiv:1901.02530
- locator: Eq. 8
- planner_read: text
- notes: Eq. 9 (weighted variant) gives 0.53, 1.08, -0.56.
