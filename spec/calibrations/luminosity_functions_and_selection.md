# Planner records: luminosity functions and selection

The rules for this file are in `spec/calibrations/README.md`. A record gives what the planner read.
It is not yet a value of the library: a task reads the source again before it uses a record.

### macleod2016_photometric_preselection
- quantity: changing-look photometric pre-selection
- form: |delta g| > 1 mag
- constants: 1 mag
- units: g magnitudes
- scatter: none given
- valid: not stated
- source: MacLeod et al. 2016, arXiv:1509.08393
- locator: Abstract
- planner_read: text

### zeltyn2024_line_change
- quantity: changing-look line variability criterion
- form: C(line) = F2/F1 - D(F2/F1), F2 the higher of the two fluxes, D = 1 sigma error of the ratio (Eq. 1); candidate if max over pairs C > 2 (Eq. 2)
- constants: threshold 2
- units: any consistent units
- scatter: none given
- valid: not stated
- source: Zeltyn et al. 2024, arXiv:2401.01933
- locator: Eq. 1, 2
- planner_read: text

### guo2024_cl_parameters
- quantity: changing-look parameters (DESI)
- form: N_sigma = (f_bright - f_dim)/sqrt(s_bright^2 + s_dim^2) (Eq. 1) > 3; R = (F_bright - F_dim)/F_dim; for H-beta scaled by [O III]: R = (F_bright,Hb/F_bright,[OIII])/(F_dim,Hb/F_dim,[OIII]) - 1; R > 1.5 criterion; a third parameter F_sigma,dim
- constants: N_sigma > 3; R > 1.5
- units: any consistent units
- scatter: none given
- valid: not stated
- source: Guo et al. 2024, arXiv:2307.08289
- locator: Eq. 1-3 and selection section
- planner_read: text, but a table or figure value is not in the lines that the planner kept: 1.5
- notes: The restriction on F_sigma,dim is cut in the text file at "<";

### page2000_binned_lf
- quantity: binned luminosity function estimator and its error
- form: phi_est = N / int_(Lmin)^(Lmax) int_(zmin)^(zmax(L)) (dV/dz) dz dL (Eq. 5); delta phi = delta N / same integral (Eq. 6), delta N from Poisson (or Gaussian) statistics; zmax(L) = highest z in the bin at which an object of L is still detectable
- constants: none
- units: per comoving volume per unit luminosity (or magnitude)
- scatter: none given
- valid: not stated
- source: Page & Carrera 2000, "An improved method of constructing binned luminosity functions", arXiv:astro-ph/9909434
- locator: Eq. 5, 6
- planner_read: text
- notes: With several survey areas the volume integral is the sum over areas. Recommended over 1/Va for bins cut by the flux limit.

### page2000_one_over_va
- quantity: 1/Va estimator and its error as stated by Page & Carrera
- form: phi_1/Va(L,z) = (1/Delta L) sum_i 1/Va(i); delta phi = (1/Delta L) sqrt( sum_i (1/Va(i))^2 ) (Eq. 7); Va(i) = volume in which object i could have been detected and stayed in the redshift bin (Schmidt 1968; multiple flux limits: Avni & Bahcall 1980)
- constants: none
- units: any consistent units
- scatter: none given
- valid: not stated
- source: Page & Carrera 2000, "An improved method of constructing binned luminosity functions", arXiv:astro-ph/9909434
- locator: Section 2.2, Eq. 7
- planner_read: text

### schmidt1968_v_vmax
- quantity: V/Vmax test for uniformity
- form: for each object: V = volume to its redshift, Vmax = volume to the largest redshift at which it stays in the sample; for a uniform population V/Vmax is uniform on [0,1], so <V/Vmax> = 1/2; standard error of the mean = 1/sqrt(12 N)
- constants: none
- units: any consistent units
- scatter: none given
- valid: not stated
- source: Schmidt 1968, ApJ 151, 393 (bibcode 1968ApJ...151..393S), Section VI
- locator: page with "The following method for testing uniformity"
- planner_read: page image (one reading; needs the reading of the task)
- notes: The 1/sqrt(12N) error is from Johnston 2011 (arXiv:1106.2039) Section 5.2, which writes it as 1/(12N)^(1/2); it is also the exact standard error of a uniform mean.

### johnston2011_v_vmax_error
- quantity: uncertainty of <V/Vmax>
- form: sigma = 1/(12 N)^(1/2)
- constants: none
- units: any consistent units
- scatter: none given
- valid: not stated
- source: Johnston 2011, "Shedding light on the galaxy luminosity function", arXiv:1106.2039
- locator: Section 5.2
- planner_read: text

### avni1980_coherent_va
- quantity: coherent combination of samples (Ve/Va)
- form: two samples with solid angles O_BC, O_D (deeper area split off): Va(F_i) = (O_BC/4pi) V[zmax_B(F_i)] + (O_D/4pi) V[zmax_D(F_i)]; Ve(z_i,F_i) = ((O_BC+O_D)/4pi) V(z_i) if z_i <= zmax_B(F_i), else (O_BC/4pi) V[zmax_B(F_i)] + (O_D/4pi) V(z_i); test <Ve/Va> = (1/N_T) sum Ve/Va; V = density-weighted full-sky volume
- constants: none
- units: any consistent units
- scatter: none given
- valid: not stated
- source: Avni & Bahcall 1980, ApJ 235, 694, as stated by Johnston 2011 (review), arXiv:1106.2039
- locator: Eq. 56, 57 and the mean after them
- planner_read: text
- notes: In general: each object is given the sum over all surveys of area times the volume in which that survey could detect it.

### avni1980_coherent_definition
- quantity: coherent Ve/Va as defined by the original paper
- form: Ve/Va = volume enclosed by an object within the coherent sample divided by the volume available to it within the coherent sample
- constants: none
- units: any consistent units
- scatter: none given
- valid: not stated
- source: Avni & Bahcall 1980, ApJ 235, 694 (bibcode 1980ApJ...235..694A)
- locator: Introduction; Section II e
- planner_read: page image (one reading; needs the reading of the task)

### marshall1983_likelihood
- quantity: unbinned maximum likelihood (Poisson) for a luminosity function
- form: S = -2 sum_(i=1..N) ln p(z_i,L_i) + 2 int int p(z,L) Omega(z,L) (dV/dz) dz dL (Eq. 2); p = expected number per comoving volume per dL; Omega = fraction of sky (or solid angle) in which (z,L) is detectable; minimise S; Delta S gives confidence regions
- constants: none
- units: any consistent units
- scatter: none given
- valid: not stated
- source: Marshall, Avni, Tananbaum & Zamorani 1983, ApJ 269, 35 (bibcode 1983ApJ...269...35M)
- locator: Section III, Eq. 1, 2
- planner_read: page image (one reading; needs the reading of the task)
- notes: the form was checked against the line structure of the scan text. Terms independent of the parameters are dropped. If p is per dL, Omega in solid-angle units matches dV/dz per steradian.

### kelly2008_binomial_vs_poisson
- quantity: Poisson log-likelihood (with total number N) and the binomial one
- form: Poisson: ln p = n ln N + sum_obs ln p(L_i,z_i|theta) - N p(I=1|theta) (Eq. 9); binomial: ln p = ln N! - ln n! - ln (N-n)! + sum_obs ln p(L_i,z_i|theta) + (N-n) ln p(I=0|theta) (Eq. 6 logged); p(I=1) = 1 - p(I=0); phi = N p(L,z)
- constants: none
- units: any consistent units
- scatter: none given
- valid: not stated
- source: Kelly, Fan & Vestergaard 2008, "A flexible method of estimating luminosity functions", arXiv:0805.2946
- locator: Eq. 6, 9 and Section 2.3
- planner_read: text
- notes: Eq. Eq. 9 has a minus sign.

### double_power_law_conventions
- quantity: double power-law luminosity function in three conventions (stated by Shen et al. 2020)
- form: phi(L) = dn/dlog L = phi*/[(L/L*)^g1 + (L/L*)^g2] (Eq. 11); dn/dL = (phi'/L*)/[(L/L*)^(-al) + (L/L*)^(-be)] (Eq. 12); dn/dM = phi''/[10^(0.4(al+1)(M-M*)) + 10^(0.4(be+1)(M-M*))] (Eq. 13); al = -(g1+1), be = -(g2+1), phi' = phi*/ln 10, phi'' = 0.4 phi*
- constants: none
- units: any consistent units
- scatter: none given
- valid: not stated
- source: Shen, X. et al. 2020, "The bolometric quasar luminosity function at z = 0-7", arXiv:2001.02696
- locator: Eq. 11-13
- planner_read: text
- notes: Richards 2006 Eq. 5 and Boyle 2000 write the magnitude form; in Richards alpha is called alpha and beta the same way.

### boyle2000_ple_polynomial
- quantity: pure luminosity evolution with a second-order polynomial in redshift
- form: Phi(M,z) = Phi(M*)/[10^(0.4(al+1)(M-M*(z))) + 10^(0.4(be+1)(M-M*(z)))]; L*(z) = L*(0) 10^(k1 z + k2 z^2); M*(z) = M*(0) - 2.5(k1 z + k2 z^2)
- constants: none
- units: any consistent units
- scatter: none given
- valid: not stated
- source: Boyle et al. 2000, "The 2dF QSO Redshift Survey - I. The optical luminosity function of quasi-stellar objects", arXiv:astro-ph/0005368
- locator: Section 3, double power law and evolution equations
- planner_read: text
- notes: Croom et al. 2004 (arXiv:astro-ph/0403040, Eq. 12-15) use the same form and also L*(0) exp(k1 tau), M*(0) - 1.08 k1 tau.

### croom2004_ple_forms
- quantity: the Croom et al. 2004 forms of pure luminosity evolution
- form: polynomial: L*(z) = L*(0) 10^(k1 z + k2 z^2), M*(z) = M*(0) - 2.5(k1 z + k2 z^2); exponential: L*(z) = L*(0) exp(k1 tau), M*(z) = M*(0) - 1.08 k1 tau, tau = fractional look-back time
- constants: 1.08 (=2.5/ln 10, rounded)
- units: any consistent units
- scatter: none given
- valid: not stated
- source: Croom et al. 2004, "The 2dF QSO Redshift Survey - XII", arXiv:astro-ph/0403040
- locator: Section 5, Eq. 12-15
- planner_read: text, but a table or figure value is not in the lines that the planner kept: 2.5

### ross2013_ple_polynomial
- quantity: polynomial break magnitude of Ross et al. 2013
- form: Phi(M,z) = phi*/[10^(0.4(al+1)(M-M*(z))) + 10^(0.4(be+1)(M-M*(z)))]; M_i*(z) = M_i*(z=0) - 2.5(k1 z + k2 z^2) (Eq. 8)
- constants: none
- units: any consistent units
- scatter: none given
- valid: not stated
- source: Ross et al. 2013, "The SDSS-III BOSS: the quasar luminosity function from data release nine", arXiv:1210.6389
- locator: Eq. 7, 8
- planner_read: text
- notes: M_i here is M_i(z=2).

### richards2006_kcorrection_zero_point
- quantity: conversion between M_i(z=0) and M_i(z=2)
- form: M_i(z=0) = M_i(z=2) + 2.5(1+al_nu) log10(1+2) = M_i(z=2) + 0.596 (al_nu = -0.5); M_1450 = M_i(z=2) + 0.596 + 2.5 al_nu log10(1450/7471) = M_i(z=2) + 1.486
- constants: 0.596; 1.486 (al_nu = -0.5)
- units: mag
- scatter: none given
- valid: not stated
- source: Richards et al. 2006, "The SDSS quasar survey: quasar luminosity function from data release three", arXiv:astro-ph/0601434
- locator: Eq. 1 and the M_1450 line
- planner_read: text

### powerlaw_kcorrection
- quantity: K-correction of a power-law continuum
- form: f_nu proportional to nu^al: K(z) = -2.5 (1+al) log10(1+z)
- constants: none
- units: mag
- scatter: none given
- valid: not stated
- source: exact identity
- locator: derivation
- planner_read: derived (no source text; from the definition)
- notes: An observed band at nu samples rest frequency nu(1+z): flux ratio (1+z)^al, and the bandwidth factor gives one more (1+z). M = m - DM - K. With al=-0.5, K(2) = -0.596.

### ab_magnitude_to_lnu
- quantity: absolute AB magnitude to luminosity density
- form: L_nu = 4 pi (10 pc)^2 * 3631 Jy * 10^(-0.4 M_AB) = 4.345e20 erg s^-1 Hz^-1 * 10^(-0.4 M_AB)
- constants: none
- units: erg s^-1 Hz^-1
- scatter: none given
- valid: not stated
- source: exact identity from the AB zero point 3631 Jy and 1 pc = 3.0857e18 cm
- locator: derivation
- planner_read: derived (no source text; from the definition)
- notes: 4 pi (3.0857e19)^2 = 1.1965e40 cm^2; times 3.631e-20 erg s^-1 cm^-2 Hz^-1 = 4.345e20. The zero point is a definition, not taken from a paper read here.

### richards2006_ple_cubic
- quantity: Richards 2006 maximum-likelihood power-law form
- form: Phi = Phi* 10^(A1 mu) (Eq. 6); mu = M - (M* + B1 xi + B2 xi^2 + B3 xi^3) (7); xi = log10((1+z)/(1+z_ref)) (8); z_ref = 2.45, M* = -26; second form Phi* 10^(mu [A1 + A2 (z-2.45)]); beta = -(2.5 A1 + 1)
- constants: none
- units: any consistent units
- scatter: none given
- valid: not stated
- source: Richards et al. 2006, "The SDSS quasar survey: quasar luminosity function from data release three", arXiv:astro-ph/0601434
- locator: Eq. 6-9
- planner_read: text

### hopkins2007_bolometric_qlf_form
- quantity: bolometric quasar luminosity function form and evolution
- form: phi = dPhi/dlog10 L = phi*/[(L/L*)^g1 + (L/L*)^g2]; log L* = (log L*)_0 + kL1 xi + kL2 xi^2 + kL3 xi^3; xi = log10((1+z)/(1+z_ref)), z_ref = 2; g1 = (g1)_0 10^(kg1 xi); g2 = 2 (g2)_0 [10^(kg2,1 xi) + 10^(kg2,2 xi)]^-1; phi* constant
- constants: none
- units: phi in Mpc^-3 dex^-1; L in L_sun = 3.9e33 erg/s
- scatter: none given
- valid: not stated
- source: Hopkins, Richards & Hernquist 2007, "An observational determination of the bolometric quasar luminosity function", arXiv:astro-ph/0605678
- locator: Sections 4, 5 (equations for phi, L*, xi, gamma1, gamma2)
- planner_read: text

### hopkins2007_full_fit_parameters
- quantity: best-fit parameters, "Full" model (recommended) and the PLE model
- form: Full: log phi* = -4.825+-0.060; (log L*)_0 = 13.036+-0.043; kL1 = 0.632+-0.077; kL2 = -11.76+-0.38; kL3 = -14.25+-0.80; (g1)_0 = 0.417+-0.055; kg1 = -0.623+-0.132; (g2)_0 = 2.174+-0.055; kg2,1 = 1.460+-0.096; kg2,2 = -0.793+-0.057 (chi2/nu = 1007/508). PLE: -4.733+-0.101, 12.965+-0.074, 0.749+-0.084, -8.03+-0.35, -4.40+-1.05, 0.517+-0.065, 0, 2.096+-0.083, 0, 0 (1924/511)
- constants: see form
- units: phi* in Mpc^-3; L* in L_sun
- scatter: none given
- valid: not stated
- source: Hopkins, Richards & Hernquist 2007, "An observational determination of the bolometric quasar luminosity function", arXiv:astro-ph/0605678
- locator: Table 3
- planner_read: text

### shen2020_global_fit_form
- quantity: redshift evolution of the double power-law parameters, global fits A and B
- form: T0(x)=1, T1(x)=x, T2(x)=2x^2-1, argument x = 1+z; A: g1 = a0 T0 + a1 T1 + a2 T2 (Eq. 14); g2 = 2 b0/[((1+z)/(1+zr))^b1 + ((1+z)/(1+zr))^b2]; log L* = 2 c0/[((1+z)/(1+zr))^c1 + ((1+z)/(1+zr))^c2]; log phi* = d0 T0(1+z) + d1 T1(1+z); zr = 2. B: g1 = a0 ((1+z)/(1+zr))^a1 (Eq. 16), rest as A
- constants: none
- units: L* in L_sun (bolometric), phi* in Mpc^-3 dex^-1 (units from the Hopkins convention the paper follows)
- scatter: none given
- valid: not stated
- source: Shen, X. et al. 2020, "The bolometric quasar luminosity function at z = 0-7", arXiv:2001.02696
- locator: Eq. 14-16
- planner_read: text
- notes: 11 parameters in fit A.

### shen2020_global_fit_parameters
- quantity: global fit parameters A and B
- form: A: a0=0.8569(+0.0247,-0.0253), a1=-0.2614(+0.0162,-0.0164), a2=0.0200(0.0011); b0=2.5375(+0.0177,-0.0187), b1=-1.0425(+0.0164,-0.0182), b2=1.1201(+0.0199,-0.0207); c0=13.0088(+0.0090,-0.0091), c1=-0.5759(+0.0018,-0.0020), c2=0.4554(+0.0028,-0.0027); d0=-3.5426(+0.0235,-0.0209), d1=-0.3936(+0.0070,-0.0073). B: a0=0.3653(+0.0115,-0.0114), a1=-0.6006(+0.0422,-0.0417); b0=2.4709(+0.0163,-0.0169), b1=-0.9963(+0.0167,-0.0161), b2=1.0716(+0.0180,-0.0181); c0=12.9656(+0.0092,-0.0089), c1=-0.5758(+0.0020,-0.0019), c2=0.4698(+0.0025,-0.0026); d0=-3.6276(+0.0209,-0.0203), d1=-0.3444(+0.0063,-0.0061)
- constants: see form
- units: any consistent units
- scatter: none given
- valid: not stated
- source: Shen, X. et al. 2020, "The bolometric quasar luminosity function at z = 0-7", arXiv:2001.02696
- locator: Table 4
- planner_read: text

### ueda2014_ldde_form
- quantity: X-ray luminosity-dependent density evolution (Compton-thin AGN, 2-10 keV)
- form: z=0: dPhi/dlog Lx = A [(Lx/L*)^g1 + (Lx/L*)^g2]^-1 (Eq. 14); times e(z,Lx) (Eq. 16): (1+z)^p1 [z<=zc1]; (1+zc1)^p1 ((1+z)/(1+zc1))^p2 [zc1<z<=zc2]; (1+zc1)^p1 ((1+zc2)/(1+zc1))^p2 ((1+z)/(1+zc2))^p3 [z>zc2]; p1 = p1* + beta1 (log Lx - log Lp) (17); zc1 = zc1* (Lx/La1)^al1 for Lx<=La1 else zc1* (18); zc2 = zc2* (Lx/La2)^al2 for Lx<=La2 else zc2* (19)
- constants: none
- units: Lx intrinsic rest-frame 2-10 keV in erg/s
- scatter: none given
- valid: not stated
- source: Ueda, Akiyama, Hasinger, Miyaji & Watson 2014, "Toward the standard population synthesis model of the X-ray background", arXiv:1402.1836
- locator: Eq. 14-19
- planner_read: text
- notes: The three branches of Eq.

### ueda2014_evolution_third_branch
- quantity: third branch of the Ueda evolution factor
- form: (1+zc1)^p1 ((1+zc2)/(1+zc1))^p2 ((1+z)/(1+zc2))^p3 for z > zc2
- constants: none
- units: any consistent units
- scatter: none given
- valid: not stated
- source: Ueda, Akiyama, Hasinger, Miyaji & Watson 2014, "Toward the standard population synthesis model of the X-ray background", arXiv:1402.1836
- locator: Eq. 16
- planner_read: text

### ueda2014_parameters
- quantity: best-fit parameters of the 2-10 keV XLF
- form: A = (2.91+-0.07)e-6 h70^3 Mpc^-3; log L* = 43.97+-0.06; g1 = 0.96+-0.04; g2 = 2.71+-0.09; p1* = 4.78+-0.16; beta1 = 0.84+-0.18; zc1* = 1.86+-0.07; log La1 = 44.61+-0.07; al1 = 0.29+-0.02; fixed p2 = -1.5, p3 = -6.2, zc2* = 3.0, log Lp = log La2 = 44, al2 = -0.1
- constants: see form
- units: L in erg/s
- scatter: none given
- valid: not stated
- source: Ueda, Akiyama, Hasinger, Miyaji & Watson 2014, "Toward the standard population synthesis model of the X-ray background", arXiv:1402.1836
- locator: Table 4 and its note
- planner_read: text
- notes: Bolometric LF column of the same table: A=3.26+-0.08, log L*=45.48+-0.09, g1=0.89, g2=2.13, p1*=5.33, beta1=0.46, zc1*=1.86 (fixed), log La1=46.20, al1=0.29 (fixed), Lp=La2=45.67.

### shen2013_eddington_bias
- quantity: Eddington bias of a log mass estimate under a power-law mass function
- form: if the true log10 mass m has density proportional to 10^(g m) (g = g_M) and the estimate m_e has Gaussian scatter sig (dex): p(m|m_e) is Gaussian with variance sig^2 and mean <m> = m_e + ln(10) g sig^2
- constants: none
- units: dex
- scatter: none given
- valid: not stated
- source: Shen 2013, "The mass of quasars" (review), arXiv:1302.2643
- locator: Section 3.3.1
- planner_read: text
- notes: g is negative for a falling mass function, so the true mass is on average below the estimate. The same algebra applies to luminosities with scatter in log L.

### stern2012_w1w2
- quantity: WISE AGN colour criterion
- form: W1 - W2 >= 0.8
- constants: 0.8
- units: Vega mag
- scatter: none given
- valid: the paper states reliability/completeness for W2 <= 15
- source: Stern et al. 2012, arXiv:1205.0811
- locator: Abstract and Section 3
- planner_read: text

### assef2018_w1w2
- quantity: WISE AGN selection with magnitude-dependent threshold
- form: W1-W2 > alpha exp[beta (W2-gamma)^2] for W2 > gamma; W1-W2 > alpha for W2 <= gamma
- constants: 90 % reliability: 0.650, 0.153, 13.86; 75 %: 0.486, 0.092, 13.07
- units: Vega mag
- scatter: none given
- valid: not stated
- source: Assef et al. 2018, arXiv:1706.09901
- locator: Eq. 4 and the values after it
- planner_read: text

### mateos2012_wedge
- quantity: three-band WISE AGN wedge
- form: x = log10(f12/f4.6), y = log10(f4.6/f3.4): 0.315x - 0.110 < y < 0.315x + 0.297 and y > -3.172x + 0.436; Vega colours x' = [4.6]-[12], y' = [3.4]-[4.6]: 0.315x' - 0.222 < y' < 0.315x' + 0.796 and y' > -3.172x' + 7.624
- constants: 0.315, +0.297, -0.110, -3.172, 0.436; 0.796, -0.222, 7.624
- units: Vega mag or log flux-density ratio
- scatter: none given
- valid: not stated
- source: Mateos et al. 2012, arXiv:1208.2530
- locator: Eq. 1-4
- planner_read: text, but a table or figure value is not in the lines that the planner kept: 0.315
- notes: "Above/right of" the Eq. 2 line is the usual reading of the bottom-left limit.

### donley2012_irac_wedge
- quantity: IRAC AGN selection region
- form: x = log10(f5.8/f3.6), y = log10(f8.0/f4.5): x >= 0.08 and y >= 0.15 and y >= 1.21x - 0.27 and y <= 1.21x + 0.27 and f4.5 > f3.6 and f5.8 > f4.5 and f8.0 > f5.8
- constants: 0.08, 0.15, 1.21, 0.27
- units: flux densities
- scatter: none given
- valid: not stated
- source: Donley et al. 2012, arXiv:1201.3899
- locator: Eq. 1, 2
- planner_read: text
