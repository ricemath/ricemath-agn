# Planner records: accretion xray radio

The rules for this file are in `spec/calibrations/README.md`. A record gives what the planner read.
It is not yet a value of the library: a task reads the source again before it uses a record.

### richards06_bc5100_elvis
- quantity: bolometric correction at 5100 A of the Elvis et al. 1994 radio-quiet SED
- form: L_bol = BC * lambda*L_lambda(5100)
- constants: BC=12.17 (no sd)
- units: erg/s
- scatter: none given
- valid: Elvis 1994 RQ SED; L_bol = 100 um to 10 keV
- source: Richards et al. 2006 (SDSS/Spitzer mean quasar SEDs), arXiv:astro-ph/0601558
- locator: Section 6, Fig. 12
- planner_read: text
- notes: This is NOT the Richards mean value. The paper says values of 8 to 10 are more commonly used.

### richards06_bc_bband
- quantity: mean and standard deviation of the B-band bolometric correction of the Richards sample
- form: L_bol = BC_B * nu*L_nu(B)
- constants: BC_B=10.4 (sample sd 2.5)
- units: erg/s
- scatter: sd 2.5 is the sample standard deviation of individual objects
- valid: SDSS type 1 quasars of the paper; L_bol = 100 um to 10 keV
- source: Richards et al. 2006 (SDSS/Spitzer mean quasar SEDs), arXiv:astro-ph/0601558
- locator: Section 6
- planner_read: text
- notes: Elvis 1994 value quoted beside it: 11.8, range [5.5,24.7].

### shen11_bc_dr7
- quantity: constant bolometric corrections used in the SDSS DR7 quasar catalogue
- form: L_bol = BC_X * lambda*L_lambda(X); the catalogue picks the wavelength by redshift (ranges not extracted here)
- constants: BC_5100=9.26, BC_3000=5.15, BC_1350=3.81
- units: erg/s
- scatter: none given
- valid: SDSS DR7 quasar catalogue
- source: Shen et al. 2011, arXiv:1006.5178
- locator: Section 4, catalogue column description
- planner_read: text
- notes: Shen 2011 attributes these to the composite SED of Richards et al. 2006. The three values are printed in Shen 2011;

### runnoe12_literature_richards06
- quantity: Richards 2006 corrections as tabulated by Runnoe et al. 2012 (assume isotropy, include IR)
- form: L_iso = zeta*lambda*L_lambda
- constants: zeta_3000=5.62, zeta_5100=10.33 (standard error in mean 0.07/0.13)
- units: erg/s
- scatter: standard error of the mean, not sample sd
- valid: 259 sources, log L_bol = 45.06-47.43
- source: Runnoe, Brotherton & Shang 2012, quoting Richards 2006, arXiv:1201.5155
- locator: Table 2, row Richards et al. (2006)
- planner_read: text
- notes: As stated by Runnoe 2012; The literature line of Runnoe section 1 also prints L_iso=10.33 lambda L_lambda.

### runnoe12_loglinear_1450
- quantity: isotropic bolometric luminosity from 1450 A (luminosity-dependent form)
- form: log L_iso = A + B*log(1450*L_1450) ; L_bol = 0.75*L_iso
- constants: A=4.74 (1.00), B=0.91 (0.02)
- units: erg/s; lambda*L_lambda
- scatter: 1-sigma coefficient errors only
- valid: log L_bol = 45.1-47.3 (paper's recommendation)
- source: Runnoe, Brotherton & Shang 2012, arXiv:1201.5155
- locator: Table 3, row 1450 A; Eq. 9
- planner_read: text
- notes: doi 10.1111/j.1365-2966.2012.21878.x) exists but could NOT be obtained (HTTP 403), so these coefficients may be superseded. L_iso assumes isotropy; L_bol = 0.75 L_iso. Integration 1 um to 8 keV (no IR). Table 3 and the recommendation list are in the same paper.

### runnoe12_loglinear_3000
- quantity: isotropic bolometric luminosity from 3000 A (luminosity-dependent form)
- form: log L_iso = A + B*log(3000*L_3000) ; L_bol = 0.75*L_iso
- constants: Table 3: A=1.85 (1.27), B=0.97 (0.03); recommended Eq. 10: B=0.98 (0.03) with the same A
- units: erg/s; lambda*L_lambda
- scatter: 1-sigma coefficient errors only
- valid: log L_bol = 45.1-47.3 (paper's recommendation)
- source: Runnoe, Brotherton & Shang 2012, arXiv:1201.5155
- locator: Table 3, row 3000 A; Eq. 10
- planner_read: text
- notes: doi 10.1111/j.1365-2966.2012.21878.x) exists but could NOT be obtained (HTTP 403), so these coefficients may be superseded. L_iso assumes isotropy; L_bol = 0.75 L_iso. Integration 1 um to 8 keV (no IR). Table 3 and the recommendation list are in the same paper.

### runnoe12_loglinear_5100
- quantity: isotropic bolometric luminosity from 5100 A (luminosity-dependent form)
- form: log L_iso = A + B*log(5100*L_5100) ; L_bol = 0.75*L_iso
- constants: A=4.89 (1.66), B=0.91 (0.04)
- units: erg/s; lambda*L_lambda
- scatter: 1-sigma coefficient errors only
- valid: log L_bol = 45.1-47.3 (paper's recommendation)
- source: Runnoe, Brotherton & Shang 2012, arXiv:1201.5155
- locator: Table 3, row 5100 A; Eq. 11
- planner_read: text
- notes: doi 10.1111/j.1365-2966.2012.21878.x) exists but could NOT be obtained (HTTP 403), so these coefficients may be superseded. L_iso assumes isotropy; L_bol = 0.75 L_iso. Integration 1 um to 8 keV (no IR). Table 3 and the recommendation list are in the same paper.

### runnoe12_linear
- quantity: isotropic bolometric luminosity, zero-intercept form
- form: L_iso = zeta*lambda*L_lambda ; L_bol = 0.75*L_iso
- constants: zeta_1450=4.2 (0.1), zeta_3000=5.2 (0.2), zeta_5100=8.1 (0.4)
- units: erg/s
- scatter: 1-sigma errors of the fit coefficient
- valid: log L_bol = 45.1-47.3
- source: Runnoe, Brotherton & Shang 2012, arXiv:1201.5155
- locator: Section 4 text and Table 2
- planner_read: text
- notes: doi 10.1111/j.1365-2966.2012.21878.x) exists but could NOT be obtained (HTTP 403), so these coefficients may be superseded. L_iso assumes isotropy; L_bol = 0.75 L_iso. Integration 1 um to 8 keV (no IR). Table 3 and the recommendation list are in the same paper.

### runnoe12_alpha_opt_5100
- quantity: 5100 A correction with optical-slope term
- form: log L_iso = a*log(5100*L_5100) - b*alpha_lambda,opt
- constants: a=1.02 (0.001), b=0.09 (0.03)
- units: erg/s; alpha_lambda,opt = optical continuum slope
- scatter: 1-sigma coefficient errors
- valid: log L_bol = 45.1-47.3
- source: Runnoe, Brotherton & Shang 2012, arXiv:1201.5155
- locator: Table 3 last row; Eq. 12
- planner_read: text
- notes: doi 10.1111/j.1365-2966.2012.21878.x) exists but could NOT be obtained (HTTP 403), so these coefficients may be superseded. L_iso assumes isotropy; L_bol = 0.75 L_iso. Integration 1 um to 8 keV (no IR). Table 3 and the recommendation list are in the same paper. The paper prefers this form at 5100 A over the nonzero-intercept form.

### runnoe12_viewing_angle
- quantity: correction for average viewing angle
- form: L_bol = f*L_iso
- constants: f=0.75
- units: -
- scatter: none given
- valid: apply to the optical/UV corrections of the paper
- source: Runnoe, Brotherton & Shang 2012, arXiv:1201.5155
- locator: Eq. 13
- planner_read: text
- notes: doi 10.1111/j.1365-2966.2012.21878.x) exists but could NOT be obtained (HTTP 403), so these coefficients may be superseded. L_iso assumes isotropy; L_bol = 0.75 L_iso. Integration 1 um to 8 keV (no IR). Table 3 and the recommendation list are in the same paper.

### runnoe12_xray_full
- quantity: isotropic bolometric luminosity from L(2-10 keV), full sample
- form: L_iso = zeta*L_2-10 ; or log L_iso = A + B*log L_2-10
- constants: zeta=38.00 (6.84); A=25.14 (1.93), B=0.47 (0.043)
- units: erg/s
- scatter: coefficient errors only; the paper says X-ray corrections are very inaccurate for single objects
- valid: Shang et al. 2011 SED sample
- source: Runnoe, Brotherton & Shang 2012, arXiv:1201.5155
- locator: Table 5
- planner_read: text
- notes: Zero-intercept and nonzero-intercept forms. doi 10.1111/j.1365-2966.2012.21878.x) exists but could NOT be obtained (HTTP 403), so these coefficients may be superseded. L_iso assumes isotropy; L_bol = 0.75 L_iso. Integration 1 um to 8 keV (no IR). Table 3 and the recommendation list are in the same paper. X-ray: the paper gives no statement that the 0.75 factor applies.

### runnoe12_xray_radio_loud
- quantity: isotropic bolometric luminosity from L(2-10 keV), radio-loud
- form: L_iso = zeta*L_2-10 ; or log L_iso = A + B*log L_2-10
- constants: zeta=23.31 (3.91); A=23.04 (3.60), B=0.52 (0.080)
- units: erg/s
- scatter: coefficient errors only; the paper says X-ray corrections are very inaccurate for single objects
- valid: Shang et al. 2011 SED sample
- source: Runnoe, Brotherton & Shang 2012, arXiv:1201.5155
- locator: Table 5
- planner_read: text
- notes: Eq. 14 recommends the nonzero-intercept form. doi 10.1111/j.1365-2966.2012.21878.x) exists but could NOT be obtained (HTTP 403), so these coefficients may be superseded. L_iso assumes isotropy; L_bol = 0.75 L_iso. Integration 1 um to 8 keV (no IR). Table 3 and the recommendation list are in the same paper. X-ray: the paper gives no statement that the 0.75 factor applies.

### runnoe12_xray_radio_quiet
- quantity: isotropic bolometric luminosity from L(2-10 keV), radio-quiet
- form: L_iso = zeta*L_2-10 ; or log L_iso = A + B*log L_2-10
- constants: zeta=88.99 (30.18); A=33.06 (3.17), B=0.29 (0.072)
- units: erg/s
- scatter: coefficient errors only; the paper says X-ray corrections are very inaccurate for single objects
- valid: Shang et al. 2011 SED sample
- source: Runnoe, Brotherton & Shang 2012, arXiv:1201.5155
- locator: Table 5
- planner_read: text
- notes: Eq. 15 recommends the nonzero-intercept form. doi 10.1111/j.1365-2966.2012.21878.x) exists but could NOT be obtained (HTTP 403), so these coefficients may be superseded. L_iso assumes isotropy; L_bol = 0.75 L_iso. Integration 1 um to 8 keV (no IR). Table 3 and the recommendation list are in the same paper. X-ray: the paper gives no statement that the 0.75 factor applies.

### runnoe12_xray_lmatched_rl
- quantity: isotropic bolometric luminosity from L(2-10 keV), luminosity-matched radio-loud
- form: L_iso = zeta*L_2-10 ; or log L_iso = A + B*log L_2-10
- constants: zeta=43.86 (13.30); A=29.30 (18.16), B=0.38 (0.409)
- units: erg/s
- scatter: coefficient errors only; the paper says X-ray corrections are very inaccurate for single objects
- valid: Shang et al. 2011 SED sample
- source: Runnoe, Brotherton & Shang 2012, arXiv:1201.5155
- locator: Table 5
- planner_read: text
- notes: doi 10.1111/j.1365-2966.2012.21878.x) exists but could NOT be obtained (HTTP 403), so these coefficients may be superseded. L_iso assumes isotropy; L_bol = 0.75 L_iso. Integration 1 um to 8 keV (no IR). Table 3 and the recommendation list are in the same paper. X-ray: the paper gives no statement that the 0.75 factor applies.

### runnoe12_xray_lmatched_rq
- quantity: isotropic bolometric luminosity from L(2-10 keV), luminosity-matched radio-quiet
- form: L_iso = zeta*L_2-10 ; or log L_iso = A + B*log L_2-10
- constants: zeta=45.56 (8.38); A=15.32 (11.69), B=0.69 (0.264)
- units: erg/s
- scatter: coefficient errors only; the paper says X-ray corrections are very inaccurate for single objects
- valid: Shang et al. 2011 SED sample
- source: Runnoe, Brotherton & Shang 2012, arXiv:1201.5155
- locator: Table 5
- planner_read: text
- notes: doi 10.1111/j.1365-2966.2012.21878.x) exists but could NOT be obtained (HTTP 403), so these coefficients may be superseded. L_iso assumes isotropy; L_bol = 0.75 L_iso. Integration 1 um to 8 keV (no IR). Table 3 and the recommendation list are in the same paper. X-ray: the paper gives no statement that the 0.75 factor applies.

### runnoe12ir_1p5um
- quantity: isotropic bolometric luminosity from 1.5 um
- form: L_iso = zeta*lambda*L_lambda ; or log L_iso = A + B*log(lambda*L_lambda)
- constants: 1.5 µm L_iso = (11.8 ± 0.9) λLλ log(L_iso ) = (8.98 ± 2.03) + (0.82 ± 0.05) log(λLλ ) 4.42 (100.0%)
- units: erg/s
- scatter: coefficient errors
- valid: 62 quasars, z=0.03-1.4; not for blazars
- source: Runnoe, Brotherton & Shang 2012b (infrared), arXiv:1207.2124
- locator: Table 4, row 1.5 um
- planner_read: text
- notes: Isotropy assumed; IR not double counted. RL and RQ consistent.

### runnoe12ir_2um
- quantity: isotropic bolometric luminosity from 2 um
- form: L_iso = zeta*lambda*L_lambda ; or log L_iso = A + B*log(lambda*L_lambda)
- constants: 2 µm L_iso = (9.6 ± 0.7) λLλ log(L_iso ) = (1.85 ± 3.18) + (0.98 ± 0.07) log(λLλ ) 0.58 (<44.8%)
- units: erg/s
- scatter: coefficient errors
- valid: 62 quasars, z=0.03-1.4; not for blazars
- source: Runnoe, Brotherton & Shang 2012b (infrared), arXiv:1207.2124
- locator: Table 4, row 2 um
- planner_read: text
- notes: Isotropy assumed; IR not double counted. RL and RQ consistent.

### runnoe12ir_3um
- quantity: isotropic bolometric luminosity from 3 um
- form: L_iso = zeta*lambda*L_lambda ; or log L_iso = A + B*log(lambda*L_lambda)
- constants: 3 µm L_iso = (8.4 ± 0.7) λLλ log(L_iso ) = (4.54 ± 3.42) + (0.92 ± 0.08) log(λLλ ) 1.29 (79.8.0%)
- units: erg/s
- scatter: coefficient errors
- valid: 62 quasars, z=0.03-1.4; not for blazars
- source: Runnoe, Brotherton & Shang 2012b (infrared), arXiv:1207.2124
- locator: Table 4, row 3 um
- planner_read: text
- notes: Isotropy assumed; IR not double counted. RL and RQ consistent.

### runnoe12ir_7um
- quantity: isotropic bolometric luminosity from 7 um
- form: L_iso = zeta*lambda*L_lambda ; or log L_iso = A + B*log(lambda*L_lambda)
- constants: 7 µm L_iso = (8.8 ± 0.8) λLλ log(L_iso ) = (1.85 ± 4.03) + (0.88 ± 0.09) log(λLλ ) 1.57 (88.1%)
- units: erg/s
- scatter: coefficient errors
- valid: 62 quasars, z=0.03-1.4; not for blazars
- source: Runnoe, Brotherton & Shang 2012b (infrared), arXiv:1207.2124
- locator: Table 4, row 7 um
- planner_read: text
- notes: Isotropy assumed; IR not double counted. RL and RQ consistent.

### runnoe12ir_12um
- quantity: isotropic bolometric luminosity from 12 um
- form: L_iso = zeta*lambda*L_lambda ; or log L_iso = A + B*log(lambda*L_lambda)
- constants: 12 µm L_iso = (8.1 ± 0.9) λLλ log(L_iso ) = (8.92 ± 4.30) + (0.82 ± 0.10) log(λLλ ) 2.08 (95.7%)
- units: erg/s
- scatter: coefficient errors
- valid: 62 quasars, z=0.03-1.4; not for blazars
- source: Runnoe, Brotherton & Shang 2012b (infrared), arXiv:1207.2124
- locator: Table 4, row 12 um
- planner_read: text
- notes: Isotropy assumed; IR not double counted. RL and RQ consistent.

### runnoe12ir_15um
- quantity: isotropic bolometric luminosity from 15 um
- form: L_iso = zeta*lambda*L_lambda ; or log L_iso = A + B*log(lambda*L_lambda)
- constants: 15 µm L_iso = (8.5 ± 1.0) λLλ log(L_iso ) = (10.51 ± 4.39) + (0.79 ± 0.10) log(λLλ ) 2.38 (97.8%)
- units: erg/s
- scatter: coefficient errors
- valid: 62 quasars, z=0.03-1.4; not for blazars
- source: Runnoe, Brotherton & Shang 2012b (infrared), arXiv:1207.2124
- locator: Table 4, row 15 um
- planner_read: text
- notes: Isotropy assumed; IR not double counted. RL and RQ consistent.

### runnoe12ir_24um
- quantity: isotropic bolometric luminosity from 24 um
- form: L_iso = zeta*lambda*L_lambda ; or log L_iso = A + B*log(lambda*L_lambda)
- constants: 24 µm L_iso = (10.1 ± 1.4) λLλ log(L_iso ) = (15.03 ± 4.77) + (0.69 ± 0.11) log(λLλ ) 3.15 (99.6%)
- units: erg/s
- scatter: coefficient errors
- valid: 62 quasars, z=0.03-1.4; not for blazars
- source: Runnoe, Brotherton & Shang 2012b (infrared), arXiv:1207.2124
- locator: Table 4, row 24 um
- planner_read: text
- notes: Isotropy assumed; IR not double counted. RL and RQ consistent.

### netzer19_5100
- quantity: bolometric correction from L(5100 A)
- form: k_BOL = c * (L/1e42 erg/s)^d ; L_AGN = k_BOL * L ; L = L(5100 A) (lambda*L_lambda for continuum)
- constants: c=40, d=-0.2
- units: L in erg/s
- scatter: none given; the paper says there is no simple way to estimate uncertainties
- valid: thin discs with 'mean' inclination; eye-fitted for spin a=0.7; accretion-disc model, not an observed calibration; 2-10 keV not for NLS1
- source: Netzer 2019, arXiv:1907.09534
- locator: Eq. 3 and Table 1
- planner_read: text
- notes: Eye-fitted lines. d=+0.3 for X-ray (positive) and +0.18 for H-beta; negative for optical/UV.

### netzer19_3000
- quantity: bolometric correction from L(3000 A)
- form: k_BOL = c * (L/1e42 erg/s)^d ; L_AGN = k_BOL * L ; L = L(3000 A) (lambda*L_lambda for continuum)
- constants: c=25 (disk continuum) or c=19 (Balmer continuum and Fe II left in L(3000)), d=-0.2
- units: L in erg/s
- scatter: none given; the paper says there is no simple way to estimate uncertainties
- valid: thin discs with 'mean' inclination; eye-fitted for spin a=0.7; accretion-disc model, not an observed calibration; 2-10 keV not for NLS1
- source: Netzer 2019, arXiv:1907.09534
- locator: Eq. 3 and Table 1
- planner_read: text
- notes: Eye-fitted lines. d=+0.3 for X-ray (positive) and +0.18 for H-beta; negative for optical/UV.

### netzer19_1400
- quantity: bolometric correction from L(1400 A)
- form: k_BOL = c * (L/1e42 erg/s)^d ; L_AGN = k_BOL * L ; L = L(1400 A) (lambda*L_lambda for continuum)
- constants: c=7, d=-0.1
- units: L in erg/s
- scatter: none given; the paper says there is no simple way to estimate uncertainties
- valid: thin discs with 'mean' inclination; eye-fitted for spin a=0.7; accretion-disc model, not an observed calibration; 2-10 keV not for NLS1
- source: Netzer 2019, arXiv:1907.09534
- locator: Eq. 3 and Table 1
- planner_read: text
- notes: Eye-fitted lines. d=+0.3 for X-ray (positive) and +0.18 for H-beta; negative for optical/UV.

### netzer19_xray
- quantity: bolometric correction from L(2-10 keV)
- form: k_BOL = c * (L/1e42 erg/s)^d ; L_AGN = k_BOL * L ; L = L(2-10 keV) (lambda*L_lambda for continuum)
- constants: c=7, d=0.3
- units: L in erg/s
- scatter: none given; the paper says there is no simple way to estimate uncertainties
- valid: thin discs with 'mean' inclination; eye-fitted for spin a=0.7; accretion-disc model, not an observed calibration; 2-10 keV not for NLS1
- source: Netzer 2019, arXiv:1907.09534
- locator: Eq. 3 and Table 1
- planner_read: text
- notes: Eye-fitted lines. d=+0.3 for X-ray (positive) and +0.18 for H-beta; negative for optical/UV.

### netzer19_hbeta
- quantity: bolometric correction from L(narrow H-beta)
- form: k_BOL = c * (L/1e42 erg/s)^d ; L_AGN = k_BOL * L ; L = L(narrow H-beta) (lambda*L_lambda for continuum)
- constants: c=4580, d=0.18
- units: L in erg/s
- scatter: none given; the paper says there is no simple way to estimate uncertainties
- valid: thin discs with 'mean' inclination; eye-fitted for spin a=0.7; accretion-disc model, not an observed calibration; 2-10 keV not for NLS1
- source: Netzer 2019, arXiv:1907.09534
- locator: Eq. 3 and Table 1
- planner_read: text
- notes: Eye-fitted lines. d=+0.3 for X-ray (positive) and +0.18 for H-beta; negative for optical/UV.

### marconi04_2to10
- quantity: L_bol / L(2-10 keV)
- form: log(L/L_2-10) = 1.54 + 0.24 x + 0.012 x^2 - 0.0015 x^3 ; x = log(L/L_sun) - 12 ; L = bolometric
- constants: see form
- units: x from L in L_sun
- scatter: about 0.1 dex; the paper calls these uncertainties on the average values
- valid: template SEDs; L excludes reprocessed IR
- source: Marconi et al. 2004, arXiv:astro-ph/0311619
- locator: Eq. 21
- planner_read: text
- notes: Independent variable is L_bol: to go from a band luminosity to L_bol you must solve by iteration. Netzer and Gandhi use the same Eq.

### marconi04_05to2
- quantity: L_bol / L(0.5-2 keV)
- form: log(L/L_0.5-2) = 1.65 + 0.22 x + 0.012 x^2 - 0.0015 x^3 ; x = log(L/L_sun) - 12 ; L = bolometric
- constants: see form
- units: x from L in L_sun
- scatter: about 0.1 dex; the paper calls these uncertainties on the average values
- valid: template SEDs; L excludes reprocessed IR
- source: Marconi et al. 2004, arXiv:astro-ph/0311619
- locator: Eq. 21
- planner_read: text
- notes: Independent variable is L_bol: to go from a band luminosity to L_bol you must solve by iteration. Netzer and Gandhi use the same Eq.

### marconi04_bband
- quantity: L_bol / (nu_B L_nuB)
- form: log(L/(nu_B L_nuB)) = 0.80 - 0.067 x + 0.017 x^2 - 0.0023 x^3 ; x = log(L/L_sun) - 12 ; L = bolometric
- constants: see form
- units: x from L in L_sun
- scatter: about 0.05 dex (B band); the paper calls these uncertainties on the average values
- valid: template SEDs; L excludes reprocessed IR
- source: Marconi et al. 2004, arXiv:astro-ph/0311619
- locator: Eq. 21
- planner_read: text
- notes: Independent variable is L_bol: to go from a band luminosity to L_bol you must solve by iteration. Netzer and Gandhi use the same Eq.

### hopkins07_bband
- quantity: bolometric correction L_bol/L_band for B band
- form: L/L_band = c1*(L/1e10 L_sun)^k1 + c2*(L/1e10 L_sun)^k2 ; L = bolometric
- constants: c1=6.25, k1=-0.37, c2=9.00, k2=-0.012
- units: L in L_sun
- scatter: lognormal dispersion sigma_log = sigma1*(L_bol/1e9 L_sun)^beta + sigma2 with (sigma1=0.08, beta=-0.25, sigma2=0.060)
- valid: quasar luminosity function compilation of the paper
- source: Hopkins, Richards & Hernquist 2007, arXiv:astro-ph/0605678
- locator: Eq. 2 and Eq. 3
- planner_read: text
- notes: B and 15 um band luminosities are nu*L_nu; X-ray are band-integrated.

### hopkins07_15um
- quantity: bolometric correction L_bol/L_band for 15 um
- form: L/L_band = c1*(L/1e10 L_sun)^k1 + c2*(L/1e10 L_sun)^k2 ; L = bolometric
- constants: c1=7.40, k1=-0.37, c2=10.66, k2=-0.014
- units: L in L_sun
- scatter: lognormal dispersion sigma_log = sigma1*(L_bol/1e9 L_sun)^beta + sigma2 with (0.07, -0.17, 0.086)
- valid: quasar luminosity function compilation of the paper
- source: Hopkins, Richards & Hernquist 2007, arXiv:astro-ph/0605678
- locator: Eq. 2 and Eq. 3
- planner_read: text
- notes: B and 15 um band luminosities are nu*L_nu; X-ray are band-integrated.

### hopkins07_soft
- quantity: bolometric correction L_bol/L_band for 0.5-2 keV
- form: L/L_band = c1*(L/1e10 L_sun)^k1 + c2*(L/1e10 L_sun)^k2 ; L = bolometric
- constants: c1=17.87, k1=0.28, c2=10.03, k2=-0.020
- units: L in L_sun
- scatter: lognormal dispersion sigma_log = sigma1*(L_bol/1e9 L_sun)^beta + sigma2 with (0.046, 0.10, 0.080)
- valid: quasar luminosity function compilation of the paper
- source: Hopkins, Richards & Hernquist 2007, arXiv:astro-ph/0605678
- locator: Eq. 2 and Eq. 3
- planner_read: text
- notes: B and 15 um band luminosities are nu*L_nu; X-ray are band-integrated.

### hopkins07_hard
- quantity: bolometric correction L_bol/L_band for 2-10 keV
- form: L/L_band = c1*(L/1e10 L_sun)^k1 + c2*(L/1e10 L_sun)^k2 ; L = bolometric
- constants: c1=10.83, k1=0.28, c2=6.08, k2=-0.020
- units: L in L_sun
- scatter: lognormal dispersion sigma_log = sigma1*(L_bol/1e9 L_sun)^beta + sigma2 with (0.06, 0.10, 0.08)
- valid: quasar luminosity function compilation of the paper
- source: Hopkins, Richards & Hernquist 2007, arXiv:astro-ph/0605678
- locator: Eq. 2 and Eq. 3
- planner_read: text
- notes: B and 15 um band luminosities are nu*L_nu; X-ray are band-integrated.

### xshen20_bband
- quantity: bolometric correction L_bol/L_band, B band (nu L_nu 4400 A)
- form: L_bol/L_band = c1*(L_bol/1e10 L_sun)^k1 + c2*(L_bol/1e10 L_sun)^k2 ; scatter sigma = s2 + s1*(1/2 + erf((log L_bol - log L0)/(sqrt(2)*s3))/2)
- constants: (c1,k1,c2,k2)=(3.759, -0.361, 9.830, -0.0063); (s1,s2,logL0,s3)=(-0.383, 0.405, 42.39, 2.378)
- units: L_bol: the correction uses L_sun; log L0 is a log luminosity (units as in Fig. 2, erg/s)
- scatter: the erf form above
- valid: L_bol = 30 um to 500 keV; intrinsic (before extinction)
- source: Shen X. et al. 2020, arXiv:2001.02696
- locator: Eq. 4, Eq. 5, Table 1
- planner_read: text
- notes: The order of (s1,s2,logL0,s3) is the order printed in the table head of Table 1.

### xshen20_uv1450
- quantity: bolometric correction L_bol/L_band, UV nu L_nu 1450 A
- form: L_bol/L_band = c1*(L_bol/1e10 L_sun)^k1 + c2*(L_bol/1e10 L_sun)^k2 ; scatter sigma = s2 + s1*(1/2 + erf((log L_bol - log L0)/(sqrt(2)*s3))/2)
- constants: (c1,k1,c2,k2)=(1.862, -0.361, 4.870, -0.0063); (s1,s2,logL0,s3)=(-0.372, 0.405, 42.31, 2.310)
- units: L_bol: the correction uses L_sun; log L0 is a log luminosity (units as in Fig. 2, erg/s)
- scatter: the erf form above
- valid: L_bol = 30 um to 500 keV; intrinsic (before extinction)
- source: Shen X. et al. 2020, arXiv:2001.02696
- locator: Eq. 4, Eq. 5, Table 1
- planner_read: text
- notes: The order of (s1,s2,logL0,s3) is the order printed in the table head of Table 1.

### xshen20_soft
- quantity: bolometric correction L_bol/L_band, 0.5-2 keV
- form: L_bol/L_band = c1*(L_bol/1e10 L_sun)^k1 + c2*(L_bol/1e10 L_sun)^k2 ; scatter sigma = s2 + s1*(1/2 + erf((log L_bol - log L0)/(sqrt(2)*s3))/2)
- constants: (c1,k1,c2,k2)=(5.712, -0.026, 17.67, 0.278); (s1,s2,logL0,s3)=(0.080, 0.180, 44.16, 1.496)
- units: L_bol: the correction uses L_sun; log L0 is a log luminosity (units as in Fig. 2, erg/s)
- scatter: the erf form above
- valid: L_bol = 30 um to 500 keV; intrinsic (before extinction)
- source: Shen X. et al. 2020, arXiv:2001.02696
- locator: Eq. 4, Eq. 5, Table 1
- planner_read: text
- notes: The order of (s1,s2,logL0,s3) is the order printed in the table head of Table 1.

### xshen20_hard
- quantity: bolometric correction L_bol/L_band, 2-10 keV
- form: L_bol/L_band = c1*(L_bol/1e10 L_sun)^k1 + c2*(L_bol/1e10 L_sun)^k2 ; scatter sigma = s2 + s1*(1/2 + erf((log L_bol - log L0)/(sqrt(2)*s3))/2)
- constants: (c1,k1,c2,k2)=(4.073, -0.026, 12.60, 0.278); (s1,s2,logL0,s3)=(0.193, 0.066, 42.99, 1.883)
- units: L_bol: the correction uses L_sun; log L0 is a log luminosity (units as in Fig. 2, erg/s)
- scatter: the erf form above
- valid: L_bol = 30 um to 500 keV; intrinsic (before extinction)
- source: Shen X. et al. 2020, arXiv:2001.02696
- locator: Eq. 4, Eq. 5, Table 1
- planner_read: text
- notes: The order of (s1,s2,logL0,s3) is the order printed in the table head of Table 1.

### xshen20_15um
- quantity: bolometric correction L_bol/L_band, nu L_nu 15 um
- form: L_bol/L_band = c1*(L_bol/1e10 L_sun)^k1 + c2*(L_bol/1e10 L_sun)^k2 ; scatter sigma = s2 + s1*(1/2 + erf((log L_bol - log L0)/(sqrt(2)*s3))/2)
- constants: (c1,k1,c2,k2)=(4.361, -0.361, 11.40, -0.0063); (s1,s2,logL0,s3)=(-0.338, 0.407, 42.16, 2.193)
- units: L_bol: the correction uses L_sun; log L0 is a log luminosity (units as in Fig. 2, erg/s)
- scatter: the erf form above
- valid: L_bol = 30 um to 500 keV; intrinsic (before extinction)
- source: Shen X. et al. 2020, arXiv:2001.02696
- locator: Eq. 4, Eq. 5, Table 1
- planner_read: text
- notes: The order of (s1,s2,logL0,s3) is the order printed in the table head of Table 1.

### lusso12_t1_sp_phot_soft
- quantity: log(L_bol/L_band), type 1, spectro+photo, 0.5-2 keV
- form: y = a1*x + a2*x^2 + a3*x^3 + b ; x = log(L_bol/L_sun) - 12 ; y = log(L_bol/L_band)
- constants: a1,a2,a3,b = 0.239, 0.059, -0.009, b=1.436
- units: x from L_bol in L_sun
- scatter: sigma=0.26 dex
- valid: XMM-COSMOS X-ray selected AGN, about three decades in luminosity
- source: Lusso et al. 2012, arXiv:1206.2642
- locator: Table 2
- planner_read: text
- notes: Row-to-band assignment read from the PDF layout (band column). B band is at 0.44 um. The paper recommends no single row in the text read; the spectro+photo rows are the largest samples.

### lusso12_t1_sp_phot_hard
- quantity: log(L_bol/L_band), type 1, spectro+photo, 2-10 keV
- form: y = a1*x + a2*x^2 + a3*x^3 + b ; x = log(L_bol/L_sun) - 12 ; y = log(L_bol/L_band)
- constants: a1,a2,a3,b = 0.288, 0.111, -0.007, b=1.308
- units: x from L_bol in L_sun
- scatter: sigma=0.26 dex
- valid: XMM-COSMOS X-ray selected AGN, about three decades in luminosity
- source: Lusso et al. 2012, arXiv:1206.2642
- locator: Table 2
- planner_read: text
- notes: Row-to-band assignment read from the PDF layout (band column). B band is at 0.44 um. The paper recommends no single row in the text read; the spectro+photo rows are the largest samples.

### lusso12_t1_sp_phot_b
- quantity: log(L_bol/L_band), type 1, spectro+photo, B band
- form: y = a1*x + a2*x^2 + a3*x^3 + b ; x = log(L_bol/L_sun) - 12 ; y = log(L_bol/L_band)
- constants: a1,a2,a3,b = -0.011, -0.050, 0.065, b=0.769
- units: x from L_bol in L_sun
- scatter: sigma=0.23 dex
- valid: XMM-COSMOS X-ray selected AGN, about three decades in luminosity
- source: Lusso et al. 2012, arXiv:1206.2642
- locator: Table 2
- planner_read: text
- notes: Row-to-band assignment read from the PDF layout (band column). B band is at 0.44 um. The paper recommends no single row in the text read; the spectro+photo rows are the largest samples.

### lusso12_t1_sp_phot_det_soft
- quantity: log(L_bol/L_band), type 1, spectro+photo, 0.5-2 keV detected subsample, 0.5-2 keV
- form: y = a1*x + a2*x^2 + a3*x^3 + b ; x = log(L_bol/L_sun) - 12 ; y = log(L_bol/L_band)
- constants: a1,a2,a3,b = 0.248, 0.061, -0.041, b=1.431
- units: x from L_bol in L_sun
- scatter: sigma=0.26 dex
- valid: XMM-COSMOS X-ray selected AGN, about three decades in luminosity
- source: Lusso et al. 2012, arXiv:1206.2642
- locator: Table 2
- planner_read: text
- notes: Row-to-band assignment read from the PDF layout (band column). B band is at 0.44 um. The paper recommends no single row in the text read; the spectro+photo rows are the largest samples.

### lusso12_t1_sp_phot_det_hard
- quantity: log(L_bol/L_band), type 1, spectro+photo, detected subsample, 2-10 keV
- form: y = a1*x + a2*x^2 + a3*x^3 + b ; x = log(L_bol/L_sun) - 12 ; y = log(L_bol/L_band)
- constants: a1,a2,a3,b = 0.310, 0.114, -0.020, b=1.296
- units: x from L_bol in L_sun
- scatter: sigma=0.25 dex
- valid: XMM-COSMOS X-ray selected AGN, about three decades in luminosity
- source: Lusso et al. 2012, arXiv:1206.2642
- locator: Table 2
- planner_read: text
- notes: Row-to-band assignment read from the PDF layout (band column). B band is at 0.44 um. The paper recommends no single row in the text read; the spectro+photo rows are the largest samples.

### lusso12_t1_sp_phot_det_b
- quantity: log(L_bol/L_band), type 1, spectro+photo, detected subsample, B band
- form: y = a1*x + a2*x^2 + a3*x^3 + b ; x = log(L_bol/L_sun) - 12 ; y = log(L_bol/L_band)
- constants: a1,a2,a3,b = -0.026, -0.037, 0.075, b=0.760
- units: x from L_bol in L_sun
- scatter: sigma=0.22 dex
- valid: XMM-COSMOS X-ray selected AGN, about three decades in luminosity
- source: Lusso et al. 2012, arXiv:1206.2642
- locator: Table 2
- planner_read: text
- notes: Row-to-band assignment read from the PDF layout (band column). B band is at 0.44 um. The paper recommends no single row in the text read; the spectro+photo rows are the largest samples.

### lusso12_t1_spec_soft
- quantity: log(L_bol/L_band), type 1, spectro only, 0.5-2 keV
- form: y = a1*x + a2*x^2 + a3*x^3 + b ; x = log(L_bol/L_sun) - 12 ; y = log(L_bol/L_band)
- constants: a1,a2,a3,b = 0.250, 0.044, -0.023, b=1.455
- units: x from L_bol in L_sun
- scatter: sigma=0.26 dex
- valid: XMM-COSMOS X-ray selected AGN, about three decades in luminosity
- source: Lusso et al. 2012, arXiv:1206.2642
- locator: Table 2
- planner_read: text
- notes: Row-to-band assignment read from the PDF layout (band column). B band is at 0.44 um. The paper recommends no single row in the text read; the spectro+photo rows are the largest samples.

### lusso12_t1_spec_hard
- quantity: log(L_bol/L_band), type 1, spectro only, 2-10 keV
- form: y = a1*x + a2*x^2 + a3*x^3 + b ; x = log(L_bol/L_sun) - 12 ; y = log(L_bol/L_band)
- constants: a1,a2,a3,b = 0.261, 0.108, 0.009, b=1.331
- units: x from L_bol in L_sun
- scatter: sigma=0.25 dex
- valid: XMM-COSMOS X-ray selected AGN, about three decades in luminosity
- source: Lusso et al. 2012, arXiv:1206.2642
- locator: Table 2
- planner_read: text
- notes: Row-to-band assignment read from the PDF layout (band column). B band is at 0.44 um. The paper recommends no single row in the text read; the spectro+photo rows are the largest samples.

### lusso12_t1_spec_b
- quantity: log(L_bol/L_band), type 1, spectro only, B band
- form: y = a1*x + a2*x^2 + a3*x^3 + b ; x = log(L_bol/L_sun) - 12 ; y = log(L_bol/L_band)
- constants: a1,a2,a3,b = 0.041, -0.065, 0.028, b=0.763
- units: x from L_bol in L_sun
- scatter: sigma=0.22 dex
- valid: XMM-COSMOS X-ray selected AGN, about three decades in luminosity
- source: Lusso et al. 2012, arXiv:1206.2642
- locator: Table 2
- planner_read: text
- notes: Row-to-band assignment read from the PDF layout (band column). B band is at 0.44 um. The paper recommends no single row in the text read; the spectro+photo rows are the largest samples.

### lusso12_t1_spec_det_soft
- quantity: log(L_bol/L_band), type 1, spectro, detected, 0.5-2 keV
- form: y = a1*x + a2*x^2 + a3*x^3 + b ; x = log(L_bol/L_sun) - 12 ; y = log(L_bol/L_band)
- constants: a1,a2,a3,b = 0.219, 0.068, 0.007, b=1.444
- units: x from L_bol in L_sun
- scatter: sigma=0.25 dex
- valid: XMM-COSMOS X-ray selected AGN, about three decades in luminosity
- source: Lusso et al. 2012, arXiv:1206.2642
- locator: Table 2
- planner_read: text
- notes: Row-to-band assignment read from the PDF layout (band column). B band is at 0.44 um. The paper recommends no single row in the text read; the spectro+photo rows are the largest samples.

### lusso12_t1_spec_det_hard
- quantity: log(L_bol/L_band), type 1, spectro, detected, 2-10 keV
- form: y = a1*x + a2*x^2 + a3*x^3 + b ; x = log(L_bol/L_sun) - 12 ; y = log(L_bol/L_band)
- constants: a1,a2,a3,b = 0.245, 0.123, 0.024, b=1.321
- units: x from L_bol in L_sun
- scatter: sigma=0.25 dex
- valid: XMM-COSMOS X-ray selected AGN, about three decades in luminosity
- source: Lusso et al. 2012, arXiv:1206.2642
- locator: Table 2
- planner_read: text
- notes: Row-to-band assignment read from the PDF layout (band column). B band is at 0.44 um. The paper recommends no single row in the text read; the spectro+photo rows are the largest samples.

### lusso12_t1_spec_det_b
- quantity: log(L_bol/L_band), type 1, spectro, detected, B band
- form: y = a1*x + a2*x^2 + a3*x^3 + b ; x = log(L_bol/L_sun) - 12 ; y = log(L_bol/L_band)
- constants: a1,a2,a3,b = 0.023, -0.051, 0.043, b=0.754
- units: x from L_bol in L_sun
- scatter: sigma=0.22 dex
- valid: XMM-COSMOS X-ray selected AGN, about three decades in luminosity
- source: Lusso et al. 2012, arXiv:1206.2642
- locator: Table 2
- planner_read: text
- notes: Row-to-band assignment read from the PDF layout (band column). B band is at 0.44 um. The paper recommends no single row in the text read; the spectro+photo rows are the largest samples.

### lusso12_t2_sp_phot_soft
- quantity: log(L_bol/L_band), type 2, spectro+photo, 0.5-2 keV
- form: y = a1*x + a2*x^2 + a3*x^3 + b ; x = log(L_bol/L_sun) - 12 ; y = log(L_bol/L_band)
- constants: a1,a2,a3,b = 0.217, 0.009, -0.010, b=1.399
- units: x from L_bol in L_sun
- scatter: sigma=0.27 dex
- valid: XMM-COSMOS X-ray selected AGN, about three decades in luminosity
- source: Lusso et al. 2012, arXiv:1206.2642
- locator: Table 2
- planner_read: text
- notes: Row-to-band assignment read from the PDF layout (band column). B band is at 0.44 um. The paper recommends no single row in the text read; the spectro+photo rows are the largest samples.

### lusso12_t2_sp_phot_hard
- quantity: log(L_bol/L_band), type 2, spectro+photo, 2-10 keV
- form: y = a1*x + a2*x^2 + a3*x^3 + b ; x = log(L_bol/L_sun) - 12 ; y = log(L_bol/L_band)
- constants: a1,a2,a3,b = 0.230, 0.050, 0.001, b=1.256
- units: x from L_bol in L_sun
- scatter: sigma=0.25 dex
- valid: XMM-COSMOS X-ray selected AGN, about three decades in luminosity
- source: Lusso et al. 2012, arXiv:1206.2642
- locator: Table 2
- planner_read: text
- notes: Row-to-band assignment read from the PDF layout (band column). B band is at 0.44 um. The paper recommends no single row in the text read; the spectro+photo rows are the largest samples.

### lusso12_t2_sp_phot_det_soft
- quantity: log(L_bol/L_band), type 2, spectro+photo, detected, 0.5-2 keV
- form: y = a1*x + a2*x^2 + a3*x^3 + b ; x = log(L_bol/L_sun) - 12 ; y = log(L_bol/L_band)
- constants: a1,a2,a3,b = 0.208, -0.059, -0.038, b=1.455
- units: x from L_bol in L_sun
- scatter: sigma=0.28 dex
- valid: XMM-COSMOS X-ray selected AGN, about three decades in luminosity
- source: Lusso et al. 2012, arXiv:1206.2642
- locator: Table 2
- planner_read: text
- notes: Row-to-band assignment read from the PDF layout (band column). B band is at 0.44 um. The paper recommends no single row in the text read; the spectro+photo rows are the largest samples.

### lusso12_t2_sp_phot_det_hard
- quantity: log(L_bol/L_band), type 2, spectro+photo, detected, 2-10 keV
- form: y = a1*x + a2*x^2 + a3*x^3 + b ; x = log(L_bol/L_sun) - 12 ; y = log(L_bol/L_band)
- constants: a1,a2,a3,b = 0.217, -0.022, -0.027, b=1.289
- units: x from L_bol in L_sun
- scatter: sigma=0.26 dex
- valid: XMM-COSMOS X-ray selected AGN, about three decades in luminosity
- source: Lusso et al. 2012, arXiv:1206.2642
- locator: Table 2
- planner_read: text
- notes: Row-to-band assignment read from the PDF layout (band column). B band is at 0.44 um. The paper recommends no single row in the text read; the spectro+photo rows are the largest samples.

### lusso12_t2_spec_soft
- quantity: log(L_bol/L_band), type 2, spectro, 0.5-2 keV
- form: y = a1*x + a2*x^2 + a3*x^3 + b ; x = log(L_bol/L_sun) - 12 ; y = log(L_bol/L_band)
- constants: a1,a2,a3,b = 0.293, 0.0652, 0.0029, b=1.470
- units: x from L_bol in L_sun
- scatter: sigma=0.25 dex
- valid: XMM-COSMOS X-ray selected AGN, about three decades in luminosity
- source: Lusso et al. 2012, arXiv:1206.2642
- locator: Table 2
- planner_read: text
- notes: Row-to-band assignment read from the PDF layout (band column). B band is at 0.44 um. The paper recommends no single row in the text read; the spectro+photo rows are the largest samples.

### lusso12_t2_spec_hard
- quantity: log(L_bol/L_band), type 2, spectro, 2-10 keV
- form: y = a1*x + a2*x^2 + a3*x^3 + b ; x = log(L_bol/L_sun) - 12 ; y = log(L_bol/L_band)
- constants: a1,a2,a3,b = 0.386, 0.071, -0.010, b=1.395
- units: x from L_bol in L_sun
- scatter: sigma=0.23 dex
- valid: XMM-COSMOS X-ray selected AGN, about three decades in luminosity
- source: Lusso et al. 2012, arXiv:1206.2642
- locator: Table 2
- planner_read: text
- notes: Row-to-band assignment read from the PDF layout (band column). B band is at 0.44 um. The paper recommends no single row in the text read; the spectro+photo rows are the largest samples.

### lusso12_t2_spec_det_soft
- quantity: log(L_bol/L_band), type 2, spectro, detected, 0.5-2 keV
- form: y = a1*x + a2*x^2 + a3*x^3 + b ; x = log(L_bol/L_sun) - 12 ; y = log(L_bol/L_band)
- constants: a1,a2,a3,b = 0.275, 0.104, 0.017, b=1.459
- units: x from L_bol in L_sun
- scatter: sigma=0.25 dex
- valid: XMM-COSMOS X-ray selected AGN, about three decades in luminosity
- source: Lusso et al. 2012, arXiv:1206.2642
- locator: Table 2
- planner_read: text
- notes: Row-to-band assignment read from the PDF layout (band column). B band is at 0.44 um. The paper recommends no single row in the text read; the spectro+photo rows are the largest samples.

### lusso12_t2_spec_det_hard
- quantity: log(L_bol/L_band), type 2, spectro, detected, 2-10 keV
- form: y = a1*x + a2*x^2 + a3*x^3 + b ; x = log(L_bol/L_sun) - 12 ; y = log(L_bol/L_band)
- constants: a1,a2,a3,b = 0.411, 0.086, -0.010, b=1.395
- units: x from L_bol in L_sun
- scatter: sigma=0.23 dex
- valid: XMM-COSMOS X-ray selected AGN, about three decades in luminosity
- source: Lusso et al. 2012, arXiv:1206.2642
- locator: Table 2
- planner_read: text
- notes: Row-to-band assignment read from the PDF layout (band column). B band is at 0.44 um. The paper recommends no single row in the text read; the spectro+photo rows are the largest samples.

### duras20_kx_lbol_type1
- quantity: K_X(L_bol), type 1 ; K_X = L_bol/L(2-10 keV)
- form: K_X = a*[1 + (log(L_bol/L_sun)/b)^c]
- constants: a=12.76 (0.13), b=12.15 (0.01), c=18.78 (0.14)
- units: dimensionless; L in L_sun
- scatter: spread 0.26 dex
- valid: about 7 decades in luminosity, z up to about 4; M_BH form only for lambda_Edd > 1e-2
- source: Duras et al. 2020, arXiv:2001.09984
- locator: Table 1; Eq. 2/3
- planner_read: text
- notes: L_bol is the accretion-powered luminosity (no torus IR re-emission). The functional form of the lambda_Edd and M_BH fits is in the HTML text (page.txt of the same paper). The paper encourages K_X(L_bol).

### duras20_kx_lbol_type2
- quantity: K_X(L_bol), type 2 ; K_X = L_bol/L(2-10 keV)
- form: same
- constants: a=10.85 (0.08), b=11.90 (0.01), c=19.93 (0.29)
- units: dimensionless; L in L_sun
- scatter: spread 0.27 dex
- valid: about 7 decades in luminosity, z up to about 4; M_BH form only for lambda_Edd > 1e-2
- source: Duras et al. 2020, arXiv:2001.09984
- locator: Table 1; Eq. 2/3
- planner_read: text
- notes: L_bol is the accretion-powered luminosity (no torus IR re-emission). The functional form of the lambda_Edd and M_BH fits is in the HTML text (page.txt of the same paper). The paper encourages K_X(L_bol).

### duras20_kx_lbol_general
- quantity: K_X(L_bol), general (type 1 + type 2; recommended) ; K_X = L_bol/L(2-10 keV)
- form: same
- constants: a=10.96 (0.06), b=11.93 (0.01), c=17.79 (0.10)
- units: dimensionless; L in L_sun
- scatter: spread 0.27 dex
- valid: about 7 decades in luminosity, z up to about 4; M_BH form only for lambda_Edd > 1e-2
- source: Duras et al. 2020, arXiv:2001.09984
- locator: Table 1; Eq. 2/3
- planner_read: text
- notes: L_bol is the accretion-powered luminosity (no torus IR re-emission). The functional form of the lambda_Edd and M_BH fits is in the HTML text (page.txt of the same paper). The paper encourages K_X(L_bol).

### duras20_kx_lx_general
- quantity: K_X(L_X), general ; K_X = L_bol/L(2-10 keV)
- form: K_X = a*[1 + (log(L_X/L_sun)/b)^c]
- constants: a=15.33 (0.06), b=11.48 (0.01), c=16.20 (0.16)
- units: dimensionless; L in L_sun
- scatter: spread 0.37 dex
- valid: about 7 decades in luminosity, z up to about 4; M_BH form only for lambda_Edd > 1e-2
- source: Duras et al. 2020, arXiv:2001.09984
- locator: Table 1; Eq. 2/3
- planner_read: text
- notes: L_bol is the accretion-powered luminosity (no torus IR re-emission). The functional form of the lambda_Edd and M_BH fits is in the HTML text (page.txt of the same paper). The paper encourages K_X(L_bol).

### duras20_kx_lambda_edd
- quantity: K_X(lambda_Edd) ; K_X = L_bol/L(2-10 keV)
- form: K_X = a*[1 + (lambda_Edd/b)^c]  (lambda_Edd is LINEAR, not its log)
- constants: a=7.51 (1.34), b=0.05 (0.03), c=0.61 (0.07)
- units: dimensionless; L in L_sun
- scatter: spread 0.31 dex
- valid: about 7 decades in luminosity, z up to about 4; M_BH form only for lambda_Edd > 1e-2
- source: Duras et al. 2020, arXiv:2001.09984
- locator: Table 3; Eq. 2/3
- planner_read: text
- notes: L_bol is the accretion-powered luminosity (no torus IR re-emission). The functional form of the lambda_Edd and M_BH fits is in the HTML text (page.txt of the same paper). The paper encourages K_X(L_bol).

### duras20_kx_mbh
- quantity: K_X(M_BH) ; K_X = L_bol/L(2-10 keV)
- form: K_X = a*[1 + (log(M_BH/M_sun)/b)^c]
- constants: a=16.75 (0.71), b=9.22 (0.08), c=26.14 (3.73)
- units: dimensionless; L in L_sun
- scatter: spread 0.35 dex
- valid: about 7 decades in luminosity, z up to about 4; M_BH form only for lambda_Edd > 1e-2
- source: Duras et al. 2020, arXiv:2001.09984
- locator: Table 3; Eq. 2/3
- planner_read: text
- notes: L_bol is the accretion-powered luminosity (no torus IR re-emission). The functional form of the lambda_Edd and M_BH fits is in the HTML text (page.txt of the same paper). The paper encourages K_X(L_bol).

### duras20_ko_lbol
- quantity: optical correction K_O = L_bol/L_B(4400 A), constant with L_bol
- form: K_O = k
- constants: k=5.13 (0.10)
- units: dimensionless
- scatter: spread 0.26 dex
- valid: type 1 AGN of the paper
- source: Duras et al. 2020, arXiv:2001.09984
- locator: Table 2 or Table 4
- planner_read: text
- notes: B band at 4400 A.

### duras20_ko_lo
- quantity: K_O constant with L_O
- form: K_O = k
- constants: k=5.18 (0.12)
- units: dimensionless
- scatter: spread 0.27 dex
- valid: type 1 AGN of the paper
- source: Duras et al. 2020, arXiv:2001.09984
- locator: Table 2 or Table 4
- planner_read: text
- notes: B band at 4400 A.

### duras20_ko_lambda_edd
- quantity: K_O constant with lambda_Edd
- form: K_O = k
- constants: k=5.10 (0.13)
- units: dimensionless
- scatter: spread 0.22 dex
- valid: type 1 AGN of the paper
- source: Duras et al. 2020, arXiv:2001.09984
- locator: Table 2 or Table 4
- planner_read: text
- notes: B band at 4400 A.

### duras20_ko_mbh
- quantity: K_O constant with M_BH
- form: K_O = k
- constants: k=5.05 (0.35)
- units: dimensionless
- scatter: spread 0.21 dex
- valid: type 1 AGN of the paper
- source: Duras et al. 2020, arXiv:2001.09984
- locator: Table 2 or Table 4
- planner_read: text
- notes: B band at 4400 A.

### duras20_forms
- quantity: the functional forms of the Duras K_X fits
- form: K_X(X) = a*[1+(X/b)^c] with X = log(L_bol/L_sun), log(L_X/L_sun), lambda_Edd, or log(M_BH/M_sun)
- constants: none (forms only)
- units: see duras20_kx_* blocks
- scatter: see those blocks
- valid: see those blocks
- source: Duras et al. 2020, arXiv:2001.09984
- locator: Eq. 2, 3 and the two unnumbered/later equations of Section 4
- planner_read: text

### heckman04_oiii
- quantity: bolometric correction from observed [O III] 5007
- form: L_bol = k * L_[OIII] ; L_[OIII] NOT corrected for extinction
- constants: k about 3500 (variance printed as 0.38 dex)
- units: erg/s
- scatter: 0.38 dex
- valid: type 1 Seyferts and low-z quasars
- source: Heckman et al. 2004, arXiv:astro-ph/0406218
- locator: Section on bolometric correction
- planner_read: text
- notes: Raw (uncorrected) flux.

### kh09_oiii_corrected
- quantity: bolometric correction from extinction-corrected [O III] 5007
- form: L_bol = k * L_[OIII],corr
- constants: k about 600 (adopted); ranges 600-800 expected and 500-800 from mid-IR/X-ray data
- units: erg/s
- scatter: none given
- valid: AGN with log L[OIII]/M_BH > -0.5 (L in L_sun convention of that paper)
- source: Kauffmann & Heckman 2009, arXiv:0812.1224
- locator: Section 2; Section 5
- planner_read: text
- notes: k=600 also restated by Heckman & Best 2014 (file 1403.4620). Do not mix with the 3500 of the uncorrected line.

### ho08_halpha_llagn_as_stated
- quantity: bolometric correction to extinction-corrected H-alpha, low-luminosity AGN
- form: L_bol = k * L_Halpha
- constants: k about 220
- units: erg/s
- scatter: none given
- valid: low-luminosity AGN
- source: Ho 2008, AS STATED BY Kauffmann & Heckman 2009, arXiv:0812.1224
- locator: Section 2
- planner_read: text
- notes: Secondary statement;

### lamastra09_oiii
- quantity: [O III] bolometric correction by luminosity bin
- form: L_bol = C_OIII * L_[OIII],corr (extinction corrected)
- constants: C_OIII=87 (log L_OIII 38-40), 142 (40-42), 454 (42-44)
- units: log L_OIII in erg/s
- scatter: none given (LX-LOIII relation has 0.63 dex dispersion)
- valid: derived with Marconi 2004 X-ray correction
- source: Lamastra et al. 2009, arXiv:0905.4439
- locator: Abstract; Section 2
- planner_read: text
- notes: The paper cautions that the X-ray correction used may carry large uncertainty.

### pennell17_oiii_unity
- quantity: [O III] bolometric correction, unit slope
- form: log L_iso = log L_[OIII] + 3.532 ; L_iso/L_[OIII] = 3400
- constants: offset=3.532 (0.059); ratio 3400
- units: erg/s; observed [O III], no extinction correction
- scatter: residual standard deviation 0.47 dex
- valid: type 1 quasars of the Shang SED sample
- source: Pennell, Runnoe & Brotherton 2017, arXiv:1703.03431
- locator: Eq. 1 and 2
- planner_read: text
- notes: L_iso assumes isotropy.

### pennell17_oiii_fe2
- quantity: [O III] correction with Fe II strength
- form: log L_iso = (0.7144) log L_[OIII] + (0.4838) log R_FeII + 15.702
- constants: 0.7144 (0.1170), 0.4838 (0.2007), 15.702 (4.975)
- units: erg/s
- scatter: 0.36 dex residual sd
- valid: type 1 only (R_FeII not measurable in type 2)
- source: Pennell, Runnoe & Brotherton 2017, arXiv:1703.03431
- locator: Eq. 4 / Eq. 7
- planner_read: text
- notes: The paper recommends its Eq. 3 (second in its list, the [O III]-only nonzero-intercept form) for type 2; that equation was not extracted here.

### sternlaor12_bha
- quantity: bolometric luminosity from broad H-alpha
- form: L_bol = 130 * L_bHalpha
- constants: k=130
- units: erg/s
- scatter: none given
- valid: type 1 AGN, log L_bHalpha about 40-44
- source: Stern & Laor 2012 (Type 1 AGN at low z I), arXiv:1203.3158
- locator: Eq. 6
- planner_read: text
- notes: Derived from the Richards 2006 SED scaling.

### gh05_lha_l5100
- quantity: broad+narrow H-alpha luminosity from L5100
- form: L_Ha = 5.25e42 * (L5100/1e44)^1.157 erg/s
- constants: 5.25e42 (0.02e42), 1.157 (0.005)
- units: erg/s; L5100 = lambda*L_lambda
- scatter: see paper
- valid: reverberation-mapped and SDSS sample of the paper
- source: Greene & Ho 2005, arXiv:astro-ph/0508335
- locator: Eq. 1
- planner_read: text
- notes: L5100 is the independent variable.

### gh05_lhb_l5100
- quantity: H-beta luminosity from L5100
- form: L_Hb = 1.425e42 * (L5100/1e44)^1.133 erg/s
- constants: 1.425e42 (0.007e42), 1.133 (0.005)
- units: erg/s
- scatter: see paper
- valid: as above
- source: Greene & Ho 2005, arXiv:astro-ph/0508335
- locator: Eq. 2
- planner_read: text
- notes: -

### gh07_lbol_halpha
- quantity: bolometric luminosity from H-alpha (the fixed H-alpha form)
- form: L_bol = 2.34e44 * (L_Ha/1e42)^0.86 erg/s ; built from L_bol = 9.8*L_5100 (McLure & Dunlop 2004)
- constants: 2.34e44, exponent 0.86; 9.8
- units: erg/s
- scatter: none given
- valid: broad-line AGN of the paper
- source: Greene & Ho 2007, arXiv:0705.0020
- locator: Section 3
- planner_read: text
- notes: No H-alpha based L_bol was found in the group-methods note (it uses 9.26*L5100, W3*8 and 3500*[O III]); this is the source form of a fixed H-alpha correction.

### alpha_ox_definition
- quantity: optical-to-X-ray spectral index
- form: alpha_ox = log(f_2keV/f_2500)/log(nu_2keV/nu_2500) = 0.3838*log(f_2keV/f_2500) (negative for AGN)
- constants: 0.3838 = 1/log10(nu_2keV/nu_2500)
- units: f = flux density per unit frequency
- scatter: -
- valid: definition
- source: definition (printed by Just et al. 2007)
- locator: -
- planner_read: derived (no source text; from the definition)
- notes: nu_2keV = 2 keV/h = 4.836e17 Hz; nu_2500 = c/2500 A = 1.199e15 Hz; log10 ratio = 2.6055; 1/2.6055 = 0.3838. Sign hazard: Lusso 2010 and Lusso & Risaliti 2016 use the minus sign (positive alpha_ox).

### just07_alphaox_def_printed
- quantity: printed definition of alpha_ox
- form: alpha_ox = 0.3838 log(f_2keV/f_2500)
- constants: 0.3838
- units: -
- scatter: -
- valid: -
- source: Just et al. 2007, arXiv:0705.3059
- locator: Eq. 1 area
- planner_read: text
- notes: Negative convention.

### just07_alphaox_luv
- quantity: alpha_ox from L2500
- form: alpha_ox = m*log L_2500 + q
- constants: m=-0.140 (0.007), q=2.705 (0.212)
- units: L in erg/s/Hz
- scatter: intrinsic dispersion of alpha_ox 0.10 is printed for the 51 luminous non-BAL RQQs only
- valid: combined sample of 372 radio-quiet quasars (with censored data, ASURV EM)
- source: Just et al. 2007, arXiv:0705.3059
- locator: Eq. 3
- planner_read: text
- notes: H0=70, Omega_M=0.3 (paper section 1).

### just07_alphaox_lx
- quantity: alpha_ox from L2keV
- form: alpha_ox = m*log L_2keV + q
- constants: m=-0.093 (0.014), q=0.899 (0.359)
- units: L in erg/s/Hz
- scatter: intrinsic dispersion of alpha_ox 0.10 is printed for the 51 luminous non-BAL RQQs only
- valid: combined sample of 372 radio-quiet quasars (with censored data, ASURV EM)
- source: Just et al. 2007, arXiv:0705.3059
- locator: Eq. 4
- planner_read: text
- notes: H0=70, Omega_M=0.3 (paper section 1).

### just07_lx_luv
- quantity: L2keV from L2500, L2keV dependent
- form: log L_2keV = m*log L_2500 + q
- constants: m=0.636 (0.018), q=7.055 (0.553)
- units: L in erg/s/Hz
- scatter: intrinsic dispersion of alpha_ox 0.10 is printed for the 51 luminous non-BAL RQQs only
- valid: combined sample of 372 radio-quiet quasars (with censored data, ASURV EM)
- source: Just et al. 2007, arXiv:0705.3059
- locator: Eq. 5
- planner_read: text
- notes: H0=70, Omega_M=0.3 (paper section 1).

### just07_luv_lx
- quantity: inverse regression (L2500 dependent) rewritten as L2keV
- form: log L_2keV = m*log L_2500 + q
- constants: m=0.808 (0.021), q=1.847 (0.694)
- units: L in erg/s/Hz
- scatter: intrinsic dispersion of alpha_ox 0.10 is printed for the 51 luminous non-BAL RQQs only
- valid: combined sample of 372 radio-quiet quasars (with censored data, ASURV EM)
- source: Just et al. 2007, arXiv:0705.3059
- locator: Eq. 6
- planner_read: text
- notes: H0=70, Omega_M=0.3 (paper section 1).

### just07_bisector
- quantity: bisector
- form: log L_2keV = m*log L_2500 + q
- constants: m=0.709 (0.010), q=4.822 (0.627)
- units: L in erg/s/Hz
- scatter: intrinsic dispersion of alpha_ox 0.10 is printed for the 51 luminous non-BAL RQQs only
- valid: combined sample of 372 radio-quiet quasars (with censored data, ASURV EM)
- source: Just et al. 2007, arXiv:0705.3059
- locator: Eq. 7
- planner_read: text
- notes: H0=70, Omega_M=0.3 (paper section 1).

### steffen06_lx_luv
- quantity: L2keV from L2500 (L2keV dependent)
- form: log l_2keV = m*log l_2500 + q
- constants: m=0.64 (0.02), q=6.87 (0.63)
- units: l in erg/s/Hz
- scatter: see paper
- valid: 333 AGN full sample
- source: Steffen et al. 2006, arXiv:astro-ph/0602407
- locator: Eq. 1a
- planner_read: text
- notes: H0=70, Omega_M=0.3. Lusso & Risaliti 2016 quote the S06 slope as 0.642 (0.021).

### steffen06_luv_lx
- quantity: inverse regression
- form: log l_2keV = m*log l_2500 + q
- constants: m=0.82 (0.02), q=1.74 (0.75)
- units: l in erg/s/Hz
- scatter: see paper
- valid: 333 AGN full sample
- source: Steffen et al. 2006, arXiv:astro-ph/0602407
- locator: Eq. 1b
- planner_read: text
- notes: H0=70, Omega_M=0.3. Lusso & Risaliti 2016 quote the S06 slope as 0.642 (0.021).

### steffen06_bisector
- quantity: ILS bisector (shown as the best fit)
- form: log l_2keV = m*log l_2500 + q
- constants: m=0.72 (0.01), q=4.53 (0.69)
- units: l in erg/s/Hz
- scatter: see paper
- valid: 333 AGN full sample
- source: Steffen et al. 2006, arXiv:astro-ph/0602407
- locator: Eq. 1c
- planner_read: text
- notes: H0=70, Omega_M=0.3. Lusso & Risaliti 2016 quote the S06 slope as 0.642 (0.021).

### steffen06_alphaox_luv
- quantity: alpha_ox from l2500
- form: alpha_ox = m*log l_2500 + q
- constants: m=-0.137 (0.008), q=2.638 (0.240)
- units: l in erg/s/Hz
- scatter: see paper
- valid: full sample
- source: Steffen et al. 2006, arXiv:astro-ph/0602407
- locator: Eq. 2
- planner_read: text
- notes: Negative convention.

### lusso16_linmix_g19
- quantity: LINMIX fit, cleanest sample (E(B-V)<=0.1, S/N>5, 1.9<=Gamma_X<=2.8), 743 quasars
- form: log L_2keV = gamma*log L_2500 + beta
- constants: gamma=0.642 (0.015), beta=6.965 (+0.461 -0.465)
- units: monochromatic luminosities in erg/s/Hz; H0=70, Omega_M=0.3, Omega_L=0.7
- scatter: dispersion 0.24 dex
- valid: SDSS quasars with X-ray detections
- source: Lusso & Risaliti 2016, arXiv:1602.01090
- locator: Table 4
- planner_read: text
- notes: This is the paper's tightest sample. The table columns are LINMIX (gamma,beta,f,sigma) then ODR (gamma,beta,sigma).

### lusso16_linmix_g16
- quantity: LINMIX fit, 1.6<=Gamma_X<=2.8, 1298 quasars
- form: log L_2keV = gamma*log L_2500 + beta
- constants: gamma=0.596 (0.014), beta=8.392 (+0.415 -0.398)
- units: monochromatic luminosities in erg/s/Hz; H0=70, Omega_M=0.3, Omega_L=0.7
- scatter: dispersion 0.28 dex
- valid: SDSS quasars with X-ray detections
- source: Lusso & Risaliti 2016, arXiv:1602.01090
- locator: Table 4
- planner_read: text
- notes: The table columns are LINMIX (gamma,beta,f,sigma) then ODR (gamma,beta,sigma).

### lusso16_odr_g16
- quantity: ODR fit, 1.6<=Gamma_X<=2.8, 1298 quasars
- form: log L_2keV = gamma*log L_2500 + beta
- constants: gamma=0.634 (0.012), beta=7.332 (0.365)
- units: monochromatic luminosities in erg/s/Hz; H0=70, Omega_M=0.3, Omega_L=0.7
- scatter: dispersion 0.3 dex
- valid: SDSS quasars with X-ray detections
- source: Lusso & Risaliti 2016, arXiv:1602.01090
- locator: Table 4
- planner_read: text
- notes: ODR estimator. The table columns are LINMIX (gamma,beta,f,sigma) then ODR (gamma,beta,sigma).

### lusso16_odr_g19
- quantity: ODR fit, 1.9<=Gamma_X<=2.8, 743 quasars
- form: log L_2keV = gamma*log L_2500 + beta
- constants: gamma=0.667 (0.013), beta=6.246 (0.378)
- units: monochromatic luminosities in erg/s/Hz; H0=70, Omega_M=0.3, Omega_L=0.7
- scatter: dispersion 0.24 dex
- valid: SDSS quasars with X-ray detections
- source: Lusso & Risaliti 2016, arXiv:1602.01090
- locator: Table 4
- planner_read: text
- notes: ODR estimator. The table columns are LINMIX (gamma,beta,f,sigma) then ODR (gamma,beta,sigma).

### lusso16_linmix_main
- quantity: LINMIX, main sample 2153
- form: log L_2keV = gamma*log L_2500 + beta
- constants: gamma=0.583 (0.014), beta=8.697 (+0.415 -0.412)
- units: monochromatic luminosities in erg/s/Hz; H0=70, Omega_M=0.3, Omega_L=0.7
- scatter: dispersion 0.42 dex
- valid: SDSS quasars with X-ray detections
- source: Lusso & Risaliti 2016, arXiv:1602.01090
- locator: Table 4
- planner_read: text
- notes: Uncut sample. The table columns are LINMIX (gamma,beta,f,sigma) then ODR (gamma,beta,sigma).

### lusso16_linmix_ebv
- quantity: LINMIX, E(B-V)<=0.1, 1898
- form: log L_2keV = gamma*log L_2500 + beta
- constants: gamma=0.596 (0.016), beta=8.279 (+0.460 -0.478)
- units: monochromatic luminosities in erg/s/Hz; H0=70, Omega_M=0.3, Omega_L=0.7
- scatter: dispersion 0.4 dex
- valid: SDSS quasars with X-ray detections
- source: Lusso & Risaliti 2016, arXiv:1602.01090
- locator: Table 4
- planner_read: text
- notes: The table columns are LINMIX (gamma,beta,f,sigma) then ODR (gamma,beta,sigma).

### lusso16_linmix_sn5
- quantity: LINMIX, E(B-V)<=0.1 and S/N>5, 1683
- form: log L_2keV = gamma*log L_2500 + beta
- constants: gamma=0.589 (0.015), beta=8.539 (+0.456 -0.465)
- units: monochromatic luminosities in erg/s/Hz; H0=70, Omega_M=0.3, Omega_L=0.7
- scatter: dispersion 0.35 dex
- valid: SDSS quasars with X-ray detections
- source: Lusso & Risaliti 2016, arXiv:1602.01090
- locator: Table 4
- planner_read: text
- notes: The table columns are LINMIX (gamma,beta,f,sigma) then ODR (gamma,beta,sigma).

### lusso10_alphaox_def
- quantity: alpha_ox in positive convention
- form: alpha_ox = -log(L_2keV/L_2500)/2.605
- constants: 2.605
- units: L_nu
- scatter: -
- valid: definition
- source: Lusso et al. 2010, arXiv:0912.4166
- locator: Eq. 1
- planner_read: text
- notes: Positive for AGN.

### lusso10_alphaox_luv
- quantity: alpha_ox(L2500), positive convention
- form: alpha_ox = 0.154 log L_2500 - 3.176
- constants: 0.154 (0.010), -3.176 (0.223)
- units: erg/s/Hz (luminosities); dimensionless
- scatter: dispersion 0.18
- valid: XMM-COSMOS type 1 AGN (322 spectroscopic + 223 photometric)
- source: Lusso et al. 2010, arXiv:0912.4166
- locator: Eq. 7
- planner_read: text
- notes: OLS(Y|X). Delta alpha_ox = alpha_ox - alpha_ox(L2500).

### lusso10_lx_luv_yx
- quantity: L2keV from L2500, OLS(Y|X)
- form: log L_2keV = m log L_2500 + q
- constants: m=0.599 (0.027), q=8.275 (0.801)
- units: erg/s/Hz (luminosities); dimensionless
- scatter: see paper
- valid: XMM-COSMOS type 1 AGN (322 spectroscopic + 223 photometric)
- source: Lusso et al. 2010, arXiv:0912.4166
- locator: Eq. 4 area
- planner_read: text
- notes: -

### lusso10_lx_luv_xy
- quantity: inverse regression
- form: log L_2keV = m log L_2500 + q
- constants: m=0.952 (0.033), q=-2.138 (0.975)
- units: erg/s/Hz (luminosities); dimensionless
- scatter: see paper
- valid: XMM-COSMOS type 1 AGN (322 spectroscopic + 223 photometric)
- source: Lusso et al. 2010, arXiv:0912.4166
- locator: Eq. 5 area
- planner_read: text
- notes: -

### lusso10_lx_luv_bisector
- quantity: bisector
- form: log L_2keV = m log L_2500 + q
- constants: m=0.760 (0.022), q=3.508 (0.641)
- units: erg/s/Hz (luminosities); dimensionless
- scatter: dispersion 0.37
- valid: XMM-COSMOS type 1 AGN (322 spectroscopic + 223 photometric)
- source: Lusso et al. 2010, arXiv:0912.4166
- locator: Eq. 6
- planner_read: text
- notes: The relation the paper states as confirmed.

### lusso10_alphaox_lambda
- quantity: alpha_ox from Eddington ratio
- form: alpha_ox = m log lambda_Edd + q
- constants: m=0.133 (0.023), q=1.529 (0.028)
- units: erg/s/Hz (luminosities); dimensionless
- scatter: see paper
- valid: XMM-COSMOS type 1 AGN (322 spectroscopic + 223 photometric)
- source: Lusso et al. 2010, arXiv:0912.4166
- locator: Section 6
- planner_read: text
- notes: L_Edd=1.38e38 M/M_sun.

### lusso10_kbol_lambda
- quantity: 2-10 keV bolometric correction from Eddington ratio
- form: log k_bol = m log lambda_Edd + q
- constants: m=0.643 (0.043), q=2.032 (0.053)
- units: erg/s/Hz (luminosities); dimensionless
- scatter: see paper
- valid: XMM-COSMOS type 1 AGN (322 spectroscopic + 223 photometric)
- source: Lusso et al. 2010, arXiv:0912.4166
- locator: Eq. 14
- planner_read: text
- notes: Bisector; type 1; L_Edd=1.38e38 M/M_sun.

### powerlaw_kcorrection
- quantity: rest-frame luminosity and band conversion for a power-law photon spectrum N(E) ~ E^-Gamma
- form: L(E1-E2 rest) = 4 pi D_L^2 F(E1-E2 obs) (1+z)^(Gamma-2) ; F(a-b)/F(c-d) = (b^(2-G)-a^(2-G))/(d^(2-G)-c^(2-G)); G=2: ln(b/a)/ln(d/c)
- constants: none
- units: F energy flux
- scatter: -
- valid: single power law, no absorption
- source: exact mathematics
- locator: -
- planner_read: derived (no source text; from the definition)
- notes: Energy flux density ~ E^(1-G). Integrate E^(1-G) from a to b. Observed band E1-E2 corresponds to rest (1+z)E1-(1+z)E2, which is (1+z)^(2-G) times the rest E1-E2 luminosity. f_E(E0) = F(a-b)(2-G)E0^(1-G)/(b^(2-G)-a^(2-G)).

### hardness_ratio_definitions
- quantity: simple ratio, colour, fractional hardness
- form: R = S/H ; C = log10(S/H) ; HR = (H-S)/(H+S)
- constants: none
- units: S, H = source counts in soft and hard bands
- scatter: Bayesian Poisson posterior (no closed Gaussian error)
- valid: low counts allowed by the Bayesian method
- source: Park et al. 2006, arXiv:astro-ph/0606247
- locator: Eq. 1
- planner_read: text
- notes: Sign: HR positive = hard. Background and area ratio enter separately.

### hardness_ratio_gaussian_error
- quantity: Gaussian error of HR (high counts)
- form: sigma_HR = 2 sqrt(H^2 sS^2 + S^2 sH^2)/(H+S)^2
- constants: none
- units: counts
- scatter: -
- valid: high counts only
- source: exact first-order propagation
- locator: -
- planner_read: derived (no source text; from the definition)
- notes: dHR/dH = 2S/(H+S)^2 ; dHR/dS = -2H/(H+S)^2 ; add in quadrature.

### brightman13_gamma_lambda
- quantity: photon index from Eddington ratio
- form: Gamma = 0.32 log lambda_Edd + 2.27
- constants: 0.32 (0.05), 2.27 (0.06)
- units: Gamma over 2-10 keV; lambda_Edd = L_bol/L_Edd
- scatter: see paper
- valid: broad-line radio-quiet AGN, COSMOS and E-CDF-S, z up to about 2
- source: Brightman et al. 2013, arXiv:1305.3917
- locator: abstract area; Section 3
- planner_read: text
- notes: Per-line fits: H-alpha 0.34 (0.07), 2.34 (0.09); Mg II 0.35 (0.05), 2.28 (0.06). L_Edd=1.26e38.

### brightman13_gamma_fwhm
- quantity: photon index from line width
- form: Gamma = -0.69 log(FWHM/km s^-1) + 4.44
- constants: -0.69 (0.11), 4.44 (0.42)
- units: FWHM km/s
- scatter: see paper
- valid: sample of the paper
- source: Brightman et al. 2013, arXiv:1305.3917
- locator: Section 3
- planner_read: text
- notes: Separate fits: H-alpha (-0.49 (0.14), 3.72 (0.53)), Mg II (-1.02 (0.15), 5.70 (0.54)).

### shemmer08_gamma_lambda
- quantity: photon index from Eddington ratio
- form: Gamma = 0.31 log(L/L_Edd) + 2.11
- constants: 0.31 (0.01), 2.11 (0.01)
- units: dimensionless
- scatter: see paper
- valid: 35 moderate-to-high-luminosity radio-quiet AGN
- source: Shemmer et al. 2008, arXiv:0804.0803
- locator: Section 3
- planner_read: text
- notes: Photon index in hard X-rays. Inverse fit printed: log lambda = (0.9±0.3)Gamma - (2.4±0.6).

### trakhtenbrot17_bcesyx
- quantity: Gamma from lambda_Edd (BASS), BCES(Y|X)
- form: Gamma_tot = 0.167 log(L/L_Edd) + 2.00
- constants: 0.167 (0.04), 2.00 (0.05)
- units: L_bol = 20*L_2-10 ; L_Edd = 1.3e38 M/M_sun
- scatter: residual sd about 0.25 or more
- valid: 228 BASS AGN
- source: Trakhtenbrot et al. 2017, arXiv:1705.01550
- locator: Eq. 2
- planner_read: text
- notes: The paper stresses that the relation is weak. BCES bisector: alpha=0.444 (0.060), beta=2.34 (0.077). FITEXY with intrinsic scatter 0.24: alpha=0.167 (0.029), beta=2.004 (0.038).

### lehmer10_xrb
- quantity: 2-10 keV luminosity of X-ray binaries from M* and SFR
- form: L_HX = alpha*M* + beta*SFR
- constants: alpha=(9.05±0.37)e28 erg/s/M_sun ; beta=(1.62±0.22)e39 erg/s/(M_sun/yr)
- units: 2-10 keV; M* in M_sun; SFR M_sun/yr; Kroupa (2001) IMF; H0=70, Omega_M=0.3
- scatter: 0.34 dex
- valid: local galaxies including LIRGs
- source: Lehmer et al. 2010, arXiv:1009.3943
- locator: abstract; Section 5
- planner_read: text
- notes: -

### lehmer16_cdfs
- quantity: 2-10 keV XRB luminosity with redshift, CDF-S data only
- form: L_2-10(XRB) = alpha0 (1+z)^gamma M* + beta0 (1+z)^delta SFR
- constants: log alpha0=29.30 (0.28), log beta0=39.40 (0.08), gamma=2.19 (0.99), delta=1.02 (0.22)
- units: erg/s; M_sun; M_sun/yr; Kroupa IMF
- scatter: residual 0.17 dex for stacked population averages; galaxy-to-galaxy 0.2-0.4 dex expected
- valid: stacked CDF-S galaxies (and local)
- source: Lehmer et al. 2016, arXiv:1604.06461
- locator: Eq. 15, Section 6 and Table 3
- planner_read: text
- notes: delta=1.02 printed on the next line of the CDF-S fit.

### lehmer16_l10_cdfs
- quantity: same, local Lehmer 2010 sample plus CDF-S
- form: L_2-10(XRB) = alpha0 (1+z)^gamma M* + beta0 (1+z)^delta SFR
- constants: log alpha0=29.37 (0.15), log beta0=39.28 (0.05), gamma=2.03 (0.60), delta=1.31 (0.13)
- units: erg/s; M_sun; M_sun/yr; Kroupa IMF
- scatter: residual 0.17 dex for stacked population averages; galaxy-to-galaxy 0.2-0.4 dex expected
- valid: stacked CDF-S galaxies (and local)
- source: Lehmer et al. 2016, arXiv:1604.06461
- locator: Eq. 15, Section 6 and Table 3
- planner_read: text
- notes: delta=1.02 printed on the next line of the CDF-S fit.

### mineo14_lx_sfr
- quantity: total (gas + binaries) 0.5-8 keV luminosity from SFR
- form: L_X(0.5-8) = K*SFR
- constants: K=(4.0±0.4)e39 erg/s per M_sun/yr
- units: IMF: see paper (not extracted)
- scatter: large scatter of points; the fit depends on log or linear space
- valid: 54 star-forming galaxies, z up to about 1
- source: Mineo, Gilfanov, Lehmer et al. 2014, arXiv:1207.2157
- locator: Eq. 4
- planner_read: text
- notes: Linear-space fit gives 2.7±0.2e39 and mean of ratios 5.4±0.6e39. This is Paper III of the series (HMXB-only value of Paper I about 2.6e39).

### ranalli03_sfr_soft
- quantity: SFR from 0.5-2 keV
- form: SFR = 2.2e-40 L_0.5-2
- constants: 2.2e-40
- units: L in erg/s; SFR M_sun/yr for stars M>5 M_sun (Condon 1992 / Kennicutt 1998 scale)
- scatter: dispersion about 0.27-0.30 dex for the underlying correlations
- valid: nearby star-forming galaxies
- source: Ranalli, Comastri & Setti 2003, arXiv:astro-ph/0211304
- locator: Eq. 14
- planner_read: text
- notes: SFR definition is M>5 M_sun stars: not directly the total SFR of a Kroupa IMF.

### ranalli03_sfr_hard
- quantity: SFR from 2-10 keV
- form: SFR = 2.0e-40 L_2-10
- constants: 2.0e-40
- units: L in erg/s; SFR M_sun/yr for stars M>5 M_sun (Condon 1992 / Kennicutt 1998 scale)
- scatter: dispersion about 0.27-0.30 dex for the underlying correlations
- valid: nearby star-forming galaxies
- source: Ranalli, Comastri & Setti 2003, arXiv:astro-ph/0211304
- locator: Eq. 15
- planner_read: text
- notes: SFR definition is M>5 M_sun stars: not directly the total SFR of a Kroupa IMF.

### gandhi09_mir_x_norm
- quantity: 12.3 um nuclear luminosity from 2-10 keV
- form: log(L_MIR/1e43) = 0.19 + 1.11 log(L_X/1e43)
- constants: 0.19 (0.05), 1.11 (0.07)
- units: erg/s; L_MIR = nu L_nu at 12.3 um
- scatter: sigma_r = 0.23 dex for the 22 well-resolved sources
- valid: 22 well-resolved local Seyfert cores
- source: Gandhi et al. 2009, arXiv:0902.2777
- locator: Eq. 2
- planner_read: text
- notes: Well-resolved sample including Compton-thick.

### gandhi09_mir_x_abs
- quantity: same fit without normalisation
- form: log L_MIR = -4.37 + 1.106 log L_X
- constants: -4.37 (3.08), 1.106 (0.071)
- units: erg/s
- scatter: as above
- valid: as above
- source: Gandhi et al. 2009, arXiv:0902.2777
- locator: below Eq. 2
- planner_read: text

### gandhi09_fbol_mir
- quantity: mid-IR bolometric correction
- form: log f_MIR = 1.24 + 0.16 x + 0.012 x^2 - 0.0015 x^3 ; x = log(L_bol/L_sun) - 12
- constants: see form; L_sun = 3.826e33 erg/s
- units: L_bol/L_MIR
- scatter: uncertainty by Monte Carlo, see paper
- valid: Sy luminosities probed
- source: Gandhi et al. 2009, arXiv:0902.2777
- locator: Eq. 5
- planner_read: text
- notes: Combines Eq. 2 with Marconi 2004.

### asmus15_mir_from_x
- quantity: nuclear 12 um luminosity from intrinsic 2-10 keV
- form: log(L12/1e43) = 0.33 + 0.97 log(L_X/1e43)
- constants: a=0.33 (0.04), b=0.97 (0.03); detections only: 0.33 (0.03), 0.98 (0.03)
- units: erg/s
- scatter: observed 0.39 dex, intrinsic 0.33 dex
- valid: reliable AGN sample of the MIR atlas
- source: Asmus et al. 2015, arXiv:1508.05065
- locator: Eq. 1
- planner_read: text
- notes: X is the independent variable.

### asmus15_x_from_mir
- quantity: intrinsic 2-10 keV from nuclear 12 um (the paper's recommended predictor)
- form: log(L_X/1e43) = -0.32 + 0.95 log(L12/1e43)
- constants: -0.32 (0.03), 0.95 (0.03)
- units: erg/s
- scatter: see paper
- valid: as above
- source: Asmus et al. 2015, arXiv:1508.05065
- locator: Eq. 2
- planner_read: text
- notes: Use this, not the algebraic inverse of Eq. 1.

### stern15_lx_l6um
- quantity: 2-10 keV luminosity from 6 um
- form: log L_2-10 = 40.981 + 1.024 x - 0.047 x^2 ; x = log(nu L_nu(6um)/1e41 erg/s)
- constants: 40.981, 1.024, -0.047 (no errors)
- units: erg/s
- scatter: none given in the lines read
- valid: low-luminosity Seyferts to luminous quasars; H0=70
- source: Stern 2015, arXiv:1506.00162
- locator: Section 3.2
- planner_read: text

### chen17_bilinear_low
- quantity: detected type 1 AGN, L6 < 10^44.79
- form: log L_X = 0.84 log(L6/1e45) + 44.60
- constants: 0.84 (0.03), 44.60 (0.01)
- units: erg/s; L6 = rest 6 um luminosity (read it as monochromatic nu L_nu; confirm)
- scatter: see paper
- valid: 2509 X-ray detected type 1 AGN; non-detections not included
- source: Chen et al. 2017, arXiv:1701.05207
- locator: Eq. 2
- planner_read: text
- notes: Does not include X-ray non-detections.

### chen17_bilinear_high
- quantity: detected type 1 AGN, L6 >= 10^44.79
- form: log L_X = 0.40 log(L6/1e45) + 44.51
- constants: 0.40 (0.03), 44.51 (0.01); break log L6 = 44.79 (0.11)
- units: erg/s; L6 = rest 6 um luminosity (read it as monochromatic nu L_nu; confirm)
- scatter: see paper
- valid: 2509 X-ray detected type 1 AGN; non-detections not included
- source: Chen et al. 2017, arXiv:1701.05207
- locator: Eq. 2
- planner_read: text
- notes: Does not include X-ray non-detections.

### chen17_stack
- quantity: average L_X at L6 from stacking
- form: log L_X = 0.51 log(L6/1e45) + 44.23
- constants: 0.51 (0.06), 44.23 (0.05)
- units: erg/s
- scatter: see paper
- valid: Bootes sample, detections plus stacks
- source: Chen et al. 2017, arXiv:1701.05207
- locator: Section 5
- planner_read: text
- notes: -

### kellermann89_radio_loudness
- quantity: radio-to-optical ratio R
- form: R = F_r/F_0 ; F_r monochromatic at rest 5 GHz, F_0 at rest 4400 A; radio-loud population has R 10-1000, radio-quiet 0.1-1
- constants: 5 GHz, 4400 A; population boundary about R=10
- units: flux ratio
- scatter: bimodal population
- valid: Palomar Bright Quasar Survey (114 objects); H0=50
- source: Kellermann et al. 1989, AJ 98, 1195
- locator: Section IV
- planner_read: page image (one reading; needs the reading of the task)
- notes: The paper describes the two populations by ranges; B magnitudes of the BQS got +0.17 mag.

### ivezic02_rm
- quantity: AB-magnitude radio loudness
- form: R_m = log(F_radio/F_optical) = 0.4 (m - t) ; t = -2.5 log(F_int/3631 Jy)
- constants: 3631 Jy
- units: magnitudes
- scatter: -
- valid: SDSS + FIRST (1.4 GHz)
- source: Ivezic et al. 2002, arXiv:astro-ph/0202408
- locator: Section 3
- planner_read: text
- notes: R_m is a log, at 1.4 GHz, not K-corrected.

### jiang07_radio_loudness
- quantity: radio loudness 6 cm / 2500 A
- form: R = f_6cm/f_2500 (rest frame flux densities)
- constants: 6 cm = 5 GHz; 2500 A
- units: f_nu
- scatter: -
- valid: SDSS + FIRST quasars
- source: Jiang et al. 2007, arXiv:astro-ph/0611453
- locator: Section 2
- planner_read: text
- notes: Shen 2011 uses the same ratio (file 1006.5178).

### terashima03_rx
- quantity: X-ray radio loudness
- form: R_X = nu L_nu(5 GHz)/L_X(2-10 keV); log R_X = -4.5 corresponds to log R_O = 1
- constants: boundary log R_X=-4.5
- units: erg/s
- scatter: -
- valid: low-luminosity AGN and literature samples
- source: Terashima & Wilson 2003, arXiv:astro-ph/0209607
- locator: Section 5
- planner_read: text
- notes: The paper notes a second level log R_X=-3.5 for another luminosity regime.

### radio_luminosity_kcorrection
- quantity: monochromatic radio luminosity with K-correction
- form: L_nu = 4 pi D_L^2 S_nu (1+z)^-(1+alpha) for S_nu ~ nu^alpha ; = 1.1965e20 W/Hz * S[Jy] * (D_L[Mpc])^2 * (1+z)^-(1+alpha)
- constants: unit factor only
- units: W/Hz
- scatter: -
- valid: power law
- source: exact mathematics
- locator: -
- planner_read: derived (no source text; from the definition)
- notes: Rest nu_e = (1+z) nu_o and dnu_e=(1+z)dnu_o give L_nu(nu_e) = 4 pi D_L^2 S_nu_o/(1+z); shift to nu_o with (nu_o/nu_e)^alpha. 4 pi (3.0857e22 m)^2 1e-26 = 1.1965e20.

### birzan08_radio_power
- quantity: same, with the opposite spectral index sign
- form: P_nu = 4 pi D_L^2 S_nu (1+z)^(alpha-1) for S_nu ~ nu^-alpha
- constants: none
- units: W/Hz
- scatter: -
- valid: -
- source: Birzan et al. 2008, arXiv:0806.1929
- locator: Section 4
- planner_read: text
- notes: Sign convention must be explicit.

### spectral_index_two_point
- quantity: two-point spectral index and error
- form: alpha = ln(S1/S2)/ln(nu1/nu2) ; sigma = sqrt((s1/S1)^2+(s2/S2)^2)/|ln(nu1/nu2)|
- constants: none
- units: S_nu ~ nu^alpha
- scatter: -
- valid: -
- source: exact mathematics
- locator: -
- planner_read: derived (no source text; from the definition)

### brightness_temperature
- quantity: brightness temperature of an elliptical Gaussian
- form: T_b = 1.222e12 K (1+z) S[Jy] / (nu[GHz]^2 theta_maj theta_min [mas^2])
- constants: 1.222e12 (physics only)
- units: K
- scatter: -
- valid: Gaussian component, Rayleigh-Jeans
- source: exact mathematics
- locator: -
- planner_read: derived (no source text; from the definition)
- notes: T_b = c^2 S (1+z)/(2 k nu^2 Omega), Omega = pi theta_maj theta_min/(4 ln 2) with FWHM sizes. The numeric value depends on c, k, mas: compute in code.

### merloni03_fundamental_plane
- quantity: radio core luminosity from X-ray luminosity and mass
- form: log L_R = 0.60 log L_X + 0.78 log M + 7.33
- constants: xi_RX=0.60 (+0.11 -0.11), xi_RM=0.78 (+0.11 -0.09), b_R=7.33 (+4.05 -4.07)
- units: L_R = nu L_nu 5 GHz core; L_X 2-10 keV nuclear; erg/s; M in M_sun; H0=75
- scatter: sigma_R=0.88 dex
- valid: X-ray binaries and AGN
- source: Merloni, Heinz & Di Matteo 2003, arXiv:astro-ph/0305261
- locator: Eq. 5 area / abstract
- planner_read: text
- notes: Inverse mass form printed: log M = 16.3 + log D + 1.28(log F_R - 0.60 log F_X) ± 1.06 (units as in paper).

### gultekin19_mass_predictor
- quantity: black-hole mass from radio and X-ray
- form: mu = 0.55 + 1.09 R - 0.59 X ; mu=log(M/1e8 M_sun), R=log(L_R/1e38), X=log(L_X/1e40)
- constants: mu0=0.55 (0.22), xi_R=1.09 (0.10), xi_X=-0.59 (+0.16 -0.15)
- units: L_R = nu L_nu 5 GHz; L_X 2-10 keV; erg/s
- scatter: intrinsic scatter ln eps_mu = -0.04 (+0.14 -0.13) (natural log), i.e. about 1 dex in mass
- valid: black holes with direct masses; compact radio and power-law X-ray detections
- source: Gultekin et al. 2019, arXiv:1901.02530
- locator: Eq. 8, 21, 22
- planner_read: text
- notes: Mass is the dependent variable.

### plotkin12_fp
- quantity: fundamental plane, X-ray as dependent variable
- form: log L_X = 1.45 log L_R - 0.88 log M_BH - 6.07
- constants: xi_R=1.45 (0.04), xi_M=-0.88 (0.06), B=-6.07 (1.10)
- units: L_X 0.5-10 keV; L_R = nu L_nu 5 GHz; erg/s; M_sun; H0=71
- scatter: sigma_int=0.07 (0.05) dex
- valid: sub-Eddington, flat/inverted radio spectra (KFC + SDSS high-peaked BL Lacs)
- source: Plotkin et al. 2012, arXiv:1105.3211
- locator: Eq. 5
- planner_read: text
- notes: Note the rearranged axes relative to Merloni: xi_R=1/xi_RX, xi_M=-xi_RM/xi_RX.

### cavagnolo10_14
- quantity: jet/cavity power from 1.4 GHz
- form: log P_cav = m log P_radio + q
- constants: m, q = 0.75 (0.14), 1.91 (0.18)
- units: P_cav in 1e42 erg/s; P_radio = nu P_nu in 1e40 erg/s
- scatter: 0.78 dex
- valid: radio galaxies in giant ellipticals and clusters; H0=70; P_cav = 4pV/t
- source: Cavagnolo et al. 2010, arXiv:1006.5699
- locator: Eq. 1 / 2
- planner_read: text
- notes: The paper also gives the summary P_jet ≈ 5.8e43 (P_radio/1e40)^0.70 erg/s.

### cavagnolo10_200_400
- quantity: from 200-400 MHz
- form: log P_cav = m log P_radio + q
- constants: m, q = 0.64 (0.09), 1.54 (0.12)
- units: P_cav in 1e42 erg/s; P_radio = nu P_nu in 1e40 erg/s
- scatter: 0.61 dex
- valid: radio galaxies in giant ellipticals and clusters; H0=70; P_cav = 4pV/t
- source: Cavagnolo et al. 2010, arXiv:1006.5699
- locator: Eq. 1 / 2
- planner_read: text
- notes: The paper also gives the summary P_jet ≈ 5.8e43 (P_radio/1e40)^0.70 erg/s.

### birzan08_327
- quantity: cavity power from 327 MHz
- form: log P_cav = m log P_nu + q
- constants: m, q = 0.62 (0.08), 1.11 (0.17)
- units: P_cav in 1e42 erg/s; P_nu in 1e24 W/Hz (monochromatic, total source)
- scatter: 0.69 dex
- valid: 24 radio galaxies in cooling clusters; H0=70
- source: Birzan et al. 2008, arXiv:0806.1929
- locator: Eq. 15
- planner_read: text

### birzan08_1400
- quantity: cavity power from 1400 MHz
- form: log P_cav = m log P_nu + q
- constants: m, q = 0.35 (0.07), 1.85 (0.10)
- units: P_cav in 1e42 erg/s; P_nu in 1e24 W/Hz (monochromatic, total source)
- scatter: 0.85 dex
- valid: 24 radio galaxies in cooling clusters; H0=70
- source: Birzan et al. 2008, arXiv:0806.1929
- locator: Eq. 16
- planner_read: text

### cavity_power_4pv
- quantity: cavity enthalpy and power
- form: E_cav = 4 p V for relativistic gas (gamma=4/3); P_cav = E_cav/t
- constants: 4
- units: erg, s
- scatter: -
- valid: relativistic plasma filling
- source: Birzan et al. 2004, arXiv:astro-ph/0402348
- locator: Section on energetics
- planner_read: text
- notes: -

### birzan04_tcs
- quantity: sound-crossing age
- form: t_cs = R sqrt(mu m_H/(gamma k T)); gamma=5/3, mu=0.62
- constants: see form (C value in paper, not extracted)
- units: cgs
- scatter: -
- valid: cluster cavities
- source: Birzan et al. 2004, arXiv:astro-ph/0402348
- locator: Eq. 2
- planner_read: text
- notes: -

### birzan04_tbuoy
- quantity: buoyancy age
- form: t_buoy = R/v_t ~ R sqrt(S C/(2 g V)); S = bubble cross-section, C = drag coefficient, V = volume, g = G M(<R)/R^2
- constants: see form (C value in paper, not extracted)
- units: cgs
- scatter: -
- valid: cluster cavities
- source: Birzan et al. 2004, arXiv:astro-ph/0402348
- locator: Eq. 3
- planner_read: text
- notes: -

### birzan04_tr
- quantity: refill time
- form: t_r ~ 2R sqrt(r/(G M(R))) = 2 sqrt(r/g); r = cavity radius
- constants: see form (C value in paper, not extracted)
- units: cgs
- scatter: -
- valid: cluster cavities
- source: Birzan et al. 2004, arXiv:astro-ph/0402348
- locator: Eq. 4
- planner_read: text
- notes: -

### willott99_jet_power
- quantity: jet power from 151 MHz
- form: Q = 3e38 L151^(6/7) W; uncertainty factor f^(3/2) with 1<=f<=20 (the f factor is as stated by Heckman & Best 2014)
- constants: 3e38, 6/7
- units: L151 in 1e28 W/Hz/sr (per steradian)
- scatter: factor f
- valid: FRII sources; model-based (minimum energy)
- source: Willott et al. 1999, arXiv:astro-ph/9905388
- locator: Eq. 12
- planner_read: text
- notes: H0 of the paper not extracted: check before use.

### hb14_pmech_sync
- quantity: jet mechanical power, synchrotron (Willott) form at 1.4 GHz
- form: P = 4e35 f_W^(3/2) (L_1.4/1e25 W/Hz)^0.86 W
- constants: 4e35, 3/2, 0.86; f_W about 1-20
- units: W; L_1.4 in W/Hz
- scatter: see f_W
- valid: radio AGN
- source: Heckman & Best 2014, arXiv:1403.4620
- locator: Eq. 1
- planner_read: text
- notes: Exponent 0.86 as printed (6/7=0.857).

### hb14_pmech_cav
- quantity: jet mechanical power from cavity data
- form: P = 7e36 f_cav (L_1.4/1e25 W/Hz)^0.68 W
- constants: 7e36, 0.68; f_cav=4 usually adopted
- units: W; L_1.4 in W/Hz
- scatter: scatter about 0.7 dex quoted for Birzan 2004 correlation
- valid: radio AGN
- source: Heckman & Best 2014, arXiv:1403.4620
- locator: Eq. 2
- planner_read: text
- notes: This is the form the review uses afterwards.

### hb14_lbol_oiii
- quantity: radiative bolometric luminosity used by the review
- form: L_bol = 600 L_[OIII],corr ; raw [O III]: 3500
- constants: 600; 3500
- units: erg/s
- scatter: factor of several (rms) for obscured AGN
- valid: type 2 AGN
- source: Heckman & Best 2014, arXiv:1403.4620
- locator: Section 2.3.1
- planner_read: text
- notes: -

### mh07_lkin_lr
- quantity: kinetic power from 5 GHz core radio luminosity
- form: log L_kin = 0.81 log L_R + 11.9
- constants: 0.81 (0.11), 11.9 (+4.1 -4.4)
- units: erg/s; L_R = beaming-corrected (intrinsic) 5 GHz core nu L_nu
- scatter: see paper
- valid: radio galaxies with cavities/cores
- source: Merloni & Heinz 2007, arXiv:0707.3356
- locator: Eq. 6
- planner_read: text
- notes: -

### mh07_lkin_lbol
- quantity: kinetic from radiative Eddington ratio
- form: log(L_kin/L_Edd) = 0.49 log(L_bol/L_Edd) - 0.78
- constants: 0.49 (0.07), -0.78 (0.36)
- units: dimensionless
- scatter: see paper
- valid: low-accretion radio-mode sources
- source: Merloni & Heinz 2007, arXiv:0707.3356
- locator: Eq. 3 / abstract
- planner_read: text
- notes: Based on X-ray as tracer of L_bol.

### bell03_sfr_radio
- quantity: star formation rate from 1.4 GHz
- form: psi = 5.52e-22 L_1.4 (L > Lc) ; psi = 5.52e-22 L_1.4/(0.1+0.9 (L/Lc)^0.3) (L <= Lc); Lc=6.4e21 W/Hz
- constants: 5.52e-22, 0.1, 0.9, 0.3, 6.4e21
- units: L in W/Hz; psi M_sun/yr; IMF: the paper's adopted IMF (not extracted)
- scatter: factor of two (0.26 dex in q_TIR); up to factor 5 at extremes
- valid: L above 3e19 W/Hz
- source: Bell 2003, arXiv:astro-ph/0212121
- locator: Eq. 6
- planner_read: text
- notes: Check the IMF before converting.

### murphy11_sfr_thermal
- quantity: SFR from thermal radio
- form: SFR = 4.6e-28 (T_e/1e4 K)^-0.45 (nu/GHz)^0.1 L_nu^T
- constants: 4.6e-28 (Eq. 11)
- units: L_nu in erg/s/Hz; Kroupa IMF 0.1-100 M_sun; SFR M_sun/yr
- scatter: none given
- valid: NGC 6946 study; calibrations from Starburst99
- source: Murphy et al. 2011, arXiv:1105.4877
- locator: Section 3
- planner_read: text
- notes: -

### murphy11_sfr_nonthermal
- quantity: SFR from non-thermal radio
- form: SFR = 6.64e-29 (nu/GHz)^alpha_NT L_nu^NT
- constants: 6.64e-29
- units: L_nu in erg/s/Hz; Kroupa IMF 0.1-100 M_sun; SFR M_sun/yr
- scatter: none given
- valid: NGC 6946 study; calibrations from Starburst99
- source: Murphy et al. 2011, arXiv:1105.4877
- locator: Section 3
- planner_read: text
- notes: -

### murphy11_sfr_14ghz
- quantity: SFR from 1.4 GHz total
- form: SFR = 6.35e-29 L_1.4
- constants: 6.35e-29
- units: L_nu in erg/s/Hz; Kroupa IMF 0.1-100 M_sun; SFR M_sun/yr
- scatter: none given
- valid: NGC 6946 study; calibrations from Starburst99
- source: Murphy et al. 2011, arXiv:1105.4877
- locator: Section 3
- planner_read: text
- notes: -

### beckkrause05_beq
- quantity: revised equipartition field
- form: B_eq = {4 pi (2a+1)(K0+1) I_nu E_p^(1-2a) (nu/2c1)^a / [(2a-1) c2(a) l c4(i)]}^(1/(a+3))
- constants: c1,c2,c4 in the paper appendix (not extracted); K0 proton/electron number ratio
- units: cgs
- scatter: see paper
- valid: a > 0.5
- source: Beck & Krause 2005, arXiv:astro-ph/0507367
- locator: Eq. 3
- planner_read: text
- notes: a = synchrotron spectral index (positive).

### beckkrause05_ratios
- quantity: relations to older formulas
- form: B_class/B_eq,class = (3/4)^(2/7) ; B_min/B_eq = ((a+1)/2)^(1/(a+3))
- constants: 3/4, 2/7
- units: -
- scatter: -
- valid: -
- source: Beck & Krause 2005, arXiv:astro-ph/0507367
- locator: Section 2 and 3
- planner_read: text
- notes: -

### jamrozy08_spectral_age
- quantity: radiative (spectral) age
- form: tau = 50.3 B^0.5/(B^2+B_iC^2) {nu_br(1+z)}^-0.5 Myr ; B_iC = 0.318 (1+z)^2
- constants: 50.3, 0.318
- units: B and B_iC in nT; nu_br in GHz
- scatter: -
- valid: Jaffe-Perola type ageing
- source: Jamrozy et al. 2008, arXiv:0712.0162
- locator: Eq. 1
- planner_read: text
- notes: With B in microgauss this is 1590 (= 50.3*10^1.5) and B_iC=3.18(1+z)^2 microG;

### urry95_doppler_apparent
- quantity: Doppler factor and apparent speed
- form: delta = [gamma(1-beta cos th)]^-1 ; beta_a = beta sin th/(1-beta cos th)
- constants: none
- units: -
- scatter: -
- valid: -
- source: Urry & Padovani 1995, arXiv:astro-ph/9506063
- locator: Appendix A
- planner_read: text
- notes: -

### urry95_boosting
- quantity: flux boosting exponent
- form: L_obs = delta^p L_intrinsic ; p = 3+alpha (moving discrete sphere), 2+alpha (continuous jet); S_nu ~ nu^-alpha
- constants: 3+alpha, 2+alpha
- units: -
- scatter: -
- valid: -
- source: Urry & Padovani 1995, arXiv:astro-ph/9506063
- locator: Appendix B
- planner_read: text
- notes: Sign: this paper uses S ~ nu^-alpha;

### gh07_ledd
- quantity: Eddington luminosity per solar mass as printed
- form: L_Edd = k (M/M_sun) erg/s
- constants: k=1.26e38 erg/s
- units: erg/s
- scatter: -
- valid: convention of the paper
- source: Greene & Ho 2007, arXiv:0705.0020
- locator: text of the paper
- planner_read: text
- notes: Same 1.26e38 in Brightman 2013 (1305.3917) and review 1302.2643.

### trakhtenbrot17_ledd
- quantity: Eddington luminosity per solar mass as printed
- form: L_Edd = k (M/M_sun) erg/s
- constants: k=1.3e38 erg/s
- units: erg/s
- scatter: -
- valid: convention of the paper
- source: Trakhtenbrot et al. 2017, arXiv:1705.01550
- locator: text of the paper
- planner_read: text
- notes: -

### lusso10_ledd
- quantity: Eddington luminosity per solar mass as printed
- form: L_Edd = k (M/M_sun) erg/s
- constants: k=1.38e38 erg/s
- units: erg/s
- scatter: -
- valid: convention of the paper
- source: Lusso et al. 2010, arXiv:0912.4166
- locator: text of the paper
- planner_read: text
- notes: -

### tn12_ledd
- quantity: Eddington luminosity per solar mass as printed
- form: L_Edd = k (M/M_sun) erg/s
- constants: k=1.5e38 erg/s
- units: erg/s
- scatter: -
- valid: convention of the paper
- source: Trakhtenbrot & Netzer 2012, arXiv:1209.1096
- locator: text of the paper
- planner_read: text
- notes: Stated as appropriate for solar metallicity gas.

### yutremaine02_salpeter
- quantity: Salpeter e-folding time as printed
- form: t = 4.5e7 yr * eps/[0.1(1-eps)] at L = L_Edd
- constants: 4.5e7 yr
- units: yr
- scatter: -
- valid: -
- source: Yu & Tremaine 2002, arXiv:astro-ph/0203082
- locator: Fig. caption
- planner_read: text
- notes: e-folding of MASS with (1-eps).

### marconi04_salpeter
- quantity: Salpeter time as printed
- form: t_S = eps t_E/((1-eps) lambda) = 4.2e7 yr [(1-eps)/(9 eps)]^-1 / lambda
- constants: 4.2e7 yr (at eps=0.1, lambda=1)
- units: yr
- scatter: -
- valid: -
- source: Marconi et al. 2004, arXiv:astro-ph/0311619
- locator: Eq. 37
- planner_read: text, but a table or figure value is not in the lines that the planner kept: 0.1

### davislaor11_mdot
- quantity: accretion rate from optical luminosity
- form: Mdot = 2.6 M_sun/yr (L_opt,45/cos i)^(3/2) M_8^-1
- constants: 2.6, 3/2, -1
- units: L_opt = nu L_nu at 4861 A in 1e45 erg/s; M_8 = M/1e8 M_sun
- scatter: none given
- valid: thin disc; optical on the nu^(1/3) part
- source: Davis & Laor 2011, arXiv:1012.3213
- locator: Eq. 7
- planner_read: text

### du16_dimensionless_mdot
- quantity: dimensionless accretion rate (SEAMBH)
- form: Mdot_dimless = 20.1 (l44/cos i)^(3/2) m7^-2
- constants: 20.1; cos i = 0.75 in the paper series
- units: l44 = L5100/1e44; m7 = M/1e7; Mdot_dimless = Mdot c^2/L_Edd
- scatter: none given
- valid: thin disc
- source: Du et al. 2016, arXiv:1604.06218
- locator: Eq. 3
- planner_read: text
- notes: Mass exponent is -2 here.

### accretion_rate_from_lbol
- quantity: mass accretion rate and Eddington rate
- form: Mdot_acc = L_bol/(eta c^2) ; BH growth dM/dt = (1-eta) Mdot_acc ; Mdot_Edd = L_Edd/(eta c^2) (some papers L_Edd/c^2)
- constants: none
- units: SI or cgs
- scatter: -
- valid: -
- source: definition
- locator: -
- planner_read: derived (no source text; from the definition)
- notes: L_bol = eta Mdot_acc c^2; the rest mass (1-eta) is added to the hole. State which Mdot_Edd definition is used (factor 1/eta).

### yutremaine02_soltan
- quantity: accreted black-hole mass density from the quasar luminosity function
- form: rho_acc(z) = int_z^inf (dt/dz) dz int_0^inf (1-eps) L_bol/(eps c^2) Psi(L,z) dL
- constants: none
- units: Psi = comoving LF per dL
- scatter: -
- valid: bright QSO phases
- source: Yu & Tremaine 2002, arXiv:astro-ph/0203082
- locator: Eq. 17
- planner_read: text

### yutremaine02_rho_acc
- quantity: accreted density from optical QSOs
- form: rho = 2.1e5 (C_B/11.8) [0.1(1-eps)/eps] M_sun/Mpc^3
- constants: 2.1e5, C_B=11.8
- units: M_sun Mpc^-3
- scatter: -
- valid: optical QSO LF of the paper
- source: Yu & Tremaine 2002, arXiv:astro-ph/0203082
- locator: Eq. 23
- planner_read: text
- notes: C_B = B-band bolometric correction.

### yutremaine02_rho_local
- quantity: local black-hole mass density
- form: rho(z=0) = (2.5±0.4)e5 h_0.65^2 M_sun/Mpc^3
- constants: 2.5e5 (0.4e5)
- units: M_sun Mpc^-3
- scatter: -
- valid: local early-type galaxies
- source: Yu & Tremaine 2002, arXiv:astro-ph/0203082
- locator: abstract
- planner_read: text
- notes: -

### marconi04_density_ut
- quantity: density from total AGN luminosity density
- form: rho_BH = (1-eps)/(eps c^2) U_T
- constants: none
- units: U_T = total comoving energy density
- scatter: -
- valid: -
- source: Marconi et al. 2004, arXiv:astro-ph/0311619
- locator: Eq. 17
- planner_read: text
- notes: -

### marconi04_density_local
- quantity: local density from luminosity function and M-L relation
- form: rho_0 = 10^a int L^b phi(L) dL ; rho = exp(0.5 (Delta ln10)^2) rho_0 ; log M = a + b log L
- constants: Delta = intrinsic scatter in log M
- units: M_sun Mpc^-3
- scatter: -
- valid: -
- source: Marconi et al. 2004, arXiv:astro-ph/0311619
- locator: Eq. 4-7
- planner_read: text
- notes: -

### marconi04_rho_value
- quantity: local density value
- form: rho_BH = 4.6 (+1.9 -1.4) h_0.7^2 e5 M_sun/Mpc^3
- constants: 4.6e5
- units: M_sun Mpc^-3
- scatter: quoted error
- valid: local
- source: Marconi et al. 2004, arXiv:astro-ph/0311619
- locator: abstract
- planner_read: text
- notes: -

### hopkins07_rho
- quantity: density from the bolometric QLF
- form: rho_BH(z=0) = 4.81 (+1.24 -0.99) (0.1/eps_r) h_70^2 e5 M_sun/Mpc^3
- constants: 4.81e5
- units: M_sun Mpc^-3
- scatter: quoted error
- valid: -
- source: Hopkins, Richards & Hernquist 2007, arXiv:astro-ph/0605678
- locator: Eq. 27
- planner_read: text
- notes: -

### morrison83_band01
- quantity: photoelectric cross section per H atom, 0.030-0.100 keV
- form: sigma = (c0 + c1 E + c2 E^2) E^-3 * 1e-24 cm^2 (E in keV)
- constants: c0=17.3, c1=608.1, c2=-2150.
- units: cm^2 per H atom
- scatter: fit within 1 percent of the model
- valid: solar (Anders & Ebihara 1982) abundances, neutral gas, no grains
- source: Morrison & McCammon 1983, ApJ 270, 119
- locator: Table 2
- planner_read: page image (one reading; needs the reading of the task)

### morrison83_band02
- quantity: photoelectric cross section per H atom, 0.100-0.284 keV
- form: sigma = (c0 + c1 E + c2 E^2) E^-3 * 1e-24 cm^2 (E in keV)
- constants: c0=34.6, c1=267.9, c2=-476.1
- units: cm^2 per H atom
- scatter: fit within 1 percent of the model
- valid: solar (Anders & Ebihara 1982) abundances, neutral gas, no grains
- source: Morrison & McCammon 1983, ApJ 270, 119
- locator: Table 2
- planner_read: page image (one reading; needs the reading of the task)

### morrison83_band03
- quantity: photoelectric cross section per H atom, 0.284-0.400 keV
- form: sigma = (c0 + c1 E + c2 E^2) E^-3 * 1e-24 cm^2 (E in keV)
- constants: c0=78.1, c1=18.8, c2=4.3
- units: cm^2 per H atom
- scatter: fit within 1 percent of the model
- valid: solar (Anders & Ebihara 1982) abundances, neutral gas, no grains
- source: Morrison & McCammon 1983, ApJ 270, 119
- locator: Table 2
- planner_read: page image (one reading; needs the reading of the task)

### morrison83_band04
- quantity: photoelectric cross section per H atom, 0.400-0.532 keV
- form: sigma = (c0 + c1 E + c2 E^2) E^-3 * 1e-24 cm^2 (E in keV)
- constants: c0=71.4, c1=66.8, c2=-51.4
- units: cm^2 per H atom
- scatter: fit within 1 percent of the model
- valid: solar (Anders & Ebihara 1982) abundances, neutral gas, no grains
- source: Morrison & McCammon 1983, ApJ 270, 119
- locator: Table 2
- planner_read: page image (one reading; needs the reading of the task)

### morrison83_band05
- quantity: photoelectric cross section per H atom, 0.532-0.707 keV
- form: sigma = (c0 + c1 E + c2 E^2) E^-3 * 1e-24 cm^2 (E in keV)
- constants: c0=95.5, c1=145.8, c2=-61.1
- units: cm^2 per H atom
- scatter: fit within 1 percent of the model
- valid: solar (Anders & Ebihara 1982) abundances, neutral gas, no grains
- source: Morrison & McCammon 1983, ApJ 270, 119
- locator: Table 2
- planner_read: page image (one reading; needs the reading of the task)

### morrison83_band06
- quantity: photoelectric cross section per H atom, 0.707-0.867 keV
- form: sigma = (c0 + c1 E + c2 E^2) E^-3 * 1e-24 cm^2 (E in keV)
- constants: c0=308.9, c1=-380.6, c2=294.0
- units: cm^2 per H atom
- scatter: fit within 1 percent of the model
- valid: solar (Anders & Ebihara 1982) abundances, neutral gas, no grains
- source: Morrison & McCammon 1983, ApJ 270, 119
- locator: Table 2
- planner_read: page image (one reading; needs the reading of the task)

### morrison83_band07
- quantity: photoelectric cross section per H atom, 0.867-1.303 keV
- form: sigma = (c0 + c1 E + c2 E^2) E^-3 * 1e-24 cm^2 (E in keV)
- constants: c0=120.6, c1=169.3, c2=-47.7
- units: cm^2 per H atom
- scatter: fit within 1 percent of the model
- valid: solar (Anders & Ebihara 1982) abundances, neutral gas, no grains
- source: Morrison & McCammon 1983, ApJ 270, 119
- locator: Table 2
- planner_read: page image (one reading; needs the reading of the task)

### morrison83_band08
- quantity: photoelectric cross section per H atom, 1.303-1.840 keV
- form: sigma = (c0 + c1 E + c2 E^2) E^-3 * 1e-24 cm^2 (E in keV)
- constants: c0=141.3, c1=146.8, c2=-31.5
- units: cm^2 per H atom
- scatter: fit within 1 percent of the model
- valid: solar (Anders & Ebihara 1982) abundances, neutral gas, no grains
- source: Morrison & McCammon 1983, ApJ 270, 119
- locator: Table 2
- planner_read: page image (one reading; needs the reading of the task)

### morrison83_band09
- quantity: photoelectric cross section per H atom, 1.840-2.471 keV
- form: sigma = (c0 + c1 E + c2 E^2) E^-3 * 1e-24 cm^2 (E in keV)
- constants: c0=202.7, c1=104.7, c2=-17.0
- units: cm^2 per H atom
- scatter: fit within 1 percent of the model
- valid: solar (Anders & Ebihara 1982) abundances, neutral gas, no grains
- source: Morrison & McCammon 1983, ApJ 270, 119
- locator: Table 2
- planner_read: page image (one reading; needs the reading of the task)

### morrison83_band10
- quantity: photoelectric cross section per H atom, 2.471-3.210 keV
- form: sigma = (c0 + c1 E + c2 E^2) E^-3 * 1e-24 cm^2 (E in keV)
- constants: c0=342.7, c1=18.7, c2=0.0
- units: cm^2 per H atom
- scatter: fit within 1 percent of the model
- valid: solar (Anders & Ebihara 1982) abundances, neutral gas, no grains
- source: Morrison & McCammon 1983, ApJ 270, 119
- locator: Table 2
- planner_read: page image (one reading; needs the reading of the task)

### morrison83_band11
- quantity: photoelectric cross section per H atom, 3.210-4.038 keV
- form: sigma = (c0 + c1 E + c2 E^2) E^-3 * 1e-24 cm^2 (E in keV)
- constants: c0=352.2, c1=18.7, c2=0.0
- units: cm^2 per H atom
- scatter: fit within 1 percent of the model
- valid: solar (Anders & Ebihara 1982) abundances, neutral gas, no grains
- source: Morrison & McCammon 1983, ApJ 270, 119
- locator: Table 2
- planner_read: page image (one reading; needs the reading of the task)

### morrison83_band12
- quantity: photoelectric cross section per H atom, 4.038-7.111 keV
- form: sigma = (c0 + c1 E + c2 E^2) E^-3 * 1e-24 cm^2 (E in keV)
- constants: c0=433.9, c1=-2.4, c2=0.75
- units: cm^2 per H atom
- scatter: fit within 1 percent of the model
- valid: solar (Anders & Ebihara 1982) abundances, neutral gas, no grains
- source: Morrison & McCammon 1983, ApJ 270, 119
- locator: Table 2
- planner_read: page image (one reading; needs the reading of the task)

### morrison83_band13
- quantity: photoelectric cross section per H atom, 7.111-8.331 keV
- form: sigma = (c0 + c1 E + c2 E^2) E^-3 * 1e-24 cm^2 (E in keV)
- constants: c0=629.0, c1=30.9, c2=0.0
- units: cm^2 per H atom
- scatter: fit within 1 percent of the model
- valid: solar (Anders & Ebihara 1982) abundances, neutral gas, no grains
- source: Morrison & McCammon 1983, ApJ 270, 119
- locator: Table 2
- planner_read: page image (one reading; needs the reading of the task)

### morrison83_band14
- quantity: photoelectric cross section per H atom, 8.331-10.000 keV
- form: sigma = (c0 + c1 E + c2 E^2) E^-3 * 1e-24 cm^2 (E in keV)
- constants: c0=701.2, c1=25.2, c2=0.0
- units: cm^2 per H atom
- scatter: fit within 1 percent of the model
- valid: solar (Anders & Ebihara 1982) abundances, neutral gas, no grains
- source: Morrison & McCammon 1983, ApJ 270, 119
- locator: Table 2
- planner_read: page image (one reading; needs the reading of the task)

### shen2011_host_fraction_5100
- quantity: host galaxy contamination of L5100
- form: L_5100,host / L_5100,QSO = 0.8052 - 1.5502 x + 0.9121 x^2 - 0.1577 x^3, x + 44 = log10(L_5100,total / erg s^-1)
- constants: 0.8052; -1.5502; 0.9121; -0.1577
- units: dimensionless ratio host/QSO
- scatter: see paper
- valid: see the source
- source: Shen et al. 2011, ApJS 194, 45, arXiv:1006.5178
- locator: Section 3 equation
- planner_read: text
- notes: The range condition after the x definition is cut at a "<" sign; read the PDF before use.

### shankar2009_bh_density
- quantity: local black hole mass density and efficiency
- form: rho_BH = (3.2-5.4)e5 Msun Mpc^-3; eps = 0.075 (rho_BH/4.5e5)^-1; Lbol/LEdd ~ 0.4; l = 1.26e38 erg/s/Msun
- constants: 3.2e5-5.4e5; 0.075; 4.5e5; 0.065; 0.4; 1.26e38
- units: Msun Mpc^-3 with h=0.7
- scatter: range
- valid: continuity-equation models of the paper
- source: Shankar, Weinberg & Miralda-Escude 2009, ApJ 690, 20, arXiv:0710.4488
- locator: abstract and Section 3
- planner_read: text
