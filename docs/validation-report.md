# Validation report

Written by `tools/validation_report.py`. Each function with test data against an independent
source has the number of points, the source of the expected values, the largest relative
difference that `examples/validation_diff.rs` measures and the limit of the test.
A function with no such data is in [validation-gaps.tsv](validation-gaps.tsv).

| Function | Points | Source | Largest difference | Limit |
|---|---|---|---|---|
| `accretion_rate_msun_yr` | 5 | tools/oracle/eddington.py (mpmath, 50 digits) | 3.1e-16 | 1e-12 |
| `accretion_rate_thin_disc_msun_yr` | 4 | tools/oracle/thin_disc.py (mpmath, 50 digits) | not measured | 1e-12 |
| `alpha_ox` | 4 | tools/oracle/bolometric.py (mpmath, 50 digits) | 0.0e+00 | 1e-12 |
| `alpha_ox_expected` | 3 | tools/oracle/bolometric.py (mpmath, 50 digits) | not measured | 1e-12 |
| `bolometric_lf_per_dex_mpc3` | 6 | tools/oracle/lf.py (mpmath, 50 digits) | not measured | 1e-12 |
| `bolometric_luminosity_constant_erg_s` | 6 | tools/oracle/bolometric.py (mpmath, 50 digits) | not measured | 1e-12 |
| `bolometric_luminosity_continuum_erg_s` | 6 | tools/oracle/bolometric.py (mpmath, 50 digits) | not measured | 1e-12 |
| `bolometric_luminosity_power_law_erg_s` | 12 | tools/oracle/bolometric.py (mpmath, 50 digits) | not measured | 1e-12 |
| `bolometric_luminosity_xray_erg_s` | 4 | tools/oracle/bolometric.py (mpmath, 50 digits) | not measured | 1e-12 |
| `demarcation_excess_dex` | 25 | tools/oracle/diagnostics.py (mpmath, 50 digits) | not measured | 1e-12 |
| `demarcation_log_ratio` | 25 | tools/oracle/diagnostics.py (mpmath, 50 digits) | not measured | 1e-12 |
| `double_power_law_per_dex` | 4 | tools/oracle/lf.py (mpmath, 50 digits) | not measured | 1e-12 |
| `double_power_law_per_mag` | 3 | tools/oracle/lf.py (mpmath, 50 digits) | not measured | 1e-12 |
| `eddington_accretion_rate_msun_yr` | 5 | tools/oracle/eddington.py (mpmath, 50 digits) | 4.2e-16 | 1e-12 |
| `eddington_luminosity_erg_s` | 5 | tools/oracle/eddington.py (mpmath, 50 digits) | 1.7e-16 | 1e-12 |
| `eddington_luminosity_opacity_erg_s` | 5 | tools/oracle/eddington.py (mpmath, 50 digits) | 3.4e-16 | 1e-12 |
| `eddington_ratio` | 5 | tools/oracle/eddington.py (mpmath, 50 digits) | 1.7e-16 | 1e-12 |
| `electron_density_cm3` | 10 | tools/oracle/diagnostics.py (mpmath, 50 digits) | not measured | 1e-12 |
| `electron_scattering_opacity_cm2_g` | 5 | tools/oracle/eddington.py (mpmath, 50 digits) | 1.6e-16 | 1e-12 |
| `electron_temperature_oiii_k` | 6 | tools/oracle/diagnostics.py (mpmath, 50 digits) | not measured | 1e-12 |
| `host_log_mass_msun` | 57 | tools/oracle/scaling.py (mpmath, 50 digits) | not measured | 1e-13 |
| `log_cavity_power_erg_s` | 6 | tools/oracle/xray_radio.py (mpmath, 50 digits) | not measured | 1e-12 |
| `log_luminosity_2_10_kev_from_mir_erg_s` | 3 | tools/oracle/xray_radio.py (mpmath, 50 digits) | not measured | 1e-12 |
| `log_luminosity_2_kev_erg_s_hz` | 6 | tools/oracle/bolometric.py (mpmath, 50 digits) | not measured | 1e-12 |
| `log_mass_msun_from_fundamental_plane` | 3 | tools/oracle/xray_radio.py (mpmath, 50 digits) | not measured | 1e-12 |
| `log_radio_core_luminosity_erg_s` | 3 | tools/oracle/xray_radio.py (mpmath, 50 digits) | not measured | 1e-12 |
| `mass_after_growth_msun` | 5 | tools/oracle/eddington.py (mpmath, 50 digits) | 3.8e-16 | 1e-12 |
| `power_law_band_ratio` | 28 | tools/oracle/xray_radio.py (mpmath, 50 digits) | 3.9e-16 | 1e-12 |
| `radio_loudness` | 3 | tools/oracle/xray_radio.py (mpmath, 50 digits) | not measured | 1e-12 |
| `radio_luminosity_w_hz` | 3 | tools/oracle/xray_radio.py (mpmath, 50 digits) | 2.2e-16 | 1e-12 |
| `radius_luminosity_log_radius_light_days` | 18 | tools/oracle/virial.py (mpmath, 50 digits) | not measured | 1e-12 |
| `reverberation_log_mass_msun` | 6 | tools/oracle/virial.py (mpmath, 50 digits) | not measured | 1e-12 |
| `salpeter_time_yr` | 5 | tools/oracle/eddington.py (mpmath, 50 digits) | 4.0e-16 | 1e-12 |
| `sphere_of_influence_angle_arcsec` | 3 | tools/oracle/scaling.py (mpmath, 50 digits) | not measured | 1e-13 |
| `sphere_of_influence_radius_pc` | 3 | tools/oracle/scaling.py (mpmath, 50 digits) | not measured | 1e-13 |
| `virial_log_mass_msun` | 39 | tools/oracle/virial.py (mpmath, 50 digits) | not measured | 1e-12 |
| `virial_product_msun` | 3 | tools/oracle/virial.py (mpmath, 50 digits) | 2.1e-16 | 1e-12 |
| `xray_bolometric_correction` | 12 | tools/oracle/bolometric.py (mpmath, 50 digits) | not measured | 1e-12 |
| `xray_lf_per_dex_mpc3` | 10 | tools/oracle/lf.py (mpmath, 50 digits) | not measured | 1e-12 |
| `xray_luminosity_erg_s` | 3 | tools/oracle/xray_radio.py (mpmath, 50 digits) | 3.9e-16 | 1e-12 |
