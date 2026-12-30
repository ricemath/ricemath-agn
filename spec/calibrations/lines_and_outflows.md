# Planner records: lines and outflows

The rules for this file are in `spec/calibrations/README.md`. A record gives what the planner read.
It is not yet a value of the library: a task reads the source again before it uses a record.

### k01_maxsb_nii
- quantity: theoretical maximum starburst line
- form: log([O III]5007/H-beta) = 0.61/(x -0.47) + 1.19; x = log([N II]6584/H-alpha)
- constants: a=0.61; b=-0.47; c=1.19
- units: line flux ratios (dimensionless); log = log10
- scatter: model error range +/-0.1 dex about the line (Fig. 16)
- valid: PEGASE 2.0 continuous starburst grids, Z=0.1-3.0 solar, q = 5e6 to 3e8 cm/s
- source: Kewley, Dopita, Sutherland, Heisler & Trevena 2001, ApJ, arXiv:astro-ph/0106324
- locator: Eq. 5
- planner_read: text
- notes: Use only on the left of the pole x = -b.

### k01_maxsb_sii
- quantity: theoretical maximum starburst line
- form: log([O III]5007/H-beta) = 0.72/(x -0.32) + 1.30; x = log([S II]6717,31/H-alpha)
- constants: a=0.72; b=-0.32; c=1.30
- units: line flux ratios (dimensionless); log = log10
- scatter: model error range +/-0.1 dex about the line (Fig. 16)
- valid: PEGASE 2.0 continuous starburst grids, Z=0.1-3.0 solar, q = 5e6 to 3e8 cm/s
- source: Kewley, Dopita, Sutherland, Heisler & Trevena 2001, ApJ, arXiv:astro-ph/0106324
- locator: Eq. 6
- planner_read: text
- notes: Use only on the left of the pole x = -b.

### k01_maxsb_oi
- quantity: theoretical maximum starburst line
- form: log([O III]5007/H-beta) = 0.73/(x +0.59) + 1.33; x = log([O I]6300/H-alpha)
- constants: a=0.73; b=+0.59; c=1.33
- units: line flux ratios (dimensionless); log = log10
- scatter: model error range +/-0.1 dex about the line (Fig. 16)
- valid: PEGASE 2.0 continuous starburst grids, Z=0.1-3.0 solar, q = 5e6 to 3e8 cm/s
- source: Kewley, Dopita, Sutherland, Heisler & Trevena 2001, ApJ, arXiv:astro-ph/0106324
- locator: Eq. 7
- planner_read: text
- notes: Use only on the left of the pole x = -b.

### ka03_sf_nii
- quantity: empirical star-forming / AGN line on the [N II] diagram
- form: galaxy is AGN if log([O III]/H-beta) > 0.61/(log([N II]/H-alpha) - 0.05) + 1.3
- constants: a=0.61; b=-0.05; c=1.3
- units: line flux ratios (dimensionless); log = log10
- scatter: none given
- valid: SDSS emission-line galaxies with S/N>3 in all four lines
- source: Kauffmann et al. 2003, MNRAS, arXiv:astro-ph/0304239
- locator: Eq. 1
- planner_read: text

### stasinska06_nii
- quantity: boundary between pure star-forming galaxies and AGN hosts
- form: y = (-30.787 + 1.1358 x + 0.27297 x^2) * tanh(5.7409 x) - 31.093; y = log([O III]/H-beta), x = log([N II]/H-alpha)
- constants: c0=-30.787; c1=1.1358; c2=0.27297; k=5.7409; d=-31.093
- units: line flux ratios (dimensionless); log = log10
- scatter: none given
- valid: -2.0 <= log([N II]/H-alpha) <= -0.4
- source: Stasinska, Cid Fernandes, Mateus, Sodre & Asari 2006, MNRAS, arXiv:astro-ph/0606724
- locator: Eq. 11 (repeated as Eq. 14 and in the abstract)
- planner_read: text
- notes: If [O III]/H-beta is not measured, the paper calls a galaxy AGN when log([N II]/H-alpha) > -0.4. Intrinsic H-alpha/H-beta = 2.86 used for dereddening.

### ke06_star_forming
- quantity: classification: star-forming galaxies
- form: all of: y < 0.61/(x_NII - 0.05)+1.3; y < 0.72/(x_SII - 0.32)+1.30; y < 0.73/(x_OI + 0.59)+1.33; y=log([O III]/H-beta), x = log(line/H-alpha)
- constants: as printed (0.61,0.05,1.3 / 0.72,0.32,1.30 / 0.73,0.59,1.33)
- units: line flux ratios (dimensionless); log = log10
- scatter: none given
- valid: SDSS DR4 galaxies, S/N>=3 in the lines
- source: Kewley, Groves, Kauffmann & Heckman 2006, MNRAS, arXiv:astro-ph/0605681
- locator: Section 3.1, Eq. 1-3
- planner_read: text
- notes: Composite galaxies lie between the Ka03 and Ke01 lines on the [N II] diagram (Eq. 4-5). page.txt drops text after "<".

### ke06_composite
- quantity: classification: composite galaxies
- form: 0.61/(x_NII - 0.05)+1.3 < y < 0.61/(x_NII - 0.47)+1.19
- constants: as printed
- units: line flux ratios (dimensionless); log = log10
- scatter: none given
- valid: not stated
- source: Kewley, Groves, Kauffmann & Heckman 2006, MNRAS, arXiv:astro-ph/0605681
- locator: Eq. 4-5
- planner_read: text

### ke06_seyfert_liner_sii
- quantity: Seyfert / LINER division on the [S II] diagram
- form: y = 1.89 x + 0.76 (Seyfert above, LINER below; both also above the Ke01 line); x = log([S II]/H-alpha)
- constants: slope=1.89; intercept=0.76
- units: line flux ratios (dimensionless); log = log10
- scatter: none given
- valid: not stated
- source: Kewley, Groves, Kauffmann & Heckman 2006, MNRAS, arXiv:astro-ph/0605681
- locator: Eq. 10 (scheme)
- planner_read: text
- notes: Line of best fit through the histogram minima.

### ke06_seyfert_liner_oi
- quantity: Seyfert / LINER division on the [O I] diagram
- form: y = 1.18 x + 1.30; x = log([O I]/H-alpha); the region also requires y above the Ke01 line 0.73/(x+0.59)+1.33 OR x > -0.59
- constants: slope=1.18; intercept=1.30; x_asymptote=-0.59
- units: line flux ratios (dimensionless); log = log10
- scatter: none given
- valid: not stated
- source: Kewley, Groves, Kauffmann & Heckman 2006, MNRAS, arXiv:astro-ph/0605681
- locator: Eq. 8-11
- planner_read: text

### schawinski07_nii
- quantity: Seyfert / LINER division on the [N II] diagram
- form: log([O III]/H-beta) = 1.05 log([N II]/H-alpha) + 0.45
- constants: slope=1.05; intercept=0.45
- units: line flux ratios (dimensionless); log = log10
- scatter: none given
- valid: SDSS early-type galaxies
- source: Schawinski et al. 2007, MNRAS, arXiv:0709.3015
- locator: Eq. 1
- planner_read: text

### cf10_seyfert_liner_nii
- quantity: Seyfert / LINER line transposed from Kewley 2006 to the [N II] diagram
- form: y = 1.01 x + 0.48; y = log([O III]/H-beta), x = log([N II]/H-alpha)
- constants: slope=1.01; intercept=0.48
- units: line flux ratios (dimensionless); log = log10
- scatter: none given
- valid: not stated
- source: Cid Fernandes, Stasinska, Schlickmann, Mateus, Vale Asari, Schoenell & Sodre 2010, MNRAS, arXiv:0912.1643
- locator: Eq. 3 (= Eq. 10)
- planner_read: text

### cf10_s06_bpta
- quantity: transposed S06 star-forming/AGN line
- form: log([O III]/H-alpha) = 0.46 + 0.29/(x +0.22); x = log([N II]/H-alpha)
- constants: a=0.46; b=0.29; c=+0.22
- units: line flux ratios (dimensionless); log = log10
- scatter: none given
- valid: not stated
- source: Cid Fernandes, Stasinska, Schlickmann, Mateus, Vale Asari, Schoenell & Sodre 2010, MNRAS, arXiv:0912.1643
- locator: Eq. 4
- planner_read: text

### cf10_s06_bpto2
- quantity: transposed S06 star-forming/AGN line
- form: log([O III]/[O II]) = 1.06 + 0.26/(x +0.24); x = log([N II]/H-alpha)
- constants: a=1.06; b=0.26; c=+0.24
- units: line flux ratios (dimensionless); log = log10
- scatter: none given
- valid: not stated
- source: Cid Fernandes, Stasinska, Schlickmann, Mateus, Vale Asari, Schoenell & Sodre 2010, MNRAS, arXiv:0912.1643
- locator: Eq. 5
- planner_read: text

### cf10_k03_bpta
- quantity: transposed K03 star-forming/AGN line
- form: log([O III]/H-alpha) = 0.68 + 0.49/(x +0.33); x = log([N II]/H-alpha)
- constants: a=0.68; b=0.49; c=+0.33
- units: line flux ratios (dimensionless); log = log10
- scatter: none given
- valid: not stated
- source: Cid Fernandes, Stasinska, Schlickmann, Mateus, Vale Asari, Schoenell & Sodre 2010, MNRAS, arXiv:0912.1643
- locator: Eq. 6
- planner_read: text

### cf10_k03_bpto2
- quantity: transposed K03 star-forming/AGN line
- form: log([O III]/[O II]) = 1.10 + 0.33/(x +0.11); x = log([N II]/H-alpha)
- constants: a=1.10; b=0.33; c=+0.11
- units: line flux ratios (dimensionless); log = log10
- scatter: none given
- valid: not stated
- source: Cid Fernandes, Stasinska, Schlickmann, Mateus, Vale Asari, Schoenell & Sodre 2010, MNRAS, arXiv:0912.1643
- locator: Eq. 7
- planner_read: text

### cf10_k01_bpta
- quantity: transposed K01 star-forming/AGN line
- form: log([O III]/H-alpha) = 0.69 + 0.57/(x -0.38); x = log([N II]/H-alpha)
- constants: a=0.69; b=0.57; c=-0.38
- units: line flux ratios (dimensionless); log = log10
- scatter: none given
- valid: not stated
- source: Cid Fernandes, Stasinska, Schlickmann, Mateus, Vale Asari, Schoenell & Sodre 2010, MNRAS, arXiv:0912.1643
- locator: Eq. 8
- planner_read: text

### cf10_k01_bpto2
- quantity: transposed K01 star-forming/AGN line
- form: log([O III]/[O II]) = 1.25 + 0.48/(x -0.21); x = log([N II]/H-alpha)
- constants: a=1.25; b=0.48; c=-0.21
- units: line flux ratios (dimensionless); log = log10
- scatter: none given
- valid: not stated
- source: Cid Fernandes, Stasinska, Schlickmann, Mateus, Vale Asari, Schoenell & Sodre 2010, MNRAS, arXiv:0912.1643
- locator: Eq. 9
- planner_read: text

### cf10_seyfert_liner_bpta
- quantity: transposed Kewley 2006 Seyfert/LINER line
- form: log([O III]/H-alpha) = 1.20 log([N II]/H-alpha) -0.15
- constants: slope=1.20; intercept=-0.15
- units: line flux ratios (dimensionless); log = log10
- scatter: none given
- valid: not stated
- source: Cid Fernandes, Stasinska, Schlickmann, Mateus, Vale Asari, Schoenell & Sodre 2010, MNRAS, arXiv:0912.1643
- locator: Eq. 11
- planner_read: text

### cf10_seyfert_liner_bpto2
- quantity: transposed Kewley 2006 Seyfert/LINER line
- form: log([O III]/[O II]) = 0.64 log([N II]/H-alpha) -0.06
- constants: slope=0.64; intercept=-0.06
- units: line flux ratios (dimensionless); log = log10
- scatter: none given
- valid: not stated
- source: Cid Fernandes, Stasinska, Schlickmann, Mateus, Vale Asari, Schoenell & Sodre 2010, MNRAS, arXiv:0912.1643
- locator: Eq. 12
- planner_read: text
- notes: The paper recommends the BPTo2 form most.

### cf11_whan_classes
- quantity: WHAN classes
- form: star-forming: log([N II]/H-alpha) < -0.4 and W_Ha > 3 A; strong AGN: log N2Ha > -0.4 and W_Ha > 6 A; weak AGN: > -0.4 and W_Ha between 3 and 6 A; retired: W_Ha < 3 A; passive: W_Ha < 0.5 A and W_[NII] < 0.5 A
- constants: log_n2ha=-0.4; W_retired=3; W_strong=6; W_passive=0.5
- units: equivalent widths in Angstrom (emission positive); log ratio
- scatter: none given
- valid: not stated
- source: Cid Fernandes, Stasinska, Mateus & Vale Asari 2011, MNRAS, arXiv:1012.4426
- locator: abstract / Section 5 list
- planner_read: text
- notes: -0.4 is the transposed S06 line; 6 A is the transposed K06 Seyfert/LINER line. Boundary equality is not assigned. Passive limits have to be tested before the other classes.

### sb12_heii_sf_line
- quantity: He II diagram: line between pure star-forming galaxies and others
- form: log(He II 4686/H-beta) = -1.22 + 1/(8.92 log([N II]6584/H-alpha) + 1.32)
- constants: a=-1.22; b=8.92; c=1.32
- units: line flux ratios (dimensionless); log = log10
- scatter: none given
- valid: not stated
- source: Shirazi & Brinchmann 2012, MNRAS, arXiv:1201.1290
- locator: Eq. 1
- planner_read: text
- notes: the correct id is 1201.1290.

### juneau14_mex_upper
- quantity: mass-excitation diagram, upper demarcation
- form: x = log(M*/Msun), y = log([O III]5007/H-beta); y = 0.375/(x-10.5)+1.14 if x <= 10, else a0+a1 x+a2 x^2+a3 x^3
- constants: a0=410.24; a1=-109.333; a2=9.71731; a3=-0.288244; low branch 0.375, 10.5, 1.14; break x=10
- units: stellar mass in Msun (Kauffmann 2003 / J14 convention)
- scatter: none given
- valid: SDSS DR7, z~0; line-luminosity selection effects shift it at higher z
- source: Juneau et al. 2014, ApJ, arXiv:1403.6832
- locator: Eq. 1
- planner_read: text
- notes: Section 3 also quotes the form 0.375/(x-10.4)+1.14 before the transition mass is refitted; Eq. 1 uses 10.5.

### juneau14_mex_lower
- quantity: mass-excitation diagram, lower demarcation
- form: y = 0.375/(x-10.5)+1.14 if x <= 9.6, else a0+a1 x+a2 x^2+a3 x^3
- constants: a0=352.066; a1=-93.8249; a2=8.32651; a3=-0.246416; break x=9.6
- units: as juneau14_mex_upper
- scatter: none given
- valid: not stated
- source: Juneau et al. 2014, ApJ, arXiv:1403.6832
- locator: Eq. 2
- planner_read: text

### juneau11_mex_upper
- quantity: original MEx upper curve (superseded by the 2014 revision)
- form: y = 0.37/(x-10.5)+1 if x <= 9.9, else a0+a1 x+a2 x^2+a3 x^3
- constants: a0=594.753; a1=-167.074; a2=15.6748; a3=-0.491215; low branch 0.37, 10.5, 1
- units: x = log(M*/Msun)
- scatter: none given
- valid: not stated
- source: Juneau, Dickinson, Alexander & Salim 2011, ApJ, arXiv:1105.3194
- locator: Eq. 1
- planner_read: text

### juneau11_mex_lower
- quantity: original MEx lower curve
- form: y = 800.492 - 217.328 x + 19.6431 x^2 - 0.591349 x^3
- constants: c0=800.492; c1=-217.328; c2=19.6431; c3=-0.591349
- units: x = log(M*/Msun)
- scatter: none given
- valid: 9.9 < x < 11.2
- source: Juneau, Dickinson, Alexander & Salim 2011, ApJ, arXiv:1105.3194
- locator: Eq. 2
- planner_read: text

### lamareille10_blue_sf_agn
- quantity: blue diagram: star-forming / AGN
- form: y = 0.11/(x - 0.92) + 0.85 (AGN above)
- constants: a=0.11; b=-0.92; c=0.85
- units: x = log([O II]3727/H-beta), y = log([O III]5007/H-beta); the paper builds its blue diagram on equivalent-width ratios
- scatter: contamination 16%
- valid: not stated
- source: Lamareille 2010, A&A, arXiv:0910.4814
- locator: Eq. 1
- planner_read: text

### lamareille10_blue_sf_sy2
- quantity: blue diagram: star-forming / Seyfert 2 overlap region
- form: y > 0.3
- constants: y_min=0.3
- units: x = log([O II]3727/H-beta), y = log([O III]5007/H-beta); the paper builds its blue diagram on equivalent-width ratios
- scatter: none given
- valid: not stated
- source: Lamareille 2010, A&A, arXiv:0910.4814
- locator: Eq. 2
- planner_read: text

### lamareille10_blue_composite
- quantity: blue diagram: composite region
- form: y <= -(x-1.0)^2 - 0.1 x + 0.25 and y >= (x-0.2)^2 - 0.6
- constants: as printed
- units: x = log([O II]3727/H-beta), y = log([O III]5007/H-beta); the paper builds its blue diagram on equivalent-width ratios
- scatter: none given
- valid: not stated
- source: Lamareille 2010, A&A, arXiv:0910.4814
- locator: Eq. 3
- planner_read: text

### lamareille10_blue_sy2_liner
- quantity: blue diagram: Seyfert 2 / LINER
- form: y = 0.95 x - 0.4
- constants: slope=0.95; intercept=-0.4
- units: x = log([O II]3727/H-beta), y = log([O III]5007/H-beta); the paper builds its blue diagram on equivalent-width ratios
- scatter: none given
- valid: not stated
- source: Lamareille 2010, A&A, arXiv:0910.4814
- locator: Eq. 4
- planner_read: text

### sanders16_oii
- quantity: electron density from [O II] 3729/3726
- form: R(n_e) = a (b + n_e)/(c + n_e); n_e = (c R - a b)/(a - R) (inverse is algebra)
- constants: a=0.3771; b=2468; c=638.4; R_min=0.3839; R_max=1.4558
- units: n_e in cm^-3; R = line flux ratio
- scatter: none given
- valid: T_e = 1e4 K
- source: Sanders et al. 2016, ApJ, arXiv:1509.03636
- locator: Eq. 6, Table 1
- planner_read: text
- notes: At 7000 K densities are 15-20% lower at fixed ratio (paper text). Valid only for R_min < R < R_max.

### sanders16_sii
- quantity: electron density from [S II] 6716/6731
- form: R(n_e) = a (b + n_e)/(c + n_e); n_e = (c R - a b)/(a - R) (inverse is algebra)
- constants: a=0.4315; b=2107; c=627.1; R_min=0.4375; R_max=1.4484
- units: n_e in cm^-3; R = line flux ratio
- scatter: none given
- valid: T_e = 1e4 K
- source: Sanders et al. 2016, ApJ, arXiv:1509.03636
- locator: Eq. 6, Table 1
- planner_read: text
- notes: At 7000 K densities are 15-20% lower at fixed ratio (paper text). Valid only for R_min < R < R_max.

### proxauf14_sii_density
- quantity: electron density from [S II] 6716/6731
- form: log(n_e) = 0.0543 tan(-3.0553 R + 2.8506) + 6.98 - 10.6905 R + 9.9186 R^2 - 3.5442 R^3; tan argument in radians
- constants: as in form
- units: n_e in cm^-3
- scatter: none given
- valid: T_e = 10000 K; well usable 40 <= n_e <= 1e4 cm^-3
- source: Proxauf, Oettl & Kimeswenger 2014, A&A, arXiv:1311.5041
- locator: Eq. 3
- planner_read: text

### proxauf14_sii_temperature_rescale
- quantity: [S II] density at other temperatures
- form: R_low(T) = 1.496 - 0.07442 t + 0.01225 t^2 (t = T/1e4 K); R_high = 0.436; R_rescaled = (R_low(1e4)-R_high)/(R_low(T)-R_high) (R_obs - R_high) + R_high; n_e(T) = n_e(1e4; R_rescaled) (1e4/T)^(-1/2)
- constants: as in form
- units: K, cm^-3
- scatter: none given
- valid: 5000 <= T_e <= 26000 K
- source: Proxauf, Oettl & Kimeswenger 2014, A&A, arXiv:1311.5041
- locator: Eq. 4
- planner_read: text

### proxauf14_ariv_density
- quantity: electron density from [Ar IV] 4711/4740
- form: log n_e = 0.0846 tan(-2.4153 R + 4.9367) + 5.17 - 3.16118 R + 2.7206 R^2 - 1.221 R^3
- constants: as in form; R_low(T) = 1.4663 - 0.10806 t + 0.01266 t^2, R_high = 0.120
- units: cm^-3
- scatter: none given
- valid: T_e = 10000 K (scaling 8000-26000 K)
- source: Proxauf, Oettl & Kimeswenger 2014, A&A, arXiv:1311.5041
- locator: Eq. 5, 6
- planner_read: text

### proxauf14_oiii_temperature
- quantity: T_e from [O III] (4959+5007)/4363
- form: r = log10(R); T_e = 5294/(r - 0.848) + 19047 - 7769 r + 944 r^2
- constants: 5294; 0.848; 19047; 7769; 944
- units: K
- scatter: none given
- valid: 5000 to 24000 K; densities up to a few 1e4 cm^-3
- source: Proxauf, Oettl & Kimeswenger 2014, A&A, arXiv:1311.5041
- locator: Eq. 1
- planner_read: text

### proxauf14_ariii_temperature
- quantity: T_e from [Ar III] (7135+7751)/5192
- form: r = log10 R; T_e = 11960/(r - 1.02)
- constants: 11960; 1.02
- units: K
- scatter: none given
- valid: not stated
- source: Proxauf, Oettl & Kimeswenger 2014, A&A, arXiv:1311.5041
- locator: Eq. 2
- planner_read: text

### izotov06_oiii_temperature
- quantity: T_e from [O III] (4959+5007)/4363
- form: t = 1.432/(log[(4959+5007)/4363] - log C_T), t = T_e/1e4; C_T = (8.44 - 1.09t + 0.5t^2 - 0.08t^3)(1+0.0004x)/(1+0.044x); x = 1e-4 N_e t^-0.5
- constants: 1.432; 8.44; -1.09; 0.5; -0.08; 0.0004; 0.044
- units: K, cm^-3; iterate in t
- scatter: none given
- valid: not stated
- source: Izotov, Stasinska, Meynet, Guseva & Thuan 2006, A&A, arXiv:astro-ph/0511644 (equation form from Aller 1984)
- locator: Eq. 1, 2
- planner_read: text

### zg14_widths
- quantity: non-parametric widths from cumulative flux percentiles
- form: w90 = v95 - v05; w80 = v90 - v10; w50 = v75 - v25; median velocity at F(v) = 0.5; Gaussian: w80 = 2.563 sigma = 1.088 FWHM, w90 = 3.290 sigma
- constants: 2.563; 1.088; 3.290
- units: km/s
- scatter: none given
- valid: not stated
- source: Zakamska & Greene 2014, MNRAS, arXiv:1402.6736
- locator: Section 2.2
- planner_read: text

### harrison14_w80_dv
- quantity: W80 and velocity offset
- form: W80 = v90 - v10; Delta v = (v05 + v95)/2
- constants: 1/2
- units: km/s; percentiles of the summed model profile
- scatter: none given
- valid: not stated
- source: Harrison, Alexander, Mullaney & Swinbank 2014, MNRAS, arXiv:1403.3086
- locator: Section 3.2
- planner_read: text
- notes: The paper says W80 is "approximately the FWHM" for a single Gaussian; use 1.088 (Liu 2013). v_p is the velocity of the peak.

### liu13_w80_gaussian
- quantity: W80 of a Gaussian
- form: W80 = 2.563 sigma = 1.088 FWHM
- constants: 2.563; 1.088
- units: km/s
- scatter: none given
- valid: not stated
- source: Liu, Zakamska, Greene, Nesvadba & Liu 2013, MNRAS, arXiv:1305.6922
- locator: Eq. 3
- planner_read: text
- notes: The often quoted 1.09 is this value rounded.

### w80_gaussian_derivation
- quantity: exact Gaussian ratio
- form: W80 = 2 * Phi^-1(0.9) * sigma = 2.563103 sigma; FWHM = 2 sqrt(2 ln 2) sigma = 2.354820 sigma; W80/FWHM = 1.088450
- constants: exact
- units: dimensionless
- scatter: none given
- valid: not stated
- source: derived (printed by Liu 2013 Eq. 3 and Zakamska & Greene 2014)
- locator: -
- planner_read: derived (no source text; from the definition)
- notes: 10% and 90% of a normal distribution are at -/+1.281552 sigma. Half maximum is at exp(-v^2/2sigma^2)=1/2.

### liu13_asymmetry_shape
- quantity: asymmetry A and shape K (Whittle 1985 as used by Liu)
- form: A = ((v90 - v_med) - (v_med - v10))/W80; K = W90/(1.397 FWHM), W90 = v95 - v05
- constants: 1.397
- units: dimensionless
- scatter: none given
- valid: not stated
- source: Liu, Zakamska, Greene, Nesvadba & Liu 2013, MNRAS, arXiv:1305.6922
- locator: Eq. 4, 5
- planner_read: text
- notes: A has the opposite sign of Whittle 1985: blue wing gives A<0. K is the reciprocal of Whittle K2.

### rv13_v98
- quantity: percentile velocity of a Gaussian component
- form: v50% = component centre; v98% = v50% - 2 sigma (add 2 sigma for redshifted components)
- constants: 2
- units: km/s; negative = blueshift
- scatter: none given
- valid: not stated
- source: Rupke & Veilleux 2013, ApJ, arXiv:1303.6866
- locator: Eq. 1, 2
- planner_read: text

### fiore17_vmax
- quantity: maximum wind velocity
- form: v_max = |velocity shift of broad component| + 2 sigma_broad
- constants: 2
- units: km/s
- scatter: none given
- valid: not stated
- source: Fiore et al. 2017, A&A, arXiv:1702.04507
- locator: Appendix B
- planner_read: text

### carniani15_mass_oiii
- quantity: ionised gas mass from [O III] 5007
- form: M = 0.8e8 Msun (C/10^([O/H]-[O/H]sun)) (L_[OIII]/1e44) (<n_e>/500)^-1; C = <n_e>^2/<n_e^2>
- constants: 0.8e8; L0=1e44; n0=500
- units: L in erg/s, n_e in cm^-3, M in Msun
- scatter: none given
- valid: T_e = 1e4 K, all O as O2+
- source: Carniani et al. 2015, A&A, arXiv:1506.03096
- locator: Eq. 5 and the line after it
- planner_read: text

### carniani15_mass_hbeta
- quantity: ionised gas mass from H-beta
- form: M = 1.7e9 Msun C (L_Hb/1e44) (<n_e>/500)^-1
- constants: 1.7e9
- units: as above
- scatter: none given
- valid: not stated
- source: Carniani et al. 2015, A&A, arXiv:1506.03096
- locator: Eq. 7 and the line after it
- planner_read: text

### canodiaz12_mass_oiii
- quantity: ionised outflow mass from [O III]
- form: M = 5.33e7 Msun C L44 / (<n_e3> 10^[O/H]) (main text: 5.3e7)
- constants: 5.33e7
- units: L44 = L[OIII]/1e44 erg/s; n_e3 = n_e/1e3 cm^-3; [O/H] solar units
- scatter: none given
- valid: not stated
- source: Cano-Diaz et al. 2012, A&A, arXiv:1112.3071
- locator: Eq. B.5 (Eq. 1)
- planner_read: text
- notes: Uses mass 1.27 m_H n_e (He only) and emissivity 1.11e-9 h nu n_O+2 n_e.

### canodiaz12_outflow_rate
- quantity: ionised outflow rate
- form: Mdot = 164 C L44 v3 / (<n_e3> 10^[O/H] R_kpc) Msun/yr
- constants: 164
- units: v3 = v/1000 km/s; R in kpc
- scatter: none given
- valid: not stated
- source: Cano-Diaz et al. 2012, A&A, arXiv:1112.3071
- locator: Eq. B.8 (Eq. 2)
- planner_read: text
- notes: Uniformly filled cone: Mdot = rho_V v Omega R^2 = 3 M v/R.

### canodiaz12_kinetic_power
- quantity: kinetic power
- form: P = 5.17e43 C L44 v3^3 / (<n_e3> 10^[O/H] R_kpc) erg/s
- constants: 5.17e43
- units: as above
- scatter: none given
- valid: not stated
- source: Cano-Diaz et al. 2012, A&A, arXiv:1112.3071
- locator: Eq. B.9
- planner_read: text

### fiore17_mass_oiii
- quantity: ionised gas mass from [O III]
- form: M = 4.0e7 Msun (C/10^[O/H]) (L_[OIII]/1e44) (<n_e>/1e3)^-1
- constants: 4.0e7
- units: erg/s, cm^-3
- scatter: none given
- valid: T = 1e4 K
- source: Fiore et al. 2017, A&A, arXiv:1702.04507 (citing Osterbrock & Ferland 2006, Carniani 2015)
- locator: Eq. B.3
- planner_read: text
- notes: The paper prints the exponent as 10^{O/H}.

### fiore17_mass_hbeta
- quantity: ionised gas mass from H-beta
- form: M = 7.8e8 Msun C (L_Hb/1e44) (<n_e>/1e3)^-1
- constants: 7.8e8
- units: erg/s, cm^-3
- scatter: none given
- valid: not stated
- source: Fiore et al. 2017, A&A, arXiv:1702.04507
- locator: Eq. B.4
- planner_read: text

### harrison14_mass_hbeta
- quantity: ionised gas mass from H-beta
- form: M/2.82e9 Msun = (L_Hb/1e43 erg/s) (n_e/100 cm^-3)^-1
- constants: 2.82e9
- units: erg/s, cm^-3
- scatter: none given
- valid: not stated
- source: Harrison, Alexander, Mullaney & Swinbank 2014, MNRAS, arXiv:1403.3086
- locator: Eq. 2
- planner_read: text
- notes: Liu 2013 Eq.

### liu13_mass_hbeta
- quantity: ionised gas mass from H-beta
- form: printed: M/2.82e9 Msun = (L_Hb/1e43) (n_e/100)
- constants: 2.82e9
- units: erg/s, cm^-3
- scatter: none given
- valid: not stated
- source: Liu, Zakamska, Greene, Nesvadba & Liu 2013, MNRAS, arXiv:1305.6922
- locator: Eq. 14
- planner_read: text
- notes: Do not take the n_e exponent from this line without reading Harrison 2014 Eq. 2.

### nesvadba17_mass_halpha
- quantity: warm ionised gas mass from H-alpha
- form: M = L_Ha/(h nu_Ha alpha_eff) = 3.3e8 L_Ha,43 n_e,100^-1 Msun
- constants: 3.3e8
- units: L_Ha/1e43 erg/s; n_e/100 cm^-3
- scatter: none given
- valid: not stated
- source: Nesvadba, De Breuck, Lehnert, Best & Collet 2017, A&A, arXiv:1610.02057
- locator: Eq. 1
- planner_read: text
- notes: The paper states that Nesvadba 2006b and 2008a values were a factor 3 too high because of a missing factor.

### nesvadba17_mass_hbeta
- quantity: warm ionised gas mass from H-beta
- form: M = 9.5e8 L_Hb,43 n_e,100^-1 Msun
- constants: 9.5e8
- units: as above
- scatter: none given
- valid: not stated
- source: Nesvadba, De Breuck, Lehnert, Best & Collet 2017, A&A, arXiv:1610.02057
- locator: Eq. 2
- planner_read: text
- notes: Paper treats it as a lower limit.

### genzel14_halpha_outflow
- quantity: ionised mass and outflow rate from H-alpha
- form: gamma_Ha = 3.56e-25 T4^-0.91 erg cm^3 s^-1 (units printed erg cm^-3 s^-1); M_HII,He = mu L_Ha0/(gamma_Ha n_e); Mdot = M v_out/R_out; mu = 1.36 m_p
- constants: 3.56e-25; -0.91; mu=1.36 m_p; n_e=80; R_out about 1.25 kpc
- units: L extinction corrected, erg/s
- scatter: none given
- valid: not stated
- source: Genzel et al. 2014, ApJ, arXiv:1406.0183
- locator: Eq. 1 and text
- planner_read: text, but a table or figure value is not in the lines that the planner kept: 1.36, 1.25
- notes: pdftotext loses the minus signs and Greek letters; they were checked on the rendered page 38. The density 80 cm^-3 is local, assumed.

### bn19_log_u
- quantity: ionisation parameter from [O III]/H-beta and [N II]/H-alpha
- form: log U = a1 + a2 x + a3 x^2 + a4 y + a5 y^2; x = log([O III]/H-beta), y = log([N II]/H-alpha)
- constants: a1=-3.766; a2=0.191; a3=0.778; a4=-0.251; a5=0.342
- units: line flux ratios (dimensionless); log = log10
- scatter: none given
- valid: -3.8 <= log U <= -2; typical deviation in U 0.11 dex
- source: Baron & Netzer 2019, MNRAS, arXiv:1903.11076
- locator: Eq. 2, Table 1
- planner_read: text

### bn19_density
- quantity: electron density from U
- form: n_e = 3.2 (L_bol/1e45 erg/s) (r/1 kpc)^-2 (1/U) cm^-3
- constants: 3.2
- units: cm^-3
- scatter: none given
- valid: not stated
- source: Baron & Netzer 2019, MNRAS, arXiv:1903.11076
- locator: Eq. 4
- planner_read: text

### bn19_emissivity
- quantity: effective [O III] 5007 emissivity
- form: gamma = G (n(O)/n(H) / 4.25e-4) f(log U); G = 2.06e-24 (dusty) or 3.45e-24 (dustless); f = 0.63, 0.60, 0.41, 0.12 at log U = -2.0, -2.5, -3.0, -3.5
- constants: 2.06e-24; 3.45e-24; 4.25e-4; f table
- units: erg cm^3 s^-1
- scatter: none given
- valid: not stated
- source: Baron & Netzer 2019, MNRAS, arXiv:1903.11076
- locator: Eq. 6, Table 2
- planner_read: text

### bn19_outflow
- quantity: outflow mass, rate and kinetic power
- form: M = mu m_H L_line/(gamma_line n_e); Mdot = M/t, t = r/v; E = (1/2) Mdot v^2
- constants: mu=1.4
- units: L extinction corrected
- scatter: none given
- valid: not stated
- source: Baron & Netzer 2019, MNRAS, arXiv:1903.11076
- locator: Eq. 7 and Section 5
- planner_read: text

### rose18_mass_rate
- quantity: mass, outflow rate, kinetic power
- form: M = L_Hb m_p/(alpha_eff h nu n_e); Mdot = L_Hb m_p v/(alpha_eff h nu n_e r); E = (Mdot/2)(v^2 + 3 sigma^2)
- constants: sigma = FWHM/2.355
- units: cgs
- scatter: none given
- valid: not stated
- source: Rose et al. 2018, MNRAS, arXiv:1710.06600
- locator: Eq. 1, 3, 4
- planner_read: text, but a table or figure value is not in the lines that the planner kept: 2.355
- notes: alpha_eff is not given a number here;

### carniani15_rate_thin
- quantity: outflow rate, factor 1
- form: Mdot = M v/R
- constants: 1
- units: consistent units
- scatter: none given
- valid: not stated
- source: Carniani et al. 2015, A&A, arXiv:1506.03096
- locator: Eq. 1
- planner_read: text

### maiolino12_rate
- quantity: spherical or multi-cone, and thin shell
- form: Mdot = v Omega R^2 rho = 3 v M/R; shell: Mdot = 3 v R^2 M/(R^3 - R_in^3) ~ v M/dR
- constants: 3
- units: consistent units
- scatter: none given
- valid: not stated
- source: Maiolino et al. 2012, MNRAS, arXiv:1204.2904
- locator: Eq. 3, 4
- planner_read: text
- notes: The paper adopts the spherical/multi-conical form as the conservative one.

### fiore17_rate
- quantity: outflow rate, factor 3
- form: Mdot = 3 v_max M/R_OF (from Mdot = Omega R^2 rho v, rho = 3M/(Omega R^3))
- constants: 3
- units: consistent units
- scatter: none given
- valid: not stated
- source: Fiore et al. 2017, A&A, arXiv:1702.04507
- locator: Eq. B.1, B.2
- planner_read: text
- notes: Paper: local instantaneous rate, three times the mass divided by the flow time.

### cicone14_rate
- quantity: molecular outflow rate
- form: Mdot = 3 v M/R
- constants: 3
- units: consistent units
- scatter: none given
- valid: not stated
- source: Cicone et al. 2014, A&A, arXiv:1311.2595
- locator: Eq. 1
- planner_read: text

### cicone14_alpha_co
- quantity: CO-to-H2 conversion factor used for outflows
- form: M = alpha_CO L'_CO(1-0)
- constants: alpha_CO=0.8
- units: Msun (K km/s pc^2)^-1
- scatter: none given
- valid: not stated
- source: Cicone et al. 2014, A&A, arXiv:1311.2595
- locator: Section on conversion factor
- planner_read: text

### cicone14_mdot_lagn
- quantity: molecular outflow rate against AGN luminosity
- form: log Mdot = (-29.8 +/- 3.7) + (0.720 +/- 0.083) log L_AGN
- constants: -29.8 (3.7); 0.720 (0.083)
- units: Mdot Msun/yr, L erg/s
- scatter: none given
- valid: not stated
- source: Cicone et al. 2014, A&A, arXiv:1311.2595
- locator: Eq. 2
- planner_read: text
- notes: Fit excludes upper limits.

### ga17_average_rates
- quantity: time-averaged and local energetics (OH)
- form: local: Mdot = f_c 4 pi R^2 mu m_H n_H v = M v/dR; average: Mdot = f_c 4 pi R^2 mu m_H N_H v/R = M v/R; Pdot = Mdot v; E = Mdot v^2/2
- constants: factor 1
- units: cgs
- scatter: none given
- valid: not stated
- source: Gonzalez-Alfonso et al. 2017, ApJ, arXiv:1612.08181
- locator: Eq. 8-13
- planner_read: text

### veilleux20_shell
- quantity: thick and thin shell rates from column density
- form: inst. thick: Omega mu m_p N v r1 r2/dr; average thick: Omega mu m_p N v r1; thin inst.: Omega mu m_p N v r^2/dr; thin average: Omega mu m_p N v r
- constants: mu=1.36
- units: cgs
- scatter: none given
- valid: not stated
- source: Veilleux, Maiolino, Bolatto & Aalto 2020, A&ARv, arXiv:2002.07765
- locator: Eq. 12-18
- planner_read: text

### harrison14_rate_energy
- quantity: spherical outflow rate and kinetic power
- form: Mdot = 3 M v/r; E = (Mdot/2)(v^2 + 3 sigma^2)
- constants: 3; 3; 1/2
- units: cgs
- scatter: none given
- valid: not stated
- source: Harrison, Alexander, Mullaney & Swinbank 2014, MNRAS, arXiv:1403.3086
- locator: Eq. 4, 5
- planner_read: text

### harrison14_bubble_energy
- quantity: energy-conserving bubble kinetic power
- form: E = 1.5e46 r10^2 v1000^3 n0.5 erg/s
- constants: 1.5e46
- units: r10 = r/10 kpc, v1000 = v/1000 km/s, n0.5 = ambient density/0.5 cm^-3
- scatter: none given
- valid: not stated
- source: Harrison, Alexander, Mullaney & Swinbank 2014, MNRAS, arXiv:1403.3086
- locator: Eq. 6
- planner_read: text

### liu13_surface_brightness_energy
- quantity: kinetic power and mass rate from H-beta surface brightness
- form: E = 4.1e44 S (D/7kpc) (v_c/760)^3 (n_e/10)^-1 erg/s; Mdot = 2240 S (D/7kpc) (v_c/760) (n_e/10)^-1 Msun/yr; S = Sigma_Hb/5e-15 erg/s/cm^2/arcsec^2
- constants: 4.1e44; 2240; pivots 5e-15, 7 kpc, 760 km/s, 10 cm^-3
- units: as in form
- scatter: none given
- valid: lower limit; type 2 quasar winds of that sample
- source: Liu, Zakamska, Greene, Nesvadba & Liu 2013, MNRAS, arXiv:1305.6922
- locator: Eq. 20, 22
- planner_read: text
- notes: The redshift dependence of surface brightness is inside Sigma as the paper defines it: read Section 6 before use.

### fiore17_mdot_scaling
- quantity: scaling of molecular outflow rate with bolometric luminosity
- form: log Mdot = 0.76 log L_bol - 32 (used for molecular winds)
- constants: 0.76 (sd 0.06 slope); -32
- units: Mdot Msun/yr, L_bol erg/s
- scatter: none given
- valid: not stated
- source: Fiore et al. 2017, A&A, arXiv:1702.04507
- locator: text of Section 3; Table 1 slope
- planner_read: text
- notes: the paper says molecular winds.

### fiore17_slopes
- quantity: log slopes against L_bol (no normalisation printed)
- form: log Y = s log L_bol + const
- constants: molecular: Mdot s=0.76 (0.06), E s=1.29 (0.08) in Table 1 and 1.27 (0.04) in text; ionised: Mdot s=1.29 (0.38), E s=1.48 (0.37) in Table 1 and 1.50 (0.34) in text; mean E/L_bol: molecular 2.5%, ionised 0.16% at log L=45 and 0.30% at 47
- units: erg/s, Msun/yr
- scatter: none given
- valid: not stated
- source: Fiore et al. 2017, A&A, arXiv:1702.04507
- locator: Table 1 and Section 2
- planner_read: text, but a table or figure value is not in the lines that the planner kept: 0.76, 0.06, 0.08, 1.27, 0.04, 2.5, 0.16
- notes: Only slopes; a library cannot compute values from these.

### davies20_density_choices
- quantity: median densities of active galaxies by method
- form: n_e = 350 ([S II] doublet), 1900 (auroral and transauroral lines), 4800 (ionisation parameter) cm^-3; star-forming: 190
- constants: 350; 1900; 4800; 190
- units: cm^-3
- scatter: none given
- valid: local luminous AGN sample
- source: Davies et al. 2020, MNRAS, arXiv:2003.06153
- locator: Conclusions
- planner_read: text
- notes: Sample medians, not a fitted relation. Outflow rate Mdot = M v/r, E = Mdot v^2/2.

### kakkad20_choices
- quantity: mass and rate assumptions of SUPER
- form: M = 0.8e8 (1/10^([O/H]-sun)) (L_[OIII]/1e44)(n_e/500)^-1; bicone Mdot = 3 v M/R; shell Mdot = v M/dR (dR = 500 pc); n_e = 500 and 1e4
- constants: R=2 kpc; dR=500 pc; n_e=500, 1e4
- units: cm^-3
- scatter: none given
- valid: not stated
- source: Kakkad et al. 2020, A&A, arXiv:2008.01728
- locator: Eq. 1-3
- planner_read: text
- notes: In the file the value 10^4 loses its superscript ("104 cm-3").
