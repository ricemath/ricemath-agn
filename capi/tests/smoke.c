/* Smoke test of the C interface. Compiled as C99 and run by tools/gate.sh. */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "ricemath_agn.h"

static int failures = 0;

#define CHECK(cond)                                                          \
    do {                                                                     \
        if (!(cond)) {                                                       \
            printf("FAIL line %d: %s\n", __LINE__, #cond);                   \
            failures++;                                                      \
        }                                                                    \
    } while (0)

int main(void)
{
    size_t size = 0, align = 0, count = 0, needed = 0, applied = 0;
    rm_agn_detail detail;
    rm_agn_measured m;
    rm_agn_setting_info info;
    uint64_t fp1 = 0, fp2 = 0;
    int32_t flag = -1;
    void *block;
    char *text;
    const char *yaml = "agn:\n  constants.speed_of_light: 3e8\n";
    const char *bad = "agn:\n  constants.gravity: 1\n";

    CHECK(rm_agn_settings_size(&size, NULL) == RM_AGN_OK);
    CHECK(rm_agn_settings_align(&align, NULL) == RM_AGN_OK);
    CHECK(size > 0 && align > 0 && align <= 16);
    block = malloc(size); /* malloc memory has the alignment of any standard type */
    CHECK(block != NULL);
    if (block == NULL) return 1;

    CHECK(rm_agn_settings_default(block, &detail) == RM_AGN_OK);
    CHECK(rm_agn_settings_get(block, "constants.speed_of_light", 24, &m, &detail) == RM_AGN_OK);
    CHECK(m.value == 299792458.0 && m.std_dev == 0.0);

    CHECK(rm_agn_settings_apply_yaml(block, yaml, strlen(yaml), &applied, &detail) == RM_AGN_OK);
    CHECK(applied == 1);
    CHECK(rm_agn_settings_get(block, "constants.speed_of_light", 24, &m, &detail) == RM_AGN_OK);
    CHECK(m.value == 3e8);

    /* An error leaves the block and the outputs unchanged and fills the detail. */
    applied = 77;
    CHECK(rm_agn_settings_apply_yaml(block, bad, strlen(bad), &applied, &detail) == RM_AGN_CONFIG_UNKNOWN_KEY);
    CHECK(detail.kind == RM_AGN_CONFIG_UNKNOWN_KEY && detail.line == 2);
    CHECK(applied == 77);
    CHECK(rm_agn_settings_get(block, "constants.gravity", 17, &m, NULL) == RM_AGN_CONFIG_UNKNOWN_KEY);

    CHECK(rm_agn_settings_set(block, "constants.speed_of_light", 24, 2.9e8, 10.0, &detail) == RM_AGN_OK);
    CHECK(rm_agn_settings_set(block, "constants.speed_of_light", 24, -5.0, 0.0, &detail) == RM_AGN_CONFIG_OUT_OF_RANGE);
    CHECK(rm_agn_settings_set_fraction(block, "constants.speed_of_light", 24, 600000000, 2, &detail) == RM_AGN_OK);
    CHECK(rm_agn_settings_set_fraction(block, "constants.speed_of_light", 24, 1, 0, &detail) == RM_AGN_CONFIG_BAD_NUMBER);
    CHECK(rm_agn_settings_set_named(block, "constants", 9, "codata2022_iau2015", 18, &detail) == RM_AGN_OK);
    CHECK(rm_agn_settings_set_named(block, "constants", 9, "codata1900", 10, &detail) == RM_AGN_CONFIG_UNKNOWN_SET);
    CHECK(rm_agn_settings_apply_env_var(block, "PATH", 4, "/usr/bin", 8, &flag, &detail) == RM_AGN_OK);
    CHECK(flag == 0);
    CHECK(rm_agn_settings_apply_env_text(block, "RICEMATH_AGN_CONSTANTS__SPEED_OF_LIGHT=3e8\n", 43, &applied, &detail) == RM_AGN_OK);
    CHECK(rm_agn_settings_validate(block, &detail) == RM_AGN_OK);

    /* The config text: a short buffer gives the needed size; a long one gets the text. */
    CHECK(rm_agn_settings_yaml(block, NULL, 0, &needed, &detail) == RM_AGN_NULL_POINTER);
    text = malloc(1);
    CHECK(rm_agn_settings_yaml(block, text, 1, &needed, &detail) == RM_AGN_BUFFER_TOO_SMALL);
    CHECK(needed > 1);
    free(text);
    text = malloc(needed);
    CHECK(rm_agn_settings_yaml(block, text, needed, &count, &detail) == RM_AGN_OK);
    CHECK(count == needed && strlen(text) == needed - 1);
    CHECK(strncmp(text, "agn:", 4) == 0);

    CHECK(rm_agn_settings_fingerprint(block, &fp1, &detail) == RM_AGN_OK);
    CHECK(rm_agn_settings_default(block, &detail) == RM_AGN_OK);
    CHECK(rm_agn_settings_fingerprint(block, &fp2, &detail) == RM_AGN_OK);
    CHECK(fp1 != fp2);
    CHECK(rm_agn_settings_apply_yaml(block, text, strlen(text), &applied, &detail) == RM_AGN_OK);
    CHECK(rm_agn_settings_fingerprint(block, &fp2, &detail) == RM_AGN_OK);
    CHECK(fp1 == fp2);
    free(text);

    CHECK(rm_agn_settings_info_count(&count, &detail) == RM_AGN_OK);
    CHECK(count > 0);
    CHECK(rm_agn_settings_info(0, &info, &detail) == RM_AGN_OK);
    CHECK(info.key_len > 0 && info.citation_len > 0);
    CHECK(rm_agn_settings_info(count, &info, &detail) == RM_AGN_OUT_OF_RANGE);

    /* Null pointers. */
    CHECK(rm_agn_settings_default(NULL, &detail) == RM_AGN_NULL_POINTER);
    CHECK(detail.kind == RM_AGN_NULL_POINTER);
    CHECK(rm_agn_settings_validate(NULL, NULL) == RM_AGN_NULL_POINTER);
    CHECK(rm_agn_settings_get(block, NULL, 0, &m, NULL) == RM_AGN_NULL_POINTER);

    /* The calls of the modules eddington, virial, bolometric, xray and radio. */
    {
        double v = 0.0;
        const char *k;
#define OK(call) do { v = -1.0; CHECK((call) == RM_AGN_OK); CHECK(isfinite(v)); } while (0)
#define BAD(call) do { v = 777.0; CHECK((call) != RM_AGN_OK); CHECK(v == 777.0); } while (0)
        const double nan = NAN;
        CHECK(rm_agn_settings_default(block, &detail) == RM_AGN_OK);

        OK(rm_agn_eddington_luminosity_erg_s(1.0, &v, &detail));
        CHECK(v > 1.25e38 && v < 1.27e38);
        BAD(rm_agn_eddington_luminosity_erg_s(nan, &v, &detail));
        OK(rm_agn_eddington_luminosity_erg_s_with(block, 1.0, &v, &detail));
        BAD(rm_agn_eddington_luminosity_erg_s_with(block, -1.0, &v, &detail));
        OK(rm_agn_eddington_luminosity_opacity_erg_s(1.0, 0.4, &v, &detail));
        BAD(rm_agn_eddington_luminosity_opacity_erg_s(1.0, nan, &v, &detail));
        OK(rm_agn_eddington_luminosity_opacity_erg_s_with(block, 1.0, 0.4, &v, &detail));
        BAD(rm_agn_eddington_luminosity_opacity_erg_s_with(block, nan, 0.4, &v, &detail));
        OK(rm_agn_electron_scattering_opacity_cm2_g(0.7, &v, &detail));
        BAD(rm_agn_electron_scattering_opacity_cm2_g(nan, &v, &detail));
        OK(rm_agn_electron_scattering_opacity_cm2_g_with(block, 0.7, &v, &detail));
        BAD(rm_agn_electron_scattering_opacity_cm2_g_with(block, 2.0, &v, &detail));
        OK(rm_agn_eddington_ratio(1e45, 1e7, &v, &detail));
        BAD(rm_agn_eddington_ratio(nan, 1e7, &v, &detail));
        OK(rm_agn_eddington_ratio_with(block, 1e45, 1e7, &v, &detail));
        BAD(rm_agn_eddington_ratio_with(block, 1e45, -1.0, &v, &detail));
        OK(rm_agn_accretion_rate_msun_yr(1e45, &v, &detail));
        BAD(rm_agn_accretion_rate_msun_yr(nan, &v, &detail));
        OK(rm_agn_accretion_rate_msun_yr_with(block, 1e45, &v, &detail));
        BAD(rm_agn_accretion_rate_msun_yr_with(block, -1.0, &v, &detail));
        OK(rm_agn_eddington_accretion_rate_msun_yr(1e7, &v, &detail));
        BAD(rm_agn_eddington_accretion_rate_msun_yr(nan, &v, &detail));
        OK(rm_agn_eddington_accretion_rate_msun_yr_with(block, 1e7, &v, &detail));
        BAD(rm_agn_eddington_accretion_rate_msun_yr_with(block, -1.0, &v, &detail));
        OK(rm_agn_salpeter_time_yr(0.5, &v, &detail));
        BAD(rm_agn_salpeter_time_yr(nan, &v, &detail));
        OK(rm_agn_salpeter_time_yr_with(block, 0.5, &v, &detail));
        BAD(rm_agn_salpeter_time_yr_with(block, -1.0, &v, &detail));
        OK(rm_agn_mass_after_growth_msun(1e6, 0.5, 1e7, &v, &detail));
        BAD(rm_agn_mass_after_growth_msun(nan, 0.5, 1e7, &v, &detail));
        OK(rm_agn_mass_after_growth_msun_with(block, 1e6, 0.5, 1e7, &v, &detail));
        BAD(rm_agn_mass_after_growth_msun_with(block, 1e6, 0.5, nan, &v, &detail));
        OK(rm_agn_accretion_rate_thin_disc_msun_yr(1e45, 1e8, 0.5, &v, &detail));
        BAD(rm_agn_accretion_rate_thin_disc_msun_yr(nan, 1e8, 0.5, &v, &detail));
        OK(rm_agn_accretion_rate_thin_disc_msun_yr_with(block, 1e45, 1e8, 0.5, &v, &detail));
        BAD(rm_agn_accretion_rate_thin_disc_msun_yr_with(block, 1e45, 1e8, nan, &v, &detail));
        OK(rm_agn_dimensionless_accretion_rate_thin_disc(1e45, 1e8, 0.5, &v, &detail));
        BAD(rm_agn_dimensionless_accretion_rate_thin_disc(nan, 1e8, 0.5, &v, &detail));
        OK(rm_agn_dimensionless_accretion_rate_thin_disc_with(block, 1e45, 1e8, 0.5, &v, &detail));
        BAD(rm_agn_dimensionless_accretion_rate_thin_disc_with(block, 1e45, 1e8, nan, &v, &detail));

        OK(rm_agn_rest_frame_lag_days(20.0, 0.5, &v, &detail));
        CHECK(v == 20.0 / 1.5);
        BAD(rm_agn_rest_frame_lag_days(nan, 0.5, &v, &detail));
        OK(rm_agn_virial_product_msun(1.0, 1000.0, &v, &detail));
        BAD(rm_agn_virial_product_msun(nan, 1000.0, &v, &detail));
        OK(rm_agn_virial_product_msun_with(block, 1.0, 1000.0, &v, &detail));
        BAD(rm_agn_virial_product_msun_with(block, 1.0, nan, &v, &detail));
        OK(rm_agn_reverberation_log_mass_msun(RM_AGN_WIDTH_FWHM, 1.0, 1000.0, &v, &detail));
        BAD(rm_agn_reverberation_log_mass_msun(99, 1.0, 1000.0, &v, &detail));
        OK(rm_agn_reverberation_log_mass_msun_with(block, RM_AGN_WIDTH_LINE_DISPERSION, 1.0, 1000.0, &v, &detail));
        BAD(rm_agn_reverberation_log_mass_msun_with(block, RM_AGN_WIDTH_FWHM, nan, 1000.0, &v, &detail));
        k = "vp06_hbeta_fwhm_l5100";
        OK(rm_agn_virial_log_mass_msun(k, strlen(k), 4000.0, 1e44, &v, &detail));
        BAD(rm_agn_virial_log_mass_msun(k, strlen(k), nan, 1e44, &v, &detail));
        CHECK(rm_agn_virial_log_mass_msun("nothing", 7, 4000.0, 1e44, &v, &detail) == RM_AGN_CONFIG_UNKNOWN_SET);
        OK(rm_agn_single_epoch_log_mass_msun(RM_AGN_LINE_HBETA, 4000.0, 1e44, &v, &detail));
        BAD(rm_agn_single_epoch_log_mass_msun(-1, 4000.0, 1e44, &v, &detail));
        OK(rm_agn_single_epoch_log_mass_msun_with(block, RM_AGN_LINE_MGII, 4000.0, 1e44, &v, &detail));
        BAD(rm_agn_single_epoch_log_mass_msun_with(block, RM_AGN_LINE_CIV, nan, 1e44, &v, &detail));
        k = "bentz13_rl_all";
        OK(rm_agn_radius_luminosity_log_radius_light_days(k, strlen(k), 1e44, &v, &detail));
        BAD(rm_agn_radius_luminosity_log_radius_light_days(k, strlen(k), nan, &v, &detail));
        OK(rm_agn_hbeta_log_radius_light_days(1e44, &v, &detail));
        BAD(rm_agn_hbeta_log_radius_light_days(nan, &v, &detail));
        OK(rm_agn_hbeta_log_radius_light_days_with(block, 1e44, &v, &detail));
        BAD(rm_agn_hbeta_log_radius_light_days_with(block, -1.0, &v, &detail));

        k = "heckman04_oiii";
        OK(rm_agn_bolometric_luminosity_constant_erg_s(k, strlen(k), 1e40, &v, &detail));
        BAD(rm_agn_bolometric_luminosity_constant_erg_s(k, strlen(k), nan, &v, &detail));
        k = "netzer19_5100";
        OK(rm_agn_bolometric_luminosity_power_law_erg_s(k, strlen(k), 1e44, &v, &detail));
        BAD(rm_agn_bolometric_luminosity_power_law_erg_s(k, strlen(k), nan, &v, &detail));
        OK(rm_agn_xray_bolometric_correction(1e45, &v, &detail));
        BAD(rm_agn_xray_bolometric_correction(nan, &v, &detail));
        OK(rm_agn_xray_bolometric_correction_with(block, 1e45, &v, &detail));
        BAD(rm_agn_xray_bolometric_correction_with(block, -1.0, &v, &detail));
        OK(rm_agn_bolometric_luminosity_xray_erg_s(1e43, &v, &detail));
        BAD(rm_agn_bolometric_luminosity_xray_erg_s(nan, &v, &detail));
        OK(rm_agn_bolometric_luminosity_xray_erg_s_with(block, 1e43, &v, &detail));
        BAD(rm_agn_bolometric_luminosity_xray_erg_s_with(block, -1.0, &v, &detail));
        OK(rm_agn_alpha_ox(1e30, 1e26, &v, &detail));
        BAD(rm_agn_alpha_ox(nan, 1e26, &v, &detail));
        OK(rm_agn_alpha_ox_with(block, 1e30, 1e26, &v, &detail));
        BAD(rm_agn_alpha_ox_with(block, 1e30, nan, &v, &detail));
        OK(rm_agn_bolometric_luminosity_continuum_erg_s(RM_AGN_BAND_5100, 1e45, &v, &detail));
        CHECK(fabs(v / 9.26e45 - 1.0) < 1e-12);
        BAD(rm_agn_bolometric_luminosity_continuum_erg_s(7, 1e45, &v, &detail));
        OK(rm_agn_bolometric_luminosity_continuum_erg_s_with(block, RM_AGN_BAND_1350, 1e45, &v, &detail));
        BAD(rm_agn_bolometric_luminosity_continuum_erg_s_with(block, RM_AGN_BAND_3000, nan, &v, &detail));
        OK(rm_agn_log_luminosity_2_kev_erg_s_hz(30.5, &v, &detail));
        BAD(rm_agn_log_luminosity_2_kev_erg_s_hz(nan, &v, &detail));
        OK(rm_agn_log_luminosity_2_kev_erg_s_hz_with(block, 30.5, &v, &detail));
        BAD(rm_agn_log_luminosity_2_kev_erg_s_hz_with(block, nan, &v, &detail));
        OK(rm_agn_alpha_ox_expected(30.5, &v, &detail));
        BAD(rm_agn_alpha_ox_expected(nan, &v, &detail));
        OK(rm_agn_alpha_ox_expected_with(block, 30.5, &v, &detail));
        BAD(rm_agn_alpha_ox_expected_with(block, nan, &v, &detail));

        OK(rm_agn_power_law_band_ratio(1.8, 2.0, 10.0, 0.5, 2.0, &v, &detail));
        BAD(rm_agn_power_law_band_ratio(nan, 2.0, 10.0, 0.5, 2.0, &v, &detail));
        OK(rm_agn_xray_luminosity_erg_s(1e-12, 100.0, 0.1, 1.8, &v, &detail));
        BAD(rm_agn_xray_luminosity_erg_s(nan, 100.0, 0.1, 1.8, &v, &detail));
        OK(rm_agn_xray_luminosity_erg_s_with(block, 1e-12, 100.0, 0.1, 1.8, &v, &detail));
        BAD(rm_agn_xray_luminosity_erg_s_with(block, 1e-12, nan, 0.1, 1.8, &v, &detail));
        OK(rm_agn_log_luminosity_2_10_kev_from_mir_erg_s(43.0, &v, &detail));
        BAD(rm_agn_log_luminosity_2_10_kev_from_mir_erg_s(nan, &v, &detail));
        OK(rm_agn_log_luminosity_2_10_kev_from_mir_erg_s_with(block, 43.0, &v, &detail));
        BAD(rm_agn_log_luminosity_2_10_kev_from_mir_erg_s_with(block, nan, &v, &detail));

        OK(rm_agn_radio_luminosity_w_hz(1.0, 100.0, 0.0, -0.7, &v, &detail));
        BAD(rm_agn_radio_luminosity_w_hz(nan, 100.0, 0.0, -0.7, &v, &detail));
        OK(rm_agn_radio_luminosity_w_hz_with(block, 1.0, 100.0, 0.0, -0.7, &v, &detail));
        BAD(rm_agn_radio_luminosity_w_hz_with(block, 1.0, nan, 0.0, -0.7, &v, &detail));
        OK(rm_agn_radio_loudness(0.01, 1.4, 1.0, -0.5, 0.001, &v, &detail));
        BAD(rm_agn_radio_loudness(nan, 1.4, 1.0, -0.5, 0.001, &v, &detail));
        OK(rm_agn_radio_loudness_with(block, 0.01, 1.4, 1.0, -0.5, 0.001, &v, &detail));
        BAD(rm_agn_radio_loudness_with(block, 0.01, 1.4, 1.0, -0.5, nan, &v, &detail));
        OK(rm_agn_log_radio_core_luminosity_erg_s(43.0, 8.0, &v, &detail));
        BAD(rm_agn_log_radio_core_luminosity_erg_s(nan, 8.0, &v, &detail));
        OK(rm_agn_log_radio_core_luminosity_erg_s_with(block, 43.0, 8.0, &v, &detail));
        BAD(rm_agn_log_radio_core_luminosity_erg_s_with(block, 43.0, nan, &v, &detail));
        OK(rm_agn_log_mass_msun_from_fundamental_plane(38.0, 43.0, &v, &detail));
        BAD(rm_agn_log_mass_msun_from_fundamental_plane(nan, 43.0, &v, &detail));
        OK(rm_agn_log_mass_msun_from_fundamental_plane_with(block, 38.0, 43.0, &v, &detail));
        BAD(rm_agn_log_mass_msun_from_fundamental_plane_with(block, 38.0, nan, &v, &detail));
        k = "cavagnolo10_14";
        OK(rm_agn_log_cavity_power_erg_s(k, strlen(k), 40.0, &v, &detail));
        BAD(rm_agn_log_cavity_power_erg_s(k, strlen(k), nan, &v, &detail));
#undef OK
#undef BAD
    }

    /* The calls of the modules scaling, diagnostics, outflow and lf. */
    {
        double v = 0.0;
        int32_t cls = -1;
        rm_agn_line_velocities lv;
        rm_agn_gaussian_component comps[2] = {{3.0, -80.0, 150.0}, {1.2, -450.0, 300.0}};
        const double vel[5] = {-600.0, -300.0, 0.0, 300.0, 600.0};
        const double flux[5] = {0.2, 1.0, 3.0, 1.0, 0.2};
        const double vols[3] = {1e6, 2e6, 5e5};
        rm_agn_uncertain u;
        rm_agn_mag_parameters mp;
        const char *k;
#define OK(call) do { v = -1.0; CHECK((call) == RM_AGN_OK); CHECK(isfinite(v)); } while (0)
#define BAD(call) do { v = 777.0; CHECK((call) != RM_AGN_OK); CHECK(v == 777.0); } while (0)
#define OKI(call) do { cls = -1; CHECK((call) == RM_AGN_OK); CHECK(cls >= 0); } while (0)
#define BADI(call) do { cls = 99; CHECK((call) != RM_AGN_OK); CHECK(cls == 99); } while (0)
        const double nan = NAN;
        CHECK(rm_agn_settings_default(block, &detail) == RM_AGN_OK);

        k = "kh13_msigma";
        OK(rm_agn_host_log_mass_msun(k, strlen(k), 100.0, &v, &detail));
        BAD(rm_agn_host_log_mass_msun(k, strlen(k), nan, &v, &detail));
        BAD(rm_agn_host_log_mass_msun("nope", 4, 100.0, &v, &detail));
        CHECK(rm_agn_host_log_mass_msun("nope", 4, 100.0, &v, &detail) == RM_AGN_CONFIG_UNKNOWN_SET);
        OK(rm_agn_log_mass_msun_from_velocity_dispersion(150.0, &v, &detail));
        BAD(rm_agn_log_mass_msun_from_velocity_dispersion(nan, &v, &detail));
        OK(rm_agn_log_mass_msun_from_bulge_mass(1e10, &v, &detail));
        BAD(rm_agn_log_mass_msun_from_bulge_mass(nan, &v, &detail));
        OK(rm_agn_log_mass_msun_from_bulge_luminosity_k(1e10, &v, &detail));
        BAD(rm_agn_log_mass_msun_from_bulge_luminosity_k(nan, &v, &detail));
        OK(rm_agn_log_mass_msun_from_bulge_luminosity_v(1e10, &v, &detail));
        BAD(rm_agn_log_mass_msun_from_bulge_luminosity_v(nan, &v, &detail));
        OK(rm_agn_log_mass_msun_from_stellar_mass(1e10, &v, &detail));
        BAD(rm_agn_log_mass_msun_from_stellar_mass(nan, &v, &detail));
        OK(rm_agn_sphere_of_influence_radius_pc(1e8, 200.0, &v, &detail));
        BAD(rm_agn_sphere_of_influence_radius_pc(nan, 200.0, &v, &detail));
        OK(rm_agn_sphere_of_influence_radius_pc_with(block, 1e8, 200.0, &v, &detail));
        BAD(rm_agn_sphere_of_influence_radius_pc_with(block, 1e8, nan, &v, &detail));
        OK(rm_agn_sphere_of_influence_angle_arcsec(1e8, 200.0, 16.5, &v, &detail));
        BAD(rm_agn_sphere_of_influence_angle_arcsec(nan, 200.0, 16.5, &v, &detail));
        OK(rm_agn_sphere_of_influence_angle_arcsec_with(block, 1e8, 200.0, 16.5, &v, &detail));
        BAD(rm_agn_sphere_of_influence_angle_arcsec_with(block, 1e8, 200.0, nan, &v, &detail));

        k = "ka03_sf_nii";
        OK(rm_agn_demarcation_log_ratio(k, strlen(k), -2.95, &v, &detail));
        BAD(rm_agn_demarcation_log_ratio(k, strlen(k), nan, &v, &detail));
        OK(rm_agn_demarcation_excess_dex(k, strlen(k), -2.95, 0.3, &v, &detail));
        BAD(rm_agn_demarcation_excess_dex(k, strlen(k), -2.95, nan, &v, &detail));
        OKI(rm_agn_nii_class(-1.0, 0.0, &cls, &detail));
        BADI(rm_agn_nii_class(nan, 0.0, &cls, &detail));
        OKI(rm_agn_nii_class_with(block, -1.0, 0.0, &cls, &detail));
        BADI(rm_agn_nii_class_with(block, -1.0, nan, &cls, &detail));
        OKI(rm_agn_sii_class(-1.0, 0.0, &cls, &detail));
        BADI(rm_agn_sii_class(nan, 0.0, &cls, &detail));
        OKI(rm_agn_sii_class_with(block, -1.0, 0.0, &cls, &detail));
        BADI(rm_agn_sii_class_with(block, -1.0, nan, &cls, &detail));
        OKI(rm_agn_oi_class(-1.5, 0.0, &cls, &detail));
        BADI(rm_agn_oi_class(nan, 0.0, &cls, &detail));
        OKI(rm_agn_oi_class_with(block, -1.5, 0.0, &cls, &detail));
        BADI(rm_agn_oi_class_with(block, -1.5, nan, &cls, &detail));
        OKI(rm_agn_combined_class(-1.0, -1.0, -1.5, 0.0, &cls, &detail));
        BADI(rm_agn_combined_class(nan, -1.0, -1.5, 0.0, &cls, &detail));
        OKI(rm_agn_combined_class_with(block, -1.0, -1.0, -1.5, 0.0, &cls, &detail));
        BADI(rm_agn_combined_class_with(block, -1.0, -1.0, -1.5, nan, &cls, &detail));
        OK(rm_agn_electron_density_cm3(RM_AGN_DOUBLET_SII, 0.4385109, &v, &detail));
        BAD(rm_agn_electron_density_cm3(RM_AGN_DOUBLET_SII, nan, &v, &detail));
        BAD(rm_agn_electron_density_cm3(99, 0.4385109, &v, &detail));
        OK(rm_agn_electron_density_cm3_with(block, RM_AGN_DOUBLET_OII, 0.3849719, &v, &detail));
        BAD(rm_agn_electron_density_cm3_with(block, RM_AGN_DOUBLET_OII, nan, &v, &detail));
        OK(rm_agn_electron_temperature_oiii_k(8.0, &v, &detail));
        BAD(rm_agn_electron_temperature_oiii_k(nan, &v, &detail));
        OK(rm_agn_electron_temperature_oiii_k_with(block, 8.0, &v, &detail));
        BAD(rm_agn_electron_temperature_oiii_k_with(block, nan, &v, &detail));

        OK(rm_agn_outflow_max_velocity_km_s(-640.0, 210.0, &v, &detail));
        BAD(rm_agn_outflow_max_velocity_km_s(nan, 210.0, &v, &detail));
        OK(rm_agn_outflow_max_velocity_km_s_with(block, -640.0, 210.0, &v, &detail));
        BAD(rm_agn_outflow_max_velocity_km_s_with(block, -640.0, nan, &v, &detail));
        OK(rm_agn_ionised_gas_mass_balmer_msun(RM_AGN_GAS_LINE_HBETA, 3.2e43, 350.0, &v, &detail));
        BAD(rm_agn_ionised_gas_mass_balmer_msun(RM_AGN_GAS_LINE_HBETA, nan, 350.0, &v, &detail));
        OK(rm_agn_ionised_gas_mass_balmer_msun_with(block, RM_AGN_GAS_LINE_HALPHA, 3.2e43, 350.0, &v, &detail));
        BAD(rm_agn_ionised_gas_mass_balmer_msun_with(block, 9, 3.2e43, 350.0, &v, &detail));
        OK(rm_agn_ionised_gas_mass_oiii_msun(4.5e43, 800.0, -0.3, &v, &detail));
        BAD(rm_agn_ionised_gas_mass_oiii_msun(nan, 800.0, -0.3, &v, &detail));
        OK(rm_agn_ionised_gas_mass_oiii_msun_with(block, 4.5e43, 800.0, -0.3, &v, &detail));
        BAD(rm_agn_ionised_gas_mass_oiii_msun_with(block, 4.5e43, 800.0, nan, &v, &detail));
        OK(rm_agn_mass_outflow_rate_msun_yr(2.5e9, 900.0, 2.2, &v, &detail));
        BAD(rm_agn_mass_outflow_rate_msun_yr(nan, 900.0, 2.2, &v, &detail));
        OK(rm_agn_mass_outflow_rate_msun_yr_with(block, 2.5e9, 900.0, 2.2, &v, &detail));
        BAD(rm_agn_mass_outflow_rate_msun_yr_with(block, 2.5e9, 900.0, nan, &v, &detail));
        OK(rm_agn_outflow_kinetic_power_erg_s(350.0, 1100.0, 300.0, &v, &detail));
        BAD(rm_agn_outflow_kinetic_power_erg_s(nan, 1100.0, 300.0, &v, &detail));
        OK(rm_agn_outflow_kinetic_power_erg_s_with(block, 350.0, 1100.0, 300.0, &v, &detail));
        BAD(rm_agn_outflow_kinetic_power_erg_s_with(block, 350.0, 1100.0, nan, &v, &detail));
        OK(rm_agn_outflow_momentum_rate_dyn(350.0, 1100.0, &v, &detail));
        BAD(rm_agn_outflow_momentum_rate_dyn(nan, 1100.0, &v, &detail));
        OK(rm_agn_outflow_momentum_rate_dyn_with(block, 350.0, 1100.0, &v, &detail));
        BAD(rm_agn_outflow_momentum_rate_dyn_with(block, 350.0, nan, &v, &detail));
        CHECK(rm_agn_profile_velocities(vel, 5, flux, 5, &lv, &detail) == RM_AGN_OK);
        CHECK(lv.v10_km_s < lv.v50_km_s && lv.v50_km_s < lv.v90_km_s);
        CHECK(rm_agn_profile_velocities(vel, 5, flux, 4, &lv, &detail) != RM_AGN_OK);
        CHECK(rm_agn_gaussian_sum_velocities(comps, 2, &lv, &detail) == RM_AGN_OK);
        CHECK(lv.w80_km_s > 0.0);
        CHECK(rm_agn_gaussian_sum_velocities(comps, 0, &lv, &detail) != RM_AGN_OK);

        OK(rm_agn_double_power_law_per_dex(44.0, 44.0, 1e-6, 0.5, 2.5, &v, &detail));
        BAD(rm_agn_double_power_law_per_dex(nan, 44.0, 1e-6, 0.5, 2.5, &v, &detail));
        OK(rm_agn_double_power_law_per_mag(-26.0, -26.0, 2e-6, -1.5, -3.5, &v, &detail));
        BAD(rm_agn_double_power_law_per_mag(nan, -26.0, 2e-6, -1.5, -3.5, &v, &detail));
        CHECK(rm_agn_double_power_law_mag_parameters(1e-6, 0.5, 2.5, &mp, &detail) == RM_AGN_OK);
        CHECK(mp.alpha == -1.5 && mp.beta == -3.5);
        CHECK(rm_agn_double_power_law_mag_parameters(nan, 0.5, 2.5, &mp, &detail) != RM_AGN_OK);
        OK(rm_agn_bolometric_lf_per_dex_mpc3(45.0, 0.5, &v, &detail));
        BAD(rm_agn_bolometric_lf_per_dex_mpc3(nan, 0.5, &v, &detail));
        OK(rm_agn_bolometric_lf_per_dex_mpc3_with(block, 45.0, 0.5, &v, &detail));
        BAD(rm_agn_bolometric_lf_per_dex_mpc3_with(block, 45.0, nan, &v, &detail));
        OK(rm_agn_xray_lf_per_dex_mpc3(43.0, 0.3, &v, &detail));
        BAD(rm_agn_xray_lf_per_dex_mpc3(nan, 0.3, &v, &detail));
        OK(rm_agn_xray_lf_per_dex_mpc3_with(block, 43.0, 0.3, &v, &detail));
        BAD(rm_agn_xray_lf_per_dex_mpc3_with(block, 43.0, nan, &v, &detail));
        OKI(rm_agn_irac_agn_selected(1.0, 1.5, 3.0, 6.0, &cls, &detail));
        BADI(rm_agn_irac_agn_selected(nan, 1.5, 3.0, 6.0, &cls, &detail));
        OKI(rm_agn_irac_agn_selected_with(block, 1.0, 1.5, 3.0, 6.0, &cls, &detail));
        BADI(rm_agn_irac_agn_selected_with(block, 1.0, 1.5, 3.0, nan, &cls, &detail));
        CHECK(rm_agn_one_over_va_density(vols, 3, 0.5, &u, &detail) == RM_AGN_OK);
        CHECK(u.value > 0.0);
        CHECK(rm_agn_one_over_va_density(vols, 3, nan, &u, &detail) != RM_AGN_OK);
        CHECK(rm_agn_binned_density(2, vols, 2, vols, 2, &u, &detail) != RM_AGN_OK || u.value > 0.0);
        CHECK(rm_agn_binned_density(2, vols, 3, vols, 2, &u, &detail) != RM_AGN_OK);
#undef OK
#undef BAD
#undef OKI
#undef BADI
    }

    free(block);
    if (failures == 0) printf("smoke: ok\n");
    return failures == 0 ? 0 : 1;
}
