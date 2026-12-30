<?php
// DO NOT EDIT: written by tools/gen_php.py from capi/include/ricemath_agn.h.
declare(strict_types=1);

namespace RiceMath\Agn;

/** The functions of the library: one static method for each function and form. */
final class Agn
{
    private function __construct()
    {
    }

    /**
     * The Eddington luminosity in erg/s of a mass in solar masses (default settings).
     *
     * Result unit: erg/s.
     */
    public static function eddington_luminosity_erg_s(float $mass_msun, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_eddington_luminosity_erg_s', 'rm_agn_eddington_luminosity_erg_s_with', $settings, null, [$mass_msun], false);
    }

    /**
     * The Eddington luminosity in erg/s for a given opacity in cm^2/g.
     *
     * Result unit: erg/s.
     */
    public static function eddington_luminosity_opacity_erg_s(float $mass_msun, float $opacity_cm2_g, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_eddington_luminosity_opacity_erg_s', 'rm_agn_eddington_luminosity_opacity_erg_s_with', $settings, null, [$mass_msun, $opacity_cm2_g], false);
    }

    /**
     * The electron scattering opacity in cm^2/g of a hydrogen mass fraction.
     *
     * Result unit: cm^2/g.
     */
    public static function electron_scattering_opacity_cm2_g(float $hydrogen_mass_fraction, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_electron_scattering_opacity_cm2_g', 'rm_agn_electron_scattering_opacity_cm2_g_with', $settings, null, [$hydrogen_mass_fraction], false);
    }

    /**
     * The Eddington ratio of a bolometric luminosity in erg/s and a mass in solar masses.
     *
     * Result unit: 1.
     */
    public static function eddington_ratio(float $luminosity_bol_erg_s, float $mass_msun, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_eddington_ratio', 'rm_agn_eddington_ratio_with', $settings, null, [$luminosity_bol_erg_s, $mass_msun], false);
    }

    /**
     * The accretion rate in Msun/yr of a bolometric luminosity in erg/s.
     *
     * Result unit: Msun/yr.
     */
    public static function accretion_rate_msun_yr(float $luminosity_bol_erg_s, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_accretion_rate_msun_yr', 'rm_agn_accretion_rate_msun_yr_with', $settings, null, [$luminosity_bol_erg_s], false);
    }

    /**
     * The Eddington accretion rate in Msun/yr of a mass in solar masses.
     *
     * Result unit: Msun/yr.
     */
    public static function eddington_accretion_rate_msun_yr(float $mass_msun, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_eddington_accretion_rate_msun_yr', 'rm_agn_eddington_accretion_rate_msun_yr_with', $settings, null, [$mass_msun], false);
    }

    /**
     * The Salpeter time in years of an Eddington ratio.
     *
     * Result unit: yr.
     */
    public static function salpeter_time_yr(float $eddington_ratio, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_salpeter_time_yr', 'rm_agn_salpeter_time_yr_with', $settings, null, [$eddington_ratio], false);
    }

    /**
     * The mass in solar masses after growth at a constant Eddington ratio for a time in years.
     *
     * Result unit: Msun.
     */
    public static function mass_after_growth_msun(float $mass_msun, float $eddington_ratio, float $time_yr, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_mass_after_growth_msun', 'rm_agn_mass_after_growth_msun_with', $settings, null, [$mass_msun, $eddington_ratio, $time_yr], false);
    }

    /**
     * The thin disc accretion rate in Msun/yr from the optical luminosity in erg/s, the mass in solar masses and the cosine of the inclination.
     *
     * Result unit: Msun/yr.
     */
    public static function accretion_rate_thin_disc_msun_yr(float $luminosity_opt_erg_s, float $mass_msun, float $cos_inclination, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_accretion_rate_thin_disc_msun_yr', 'rm_agn_accretion_rate_thin_disc_msun_yr_with', $settings, null, [$luminosity_opt_erg_s, $mass_msun, $cos_inclination], false);
    }

    /**
     * The dimensionless thin disc accretion rate from the luminosity at 5100 Angstrom in erg/s.
     */
    public static function dimensionless_accretion_rate_thin_disc(float $luminosity_5100_erg_s, float $mass_msun, float $cos_inclination, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_dimensionless_accretion_rate_thin_disc', 'rm_agn_dimensionless_accretion_rate_thin_disc_with', $settings, null, [$luminosity_5100_erg_s, $mass_msun, $cos_inclination], false);
    }

    /**
     * The rest frame lag in days of an observed lag in days at a redshift.
     */
    public static function rest_frame_lag_days(float $lag_observed_days, float $redshift): float
    {
        return Native::plain('rm_agn_rest_frame_lag_days', null, $settings, null, [$lag_observed_days, $redshift], false);
    }

    /**
     * The virial product in solar masses of a lag in days and a line width in km/s.
     */
    public static function virial_product_msun(float $lag_days, float $line_width_km_s, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_virial_product_msun', 'rm_agn_virial_product_msun_with', $settings, null, [$lag_days, $line_width_km_s], false);
    }

    /**
     * The log mass in solar masses from a lag; 'width_kind' is 'RM_AGN_WIDTH_*'.
     */
    public static function reverberation_log_mass_msun(WidthKind $width_kind, float $lag_days, float $line_width_km_s, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_reverberation_log_mass_msun', 'rm_agn_reverberation_log_mass_msun_with', $settings, null, [$width_kind->value, $lag_days, $line_width_km_s], false);
    }

    /**
     * The single epoch log mass in solar masses of a line ('RM_AGN_LINE_*'), a width in km/s and a luminosity in erg/s.
     */
    public static function single_epoch_log_mass_msun(Line $line, float $line_width_km_s, float $luminosity_erg_s, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_single_epoch_log_mass_msun', 'rm_agn_single_epoch_log_mass_msun_with', $settings, null, [$line->value, $line_width_km_s, $luminosity_erg_s], false);
    }

    /**
     * The log radius in light days of the H-beta region from the luminosity at 5100 Angstrom in erg/s.
     */
    public static function hbeta_log_radius_light_days(float $luminosity_5100_erg_s, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_hbeta_log_radius_light_days', 'rm_agn_hbeta_log_radius_light_days_with', $settings, null, [$luminosity_5100_erg_s], false);
    }

    /**
     * The X-ray bolometric correction of a bolometric luminosity in erg/s.
     */
    public static function xray_bolometric_correction(float $luminosity_bol_erg_s, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_xray_bolometric_correction', 'rm_agn_xray_bolometric_correction_with', $settings, null, [$luminosity_bol_erg_s], false);
    }

    /**
     * The bolometric luminosity in erg/s from the 2-10 keV luminosity in erg/s.
     */
    public static function bolometric_luminosity_xray_erg_s(float $luminosity_2_10_kev_erg_s, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_bolometric_luminosity_xray_erg_s', 'rm_agn_bolometric_luminosity_xray_erg_s_with', $settings, null, [$luminosity_2_10_kev_erg_s], false);
    }

    /**
     * The optical to X-ray spectral index from the luminosities at 2500 Angstrom and 2 keV in erg/s/Hz.
     */
    public static function alpha_ox(float $luminosity_2500_erg_s_hz, float $luminosity_2_kev_erg_s_hz, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_alpha_ox', 'rm_agn_alpha_ox_with', $settings, null, [$luminosity_2500_erg_s_hz, $luminosity_2_kev_erg_s_hz], false);
    }

    /**
     * The bolometric luminosity in erg/s from 'lambda L_lambda' of a band ('RM_AGN_BAND_*').
     */
    public static function bolometric_luminosity_continuum_erg_s(Band $band, float $luminosity_erg_s, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_bolometric_luminosity_continuum_erg_s', 'rm_agn_bolometric_luminosity_continuum_erg_s_with', $settings, null, [$band->value, $luminosity_erg_s], false);
    }

    /**
     * The log luminosity at 2 keV in erg/s/Hz from the log luminosity at 2500 Angstrom.
     */
    public static function log_luminosity_2_kev_erg_s_hz(float $log_luminosity_2500_erg_s_hz, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_log_luminosity_2_kev_erg_s_hz', 'rm_agn_log_luminosity_2_kev_erg_s_hz_with', $settings, null, [$log_luminosity_2500_erg_s_hz], false);
    }

    /**
     * The expected optical to X-ray index from the log luminosity at 2500 Angstrom.
     */
    public static function alpha_ox_expected(float $log_luminosity_2500_erg_s_hz, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_alpha_ox_expected', 'rm_agn_alpha_ox_expected_with', $settings, null, [$log_luminosity_2500_erg_s_hz], false);
    }

    /**
     * The ratio of the power law flux in a target band to that in a source band (energies in keV).
     */
    public static function power_law_band_ratio(float $photon_index, float $from_low_kev, float $from_high_kev, float $to_low_kev, float $to_high_kev): float
    {
        return Native::plain('rm_agn_power_law_band_ratio', null, $settings, null, [$photon_index, $from_low_kev, $from_high_kev, $to_low_kev, $to_high_kev], false);
    }

    /**
     * The 2-10 keV luminosity in erg/s from a flux in erg/s/cm^2, a distance in Mpc, a redshift and a photon index.
     */
    public static function xray_luminosity_erg_s(float $flux_erg_s_cm2, float $luminosity_distance_mpc, float $redshift, float $photon_index, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_xray_luminosity_erg_s', 'rm_agn_xray_luminosity_erg_s_with', $settings, null, [$flux_erg_s_cm2, $luminosity_distance_mpc, $redshift, $photon_index], false);
    }

    /**
     * The log 2-10 keV luminosity in erg/s from the log luminosity at 12 um in erg/s.
     */
    public static function log_luminosity_2_10_kev_from_mir_erg_s(float $log_luminosity_12um_erg_s, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_log_luminosity_2_10_kev_from_mir_erg_s', 'rm_agn_log_luminosity_2_10_kev_from_mir_erg_s_with', $settings, null, [$log_luminosity_12um_erg_s], false);
    }

    /**
     * The radio luminosity in W/Hz from a flux density in Jy, a distance in Mpc, a redshift and a spectral index.
     */
    public static function radio_luminosity_w_hz(float $flux_density_jy, float $luminosity_distance_mpc, float $redshift, float $spectral_index, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_radio_luminosity_w_hz', 'rm_agn_radio_luminosity_w_hz_with', $settings, null, [$flux_density_jy, $luminosity_distance_mpc, $redshift, $spectral_index], false);
    }

    /**
     * The radio loudness from the radio flux density in Jy at a frequency in GHz and the flux density at 2500 Angstrom in Jy.
     */
    public static function radio_loudness(float $flux_density_radio_jy, float $frequency_ghz, float $redshift, float $spectral_index, float $flux_density_2500_jy, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_radio_loudness', 'rm_agn_radio_loudness_with', $settings, null, [$flux_density_radio_jy, $frequency_ghz, $redshift, $spectral_index, $flux_density_2500_jy], false);
    }

    /**
     * The log radio core luminosity in erg/s from the log 2-10 keV luminosity in erg/s and the log mass in solar masses.
     */
    public static function log_radio_core_luminosity_erg_s(float $log_luminosity_2_10_kev_erg_s, float $log_mass_msun, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_log_radio_core_luminosity_erg_s', 'rm_agn_log_radio_core_luminosity_erg_s_with', $settings, null, [$log_luminosity_2_10_kev_erg_s, $log_mass_msun], false);
    }

    /**
     * The log mass in solar masses from the fundamental plane.
     */
    public static function log_mass_msun_from_fundamental_plane(float $log_radio_core_luminosity_erg_s, float $log_luminosity_2_10_kev_erg_s, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_log_mass_msun_from_fundamental_plane', 'rm_agn_log_mass_msun_from_fundamental_plane_with', $settings, null, [$log_radio_core_luminosity_erg_s, $log_luminosity_2_10_kev_erg_s], false);
    }

    /**
     * The log mass in solar masses of a virial set (key, for example 'vp06_hbeta_fwhm_l5100'), a line width in km/s and a luminosity in erg/s.
     */
    public static function virial_log_mass_msun(string $set_key, float $line_width_km_s, float $luminosity_erg_s): float
    {
        return Native::plain('rm_agn_virial_log_mass_msun', null, $settings, $set_key, [$line_width_km_s, $luminosity_erg_s], false);
    }

    /**
     * The log radius in light days of a radius-luminosity set (key, for example 'bentz13_rl_all') and a luminosity in erg/s.
     */
    public static function radius_luminosity_log_radius_light_days(string $set_key, float $luminosity_erg_s): float
    {
        return Native::plain('rm_agn_radius_luminosity_log_radius_light_days', null, $settings, $set_key, [$luminosity_erg_s], false);
    }

    /**
     * The bolometric luminosity in erg/s with a constant correction set (key, for example 'heckman04_oiii').
     */
    public static function bolometric_luminosity_constant_erg_s(string $set_key, float $luminosity_erg_s): float
    {
        return Native::plain('rm_agn_bolometric_luminosity_constant_erg_s', null, $settings, $set_key, [$luminosity_erg_s], false);
    }

    /**
     * The bolometric luminosity in erg/s with a power law correction set (key, for example 'netzer19_5100').
     */
    public static function bolometric_luminosity_power_law_erg_s(string $set_key, float $luminosity_erg_s): float
    {
        return Native::plain('rm_agn_bolometric_luminosity_power_law_erg_s', null, $settings, $set_key, [$luminosity_erg_s], false);
    }

    /**
     * The log cavity power in erg/s of a log linear set (key 'cavagnolo10_14' or 'cavagnolo10_200_400') and a log radio luminosity in erg/s.
     */
    public static function log_cavity_power_erg_s(string $set_key, float $log_radio_luminosity_erg_s): float
    {
        return Native::plain('rm_agn_log_cavity_power_erg_s', null, $settings, $set_key, [$log_radio_luminosity_erg_s], false);
    }

    /**
     * The log mass in solar masses from the velocity dispersion in km/s (default relation).
     */
    public static function log_mass_msun_from_velocity_dispersion(float $velocity_dispersion_km_s): float
    {
        return Native::plain('rm_agn_log_mass_msun_from_velocity_dispersion', null, $settings, null, [$velocity_dispersion_km_s], false);
    }

    /**
     * The log mass in solar masses from the bulge mass in solar masses (default relation).
     */
    public static function log_mass_msun_from_bulge_mass(float $bulge_mass_msun): float
    {
        return Native::plain('rm_agn_log_mass_msun_from_bulge_mass', null, $settings, null, [$bulge_mass_msun], false);
    }

    /**
     * The log mass in solar masses from the K band bulge luminosity in solar luminosities (default relation).
     */
    public static function log_mass_msun_from_bulge_luminosity_k(float $bulge_luminosity_k_lsun): float
    {
        return Native::plain('rm_agn_log_mass_msun_from_bulge_luminosity_k', null, $settings, null, [$bulge_luminosity_k_lsun], false);
    }

    /**
     * The log mass in solar masses from the V band bulge luminosity in solar luminosities (default relation).
     */
    public static function log_mass_msun_from_bulge_luminosity_v(float $bulge_luminosity_v_lsun): float
    {
        return Native::plain('rm_agn_log_mass_msun_from_bulge_luminosity_v', null, $settings, null, [$bulge_luminosity_v_lsun], false);
    }

    /**
     * The log mass in solar masses from the stellar mass in solar masses (default relation).
     */
    public static function log_mass_msun_from_stellar_mass(float $stellar_mass_msun): float
    {
        return Native::plain('rm_agn_log_mass_msun_from_stellar_mass', null, $settings, null, [$stellar_mass_msun], false);
    }

    /**
     * The radius in pc of the sphere of influence of a mass in solar masses and a dispersion in km/s.
     */
    public static function sphere_of_influence_radius_pc(float $mass_msun, float $velocity_dispersion_km_s, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_sphere_of_influence_radius_pc', 'rm_agn_sphere_of_influence_radius_pc_with', $settings, null, [$mass_msun, $velocity_dispersion_km_s], false);
    }

    /**
     * The angle in arcsec of the sphere of influence at a distance in Mpc.
     */
    public static function sphere_of_influence_angle_arcsec(float $mass_msun, float $velocity_dispersion_km_s, float $distance_mpc, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_sphere_of_influence_angle_arcsec', 'rm_agn_sphere_of_influence_angle_arcsec_with', $settings, null, [$mass_msun, $velocity_dispersion_km_s, $distance_mpc], false);
    }

    /**
     * The log mass in solar masses of a host scaling set (key, for example 'kh13_msigma') and the host property in the unit of the set.
     */
    public static function host_log_mass_msun(string $set_key, float $host_property): float
    {
        return Native::plain('rm_agn_host_log_mass_msun', null, $settings, $set_key, [$host_property], false);
    }

    /**
     * The log line ratio 'y' on a demarcation curve (key, for example 'ka03_sf_nii') at 'log_x'.
     */
    public static function demarcation_log_ratio(string $set_key, float $log_x): float
    {
        return Native::plain('rm_agn_demarcation_log_ratio', null, $settings, $set_key, [$log_x], false);
    }

    /**
     * The excess in dex of a point above a demarcation curve (key, for example 'ka03_sf_nii').
     */
    public static function demarcation_excess_dex(string $set_key, float $log_x, float $log_y): float
    {
        return Native::plain('rm_agn_demarcation_excess_dex', null, $settings, $set_key, [$log_x, $log_y], false);
    }

    /**
     * The class ('RM_AGN_CLASS_*') in the [N II] diagram.
     */
    public static function nii_class(float $log_nii_ha, float $log_oiii_hb, ?Settings $settings = null): AgnClass
    {
        return AgnClass::from(Native::plain('rm_agn_nii_class', 'rm_agn_nii_class_with', $settings, null, [$log_nii_ha, $log_oiii_hb], true));
    }

    /**
     * The class ('RM_AGN_CLASS_*') in the [S II] diagram.
     */
    public static function sii_class(float $log_sii_ha, float $log_oiii_hb, ?Settings $settings = null): AgnClass
    {
        return AgnClass::from(Native::plain('rm_agn_sii_class', 'rm_agn_sii_class_with', $settings, null, [$log_sii_ha, $log_oiii_hb], true));
    }

    /**
     * The class ('RM_AGN_CLASS_*') in the [O I] diagram.
     */
    public static function oi_class(float $log_oi_ha, float $log_oiii_hb, ?Settings $settings = null): AgnClass
    {
        return AgnClass::from(Native::plain('rm_agn_oi_class', 'rm_agn_oi_class_with', $settings, null, [$log_oi_ha, $log_oiii_hb], true));
    }

    /**
     * The class ('RM_AGN_CLASS_*') of the three diagrams together.
     */
    public static function combined_class(float $log_nii_ha, float $log_sii_ha, float $log_oi_ha, float $log_oiii_hb, ?Settings $settings = null): AgnClass
    {
        return AgnClass::from(Native::plain('rm_agn_combined_class', 'rm_agn_combined_class_with', $settings, null, [$log_nii_ha, $log_sii_ha, $log_oi_ha, $log_oiii_hb], true));
    }

    /**
     * The electron density in cm^-3 of a doublet ('RM_AGN_DOUBLET_*') and its line ratio.
     */
    public static function electron_density_cm3(Doublet $doublet, float $ratio, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_electron_density_cm3', 'rm_agn_electron_density_cm3_with', $settings, null, [$doublet->value, $ratio], false);
    }

    /**
     * The [O III] electron temperature in K of the line ratio.
     */
    public static function electron_temperature_oiii_k(float $ratio, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_electron_temperature_oiii_k', 'rm_agn_electron_temperature_oiii_k_with', $settings, null, [$ratio], false);
    }

    /**
     * The maximum outflow velocity in km/s of a shift and a width in km/s.
     *
     * Result unit: km/s.
     */
    public static function outflow_max_velocity_km_s(float $velocity_shift_km_s, float $sigma_km_s, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_outflow_max_velocity_km_s', 'rm_agn_outflow_max_velocity_km_s_with', $settings, null, [$velocity_shift_km_s, $sigma_km_s], false);
    }

    /**
     * The ionised gas mass in solar masses from a Balmer line ('RM_AGN_GAS_LINE_*'), a luminosity in erg/s and a density in cm^-3.
     *
     * Result unit: Msun.
     */
    public static function ionised_gas_mass_balmer_msun(Line $line, float $luminosity_erg_s, float $density_cm3, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_ionised_gas_mass_balmer_msun', 'rm_agn_ionised_gas_mass_balmer_msun_with', $settings, null, [$line->value, $luminosity_erg_s, $density_cm3], false);
    }

    /**
     * The ionised gas mass in solar masses from [O III], a luminosity in erg/s, a density in cm^-3 and the log oxygen abundance to solar.
     *
     * Result unit: Msun.
     */
    public static function ionised_gas_mass_oiii_msun(float $luminosity_erg_s, float $density_cm3, float $log_oxygen_to_solar, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_ionised_gas_mass_oiii_msun', 'rm_agn_ionised_gas_mass_oiii_msun_with', $settings, null, [$luminosity_erg_s, $density_cm3, $log_oxygen_to_solar], false);
    }

    /**
     * The mass outflow rate in Msun/yr of a mass in solar masses, a velocity in km/s and a radius in kpc.
     *
     * Result unit: Msun/yr.
     */
    public static function mass_outflow_rate_msun_yr(float $mass_msun, float $velocity_km_s, float $radius_kpc, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_mass_outflow_rate_msun_yr', 'rm_agn_mass_outflow_rate_msun_yr_with', $settings, null, [$mass_msun, $velocity_km_s, $radius_kpc], false);
    }

    /**
     * The kinetic power in erg/s of an outflow of a rate in Msun/yr, a velocity and a width in km/s.
     *
     * Result unit: erg/s.
     */
    public static function outflow_kinetic_power_erg_s(float $mass_rate_msun_yr, float $velocity_km_s, float $sigma_km_s, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_outflow_kinetic_power_erg_s', 'rm_agn_outflow_kinetic_power_erg_s_with', $settings, null, [$mass_rate_msun_yr, $velocity_km_s, $sigma_km_s], false);
    }

    /**
     * The momentum rate in dyn of an outflow of a rate in Msun/yr and a velocity in km/s.
     *
     * Result unit: dyn.
     */
    public static function outflow_momentum_rate_dyn(float $mass_rate_msun_yr, float $velocity_km_s, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_outflow_momentum_rate_dyn', 'rm_agn_outflow_momentum_rate_dyn_with', $settings, null, [$mass_rate_msun_yr, $velocity_km_s], false);
    }

    /**
     * The double power law per dex of the log luminosity.
     */
    public static function double_power_law_per_dex(float $log_luminosity, float $log_luminosity_star, float $phi_star, float $gamma_1, float $gamma_2): float
    {
        return Native::plain('rm_agn_double_power_law_per_dex', null, $settings, null, [$log_luminosity, $log_luminosity_star, $phi_star, $gamma_1, $gamma_2], false);
    }

    /**
     * The double power law per magnitude of the absolute magnitude.
     */
    public static function double_power_law_per_mag(float $absolute_magnitude, float $magnitude_star, float $phi_star_per_mag, float $alpha, float $beta): float
    {
        return Native::plain('rm_agn_double_power_law_per_mag', null, $settings, null, [$absolute_magnitude, $magnitude_star, $phi_star_per_mag, $alpha, $beta], false);
    }

    /**
     * The bolometric luminosity function per dex per Mpc^3 of a log luminosity in erg/s and a redshift.
     */
    public static function bolometric_lf_per_dex_mpc3(float $log_luminosity_bol_erg_s, float $redshift, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_bolometric_lf_per_dex_mpc3', 'rm_agn_bolometric_lf_per_dex_mpc3_with', $settings, null, [$log_luminosity_bol_erg_s, $redshift], false);
    }

    /**
     * The X-ray luminosity function per dex per Mpc^3 of a log 2-10 keV luminosity in erg/s and a redshift.
     */
    public static function xray_lf_per_dex_mpc3(float $log_luminosity_2_10_kev_erg_s, float $redshift, ?Settings $settings = null): float
    {
        return Native::plain('rm_agn_xray_lf_per_dex_mpc3', 'rm_agn_xray_lf_per_dex_mpc3_with', $settings, null, [$log_luminosity_2_10_kev_erg_s, $redshift], false);
    }

    /**
     * 1 when the four IRAC flux densities pass the AGN selection, else 0.
     */
    public static function irac_agn_selected(float $flux_density_ch1, float $flux_density_ch2, float $flux_density_ch3, float $flux_density_ch4, ?Settings $settings = null): bool
    {
        return Native::plain('rm_agn_irac_agn_selected', 'rm_agn_irac_agn_selected_with', $settings, null, [$flux_density_ch1, $flux_density_ch2, $flux_density_ch3, $flux_density_ch4], true) !== 0;
    }

    /**
     * The 'u' form of 'bolometric_luminosity_constant_erg_s' (bolometric), with the standard deviation and the warning. The first argument is a calibration set, by key.
     */
    public static function bolometric_luminosity_constant_erg_s_u(string $set_key, Measured $luminosity_erg_s): Uncertain
    {
        return Native::uncertain('rm_agn_bolometric_luminosity_constant_erg_s_u', null, $set_key, [$luminosity_erg_s]);
    }

    /**
     * The 'propagate' form of 'bolometric_luminosity_constant_erg_s' (bolometric), with the gradient; the correlation matrix is row by row, null for none. The first argument is a calibration set, by key.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function bolometric_luminosity_constant_erg_s_propagate(string $set_key, Measured $luminosity_erg_s, ?array $correlation = null): Uncertain
    {
        return Native::propagate('rm_agn_bolometric_luminosity_constant_erg_s_propagate', null, $set_key, [$luminosity_erg_s], $correlation);
    }

    /**
     * The 'budget' form of 'bolometric_luminosity_constant_erg_s' (bolometric), with the three parts of the uncertainty. The first argument is a calibration set, by key.
     */
    public static function bolometric_luminosity_constant_erg_s_budget(string $set_key, Measured $luminosity_erg_s): Budget
    {
        return Native::budget('rm_agn_bolometric_luminosity_constant_erg_s_budget', null, $set_key, [$luminosity_erg_s]);
    }

    /**
     * The 'u' form of 'bolometric_luminosity_power_law_erg_s' (bolometric), with the standard deviation and the warning. The first argument is a calibration set, by key.
     */
    public static function bolometric_luminosity_power_law_erg_s_u(string $set_key, Measured $luminosity_erg_s): Uncertain
    {
        return Native::uncertain('rm_agn_bolometric_luminosity_power_law_erg_s_u', null, $set_key, [$luminosity_erg_s]);
    }

    /**
     * The 'propagate' form of 'bolometric_luminosity_power_law_erg_s' (bolometric), with the gradient; the correlation matrix is row by row, null for none. The first argument is a calibration set, by key.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function bolometric_luminosity_power_law_erg_s_propagate(string $set_key, Measured $luminosity_erg_s, ?array $correlation = null): Uncertain
    {
        return Native::propagate('rm_agn_bolometric_luminosity_power_law_erg_s_propagate', null, $set_key, [$luminosity_erg_s], $correlation);
    }

    /**
     * The 'u' form of 'xray_bolometric_correction' (bolometric), with the standard deviation and the warning.
     */
    public static function xray_bolometric_correction_u(Measured $luminosity_bol_erg_s, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_xray_bolometric_correction_u', $settings ?? Settings::defaults(), null, [$luminosity_bol_erg_s]);
    }

    /**
     * The 'propagate' form of 'xray_bolometric_correction' (bolometric), with the gradient; the correlation matrix is row by row, null for none.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function xray_bolometric_correction_propagate(Measured $luminosity_bol_erg_s, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_xray_bolometric_correction_propagate', $settings ?? Settings::defaults(), null, [$luminosity_bol_erg_s], $correlation);
    }

    /**
     * The 'budget' form of 'xray_bolometric_correction' (bolometric), with the three parts of the uncertainty.
     */
    public static function xray_bolometric_correction_budget(Measured $luminosity_bol_erg_s, ?Settings $settings = null): Budget
    {
        return Native::budget('rm_agn_xray_bolometric_correction_budget', $settings ?? Settings::defaults(), null, [$luminosity_bol_erg_s]);
    }

    /**
     * The 'u' form of 'bolometric_luminosity_xray_erg_s' (bolometric), with the standard deviation and the warning.
     */
    public static function bolometric_luminosity_xray_erg_s_u(Measured $luminosity_2_10_kev_erg_s, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_bolometric_luminosity_xray_erg_s_u', $settings ?? Settings::defaults(), null, [$luminosity_2_10_kev_erg_s]);
    }

    /**
     * The 'propagate' form of 'bolometric_luminosity_xray_erg_s' (bolometric), with the gradient; the correlation matrix is row by row, null for none.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function bolometric_luminosity_xray_erg_s_propagate(Measured $luminosity_2_10_kev_erg_s, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_bolometric_luminosity_xray_erg_s_propagate', $settings ?? Settings::defaults(), null, [$luminosity_2_10_kev_erg_s], $correlation);
    }

    /**
     * The 'budget' form of 'bolometric_luminosity_xray_erg_s' (bolometric), with the three parts of the uncertainty.
     */
    public static function bolometric_luminosity_xray_erg_s_budget(Measured $luminosity_2_10_kev_erg_s, ?Settings $settings = null): Budget
    {
        return Native::budget('rm_agn_bolometric_luminosity_xray_erg_s_budget', $settings ?? Settings::defaults(), null, [$luminosity_2_10_kev_erg_s]);
    }

    /**
     * The 'u' form of 'alpha_ox' (bolometric), with the standard deviation and the warning.
     */
    public static function alpha_ox_u(Measured $luminosity_2500_erg_s_hz, Measured $luminosity_2_kev_erg_s_hz, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_alpha_ox_u', $settings ?? Settings::defaults(), null, [$luminosity_2500_erg_s_hz, $luminosity_2_kev_erg_s_hz]);
    }

    /**
     * The 'propagate' form of 'alpha_ox' (bolometric), with the gradient; the correlation matrix is row by row, null for none.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function alpha_ox_propagate(Measured $luminosity_2500_erg_s_hz, Measured $luminosity_2_kev_erg_s_hz, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_alpha_ox_propagate', $settings ?? Settings::defaults(), null, [$luminosity_2500_erg_s_hz, $luminosity_2_kev_erg_s_hz], $correlation);
    }

    /**
     * The 'u' form of 'bolometric_luminosity_continuum_erg_s' (bolometric), with the standard deviation and the warning. Enums: 'band' is 'RM_AGN_BAND_*'.
     */
    public static function bolometric_luminosity_continuum_erg_s_u(Band $band, Measured $luminosity_erg_s, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_bolometric_luminosity_continuum_erg_s_u', $settings ?? Settings::defaults(), null, [$band->value, $luminosity_erg_s]);
    }

    /**
     * The 'propagate' form of 'bolometric_luminosity_continuum_erg_s' (bolometric), with the gradient; the correlation matrix is row by row, null for none. Enums: 'band' is 'RM_AGN_BAND_*'.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function bolometric_luminosity_continuum_erg_s_propagate(Band $band, Measured $luminosity_erg_s, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_bolometric_luminosity_continuum_erg_s_propagate', $settings ?? Settings::defaults(), null, [$band->value, $luminosity_erg_s], $correlation);
    }

    /**
     * The 'u' form of 'log_luminosity_2_kev_erg_s_hz' (bolometric), with the standard deviation and the warning.
     */
    public static function log_luminosity_2_kev_erg_s_hz_u(Measured $x, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_log_luminosity_2_kev_erg_s_hz_u', $settings ?? Settings::defaults(), null, [$x]);
    }

    /**
     * The 'propagate' form of 'log_luminosity_2_kev_erg_s_hz' (bolometric), with the gradient; the correlation matrix is row by row, null for none.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function log_luminosity_2_kev_erg_s_hz_propagate(Measured $x, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_log_luminosity_2_kev_erg_s_hz_propagate', $settings ?? Settings::defaults(), null, [$x], $correlation);
    }

    /**
     * The 'budget' form of 'log_luminosity_2_kev_erg_s_hz' (bolometric), with the three parts of the uncertainty.
     */
    public static function log_luminosity_2_kev_erg_s_hz_budget(Measured $x, ?Settings $settings = null): Budget
    {
        return Native::budget('rm_agn_log_luminosity_2_kev_erg_s_hz_budget', $settings ?? Settings::defaults(), null, [$x]);
    }

    /**
     * The 'u' form of 'alpha_ox_expected' (bolometric), with the standard deviation and the warning.
     */
    public static function alpha_ox_expected_u(Measured $x, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_alpha_ox_expected_u', $settings ?? Settings::defaults(), null, [$x]);
    }

    /**
     * The 'propagate' form of 'alpha_ox_expected' (bolometric), with the gradient; the correlation matrix is row by row, null for none.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function alpha_ox_expected_propagate(Measured $x, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_alpha_ox_expected_propagate', $settings ?? Settings::defaults(), null, [$x], $correlation);
    }

    /**
     * The 'u' form of 'demarcation_log_ratio' (diagnostics), with the standard deviation and the warning. The first argument is a demarcation curve, by key.
     */
    public static function demarcation_log_ratio_u(string $set_key, Measured $log_x): Uncertain
    {
        return Native::uncertain('rm_agn_demarcation_log_ratio_u', null, $set_key, [$log_x]);
    }

    /**
     * The 'propagate' form of 'demarcation_log_ratio' (diagnostics), with the gradient; the correlation matrix is row by row, null for none. The first argument is a demarcation curve, by key.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function demarcation_log_ratio_propagate(string $set_key, Measured $log_x, ?array $correlation = null): Uncertain
    {
        return Native::propagate('rm_agn_demarcation_log_ratio_propagate', null, $set_key, [$log_x], $correlation);
    }

    /**
     * The 'u' form of 'demarcation_excess_dex' (diagnostics), with the standard deviation and the warning. The first argument is a demarcation curve, by key.
     */
    public static function demarcation_excess_dex_u(string $set_key, Measured $log_x, Measured $log_y): Uncertain
    {
        return Native::uncertain('rm_agn_demarcation_excess_dex_u', null, $set_key, [$log_x, $log_y]);
    }

    /**
     * The 'propagate' form of 'demarcation_excess_dex' (diagnostics), with the gradient; the correlation matrix is row by row, null for none. The first argument is a demarcation curve, by key.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function demarcation_excess_dex_propagate(string $set_key, Measured $log_x, Measured $log_y, ?array $correlation = null): Uncertain
    {
        return Native::propagate('rm_agn_demarcation_excess_dex_propagate', null, $set_key, [$log_x, $log_y], $correlation);
    }

    /**
     * The 'u' form of 'electron_density_cm3' (diagnostics), with the standard deviation and the warning. Enums: 'doublet' is 'RM_AGN_DOUBLET_*'.
     */
    public static function electron_density_cm3_u(Doublet $doublet, Measured $ratio, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_electron_density_cm3_u', $settings ?? Settings::defaults(), null, [$doublet->value, $ratio]);
    }

    /**
     * The 'propagate' form of 'electron_density_cm3' (diagnostics), with the gradient; the correlation matrix is row by row, null for none. Enums: 'doublet' is 'RM_AGN_DOUBLET_*'.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function electron_density_cm3_propagate(Doublet $doublet, Measured $ratio, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_electron_density_cm3_propagate', $settings ?? Settings::defaults(), null, [$doublet->value, $ratio], $correlation);
    }

    /**
     * The 'u' form of 'electron_temperature_oiii_k' (diagnostics), with the standard deviation and the warning.
     */
    public static function electron_temperature_oiii_k_u(Measured $ratio, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_electron_temperature_oiii_k_u', $settings ?? Settings::defaults(), null, [$ratio]);
    }

    /**
     * The 'propagate' form of 'electron_temperature_oiii_k' (diagnostics), with the gradient; the correlation matrix is row by row, null for none.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function electron_temperature_oiii_k_propagate(Measured $ratio, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_electron_temperature_oiii_k_propagate', $settings ?? Settings::defaults(), null, [$ratio], $correlation);
    }

    /**
     * The 'u' form of 'eddington_luminosity_erg_s' (eddington), with the standard deviation and the warning.
     *
     * Result unit: erg/s.
     */
    public static function eddington_luminosity_erg_s_u(Measured $mass_msun, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_eddington_luminosity_erg_s_u', $settings ?? Settings::defaults(), null, [$mass_msun]);
    }

    /**
     * The 'propagate' form of 'eddington_luminosity_erg_s' (eddington), with the gradient; the correlation matrix is row by row, null for none.
     *
     * Result unit: erg/s.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function eddington_luminosity_erg_s_propagate(Measured $mass_msun, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_eddington_luminosity_erg_s_propagate', $settings ?? Settings::defaults(), null, [$mass_msun], $correlation);
    }

    /**
     * The 'u' form of 'eddington_luminosity_opacity_erg_s' (eddington), with the standard deviation and the warning.
     *
     * Result unit: erg/s.
     */
    public static function eddington_luminosity_opacity_erg_s_u(Measured $mass_msun, Measured $opacity_cm2_g, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_eddington_luminosity_opacity_erg_s_u', $settings ?? Settings::defaults(), null, [$mass_msun, $opacity_cm2_g]);
    }

    /**
     * The 'propagate' form of 'eddington_luminosity_opacity_erg_s' (eddington), with the gradient; the correlation matrix is row by row, null for none.
     *
     * Result unit: erg/s.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function eddington_luminosity_opacity_erg_s_propagate(Measured $mass_msun, Measured $opacity_cm2_g, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_eddington_luminosity_opacity_erg_s_propagate', $settings ?? Settings::defaults(), null, [$mass_msun, $opacity_cm2_g], $correlation);
    }

    /**
     * The 'u' form of 'electron_scattering_opacity_cm2_g' (eddington), with the standard deviation and the warning.
     *
     * Result unit: cm^2/g.
     */
    public static function electron_scattering_opacity_cm2_g_u(Measured $hydrogen_mass_fraction, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_electron_scattering_opacity_cm2_g_u', $settings ?? Settings::defaults(), null, [$hydrogen_mass_fraction]);
    }

    /**
     * The 'propagate' form of 'electron_scattering_opacity_cm2_g' (eddington), with the gradient; the correlation matrix is row by row, null for none.
     *
     * Result unit: cm^2/g.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function electron_scattering_opacity_cm2_g_propagate(Measured $hydrogen_mass_fraction, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_electron_scattering_opacity_cm2_g_propagate', $settings ?? Settings::defaults(), null, [$hydrogen_mass_fraction], $correlation);
    }

    /**
     * The 'u' form of 'eddington_ratio' (eddington), with the standard deviation and the warning.
     *
     * Result unit: 1.
     */
    public static function eddington_ratio_u(Measured $luminosity_bol_erg_s, Measured $mass_msun, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_eddington_ratio_u', $settings ?? Settings::defaults(), null, [$luminosity_bol_erg_s, $mass_msun]);
    }

    /**
     * The 'propagate' form of 'eddington_ratio' (eddington), with the gradient; the correlation matrix is row by row, null for none.
     *
     * Result unit: 1.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function eddington_ratio_propagate(Measured $luminosity_bol_erg_s, Measured $mass_msun, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_eddington_ratio_propagate', $settings ?? Settings::defaults(), null, [$luminosity_bol_erg_s, $mass_msun], $correlation);
    }

    /**
     * The 'u' form of 'accretion_rate_msun_yr' (eddington), with the standard deviation and the warning.
     *
     * Result unit: Msun/yr.
     */
    public static function accretion_rate_msun_yr_u(Measured $luminosity_bol_erg_s, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_accretion_rate_msun_yr_u', $settings ?? Settings::defaults(), null, [$luminosity_bol_erg_s]);
    }

    /**
     * The 'propagate' form of 'accretion_rate_msun_yr' (eddington), with the gradient; the correlation matrix is row by row, null for none.
     *
     * Result unit: Msun/yr.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function accretion_rate_msun_yr_propagate(Measured $luminosity_bol_erg_s, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_accretion_rate_msun_yr_propagate', $settings ?? Settings::defaults(), null, [$luminosity_bol_erg_s], $correlation);
    }

    /**
     * The 'u' form of 'eddington_accretion_rate_msun_yr' (eddington), with the standard deviation and the warning.
     *
     * Result unit: Msun/yr.
     */
    public static function eddington_accretion_rate_msun_yr_u(Measured $mass_msun, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_eddington_accretion_rate_msun_yr_u', $settings ?? Settings::defaults(), null, [$mass_msun]);
    }

    /**
     * The 'propagate' form of 'eddington_accretion_rate_msun_yr' (eddington), with the gradient; the correlation matrix is row by row, null for none.
     *
     * Result unit: Msun/yr.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function eddington_accretion_rate_msun_yr_propagate(Measured $mass_msun, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_eddington_accretion_rate_msun_yr_propagate', $settings ?? Settings::defaults(), null, [$mass_msun], $correlation);
    }

    /**
     * The 'u' form of 'salpeter_time_yr' (eddington), with the standard deviation and the warning.
     *
     * Result unit: yr.
     */
    public static function salpeter_time_yr_u(Measured $eddington_ratio, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_salpeter_time_yr_u', $settings ?? Settings::defaults(), null, [$eddington_ratio]);
    }

    /**
     * The 'propagate' form of 'salpeter_time_yr' (eddington), with the gradient; the correlation matrix is row by row, null for none.
     *
     * Result unit: yr.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function salpeter_time_yr_propagate(Measured $eddington_ratio, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_salpeter_time_yr_propagate', $settings ?? Settings::defaults(), null, [$eddington_ratio], $correlation);
    }

    /**
     * The 'u' form of 'mass_after_growth_msun' (eddington), with the standard deviation and the warning.
     *
     * Result unit: Msun.
     */
    public static function mass_after_growth_msun_u(Measured $mass_msun, Measured $eddington_ratio, Measured $time_yr, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_mass_after_growth_msun_u', $settings ?? Settings::defaults(), null, [$mass_msun, $eddington_ratio, $time_yr]);
    }

    /**
     * The 'propagate' form of 'mass_after_growth_msun' (eddington), with the gradient; the correlation matrix is row by row, null for none.
     *
     * Result unit: Msun.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function mass_after_growth_msun_propagate(Measured $mass_msun, Measured $eddington_ratio, Measured $time_yr, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_mass_after_growth_msun_propagate', $settings ?? Settings::defaults(), null, [$mass_msun, $eddington_ratio, $time_yr], $correlation);
    }

    /**
     * The 'u' form of 'accretion_rate_thin_disc_msun_yr' (eddington), with the standard deviation and the warning.
     *
     * Result unit: Msun/yr.
     */
    public static function accretion_rate_thin_disc_msun_yr_u(Measured $luminosity_opt_erg_s, Measured $mass_msun, Measured $cos_inclination, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_accretion_rate_thin_disc_msun_yr_u', $settings ?? Settings::defaults(), null, [$luminosity_opt_erg_s, $mass_msun, $cos_inclination]);
    }

    /**
     * The 'propagate' form of 'accretion_rate_thin_disc_msun_yr' (eddington), with the gradient; the correlation matrix is row by row, null for none.
     *
     * Result unit: Msun/yr.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function accretion_rate_thin_disc_msun_yr_propagate(Measured $luminosity_opt_erg_s, Measured $mass_msun, Measured $cos_inclination, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_accretion_rate_thin_disc_msun_yr_propagate', $settings ?? Settings::defaults(), null, [$luminosity_opt_erg_s, $mass_msun, $cos_inclination], $correlation);
    }

    /**
     * The 'budget' form of 'accretion_rate_thin_disc_msun_yr' (eddington), with the three parts of the uncertainty.
     *
     * Result unit: Msun/yr.
     */
    public static function accretion_rate_thin_disc_msun_yr_budget(Measured $luminosity_opt_erg_s, Measured $mass_msun, Measured $cos_inclination, ?Settings $settings = null): Budget
    {
        return Native::budget('rm_agn_accretion_rate_thin_disc_msun_yr_budget', $settings ?? Settings::defaults(), null, [$luminosity_opt_erg_s, $mass_msun, $cos_inclination]);
    }

    /**
     * The 'u' form of 'dimensionless_accretion_rate_thin_disc' (eddington), with the standard deviation and the warning.
     */
    public static function dimensionless_accretion_rate_thin_disc_u(Measured $luminosity_5100_erg_s, Measured $mass_msun, Measured $cos_inclination, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_dimensionless_accretion_rate_thin_disc_u', $settings ?? Settings::defaults(), null, [$luminosity_5100_erg_s, $mass_msun, $cos_inclination]);
    }

    /**
     * The 'propagate' form of 'dimensionless_accretion_rate_thin_disc' (eddington), with the gradient; the correlation matrix is row by row, null for none.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function dimensionless_accretion_rate_thin_disc_propagate(Measured $luminosity_5100_erg_s, Measured $mass_msun, Measured $cos_inclination, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_dimensionless_accretion_rate_thin_disc_propagate', $settings ?? Settings::defaults(), null, [$luminosity_5100_erg_s, $mass_msun, $cos_inclination], $correlation);
    }

    /**
     * The 'budget' form of 'dimensionless_accretion_rate_thin_disc' (eddington), with the three parts of the uncertainty.
     */
    public static function dimensionless_accretion_rate_thin_disc_budget(Measured $luminosity_5100_erg_s, Measured $mass_msun, Measured $cos_inclination, ?Settings $settings = null): Budget
    {
        return Native::budget('rm_agn_dimensionless_accretion_rate_thin_disc_budget', $settings ?? Settings::defaults(), null, [$luminosity_5100_erg_s, $mass_msun, $cos_inclination]);
    }

    /**
     * The 'u' form of 'double_power_law_per_dex' (lf), with the standard deviation and the warning.
     */
    public static function double_power_law_per_dex_u(Measured $log_luminosity, Measured $log_luminosity_star, Measured $phi_star, Measured $gamma_1, Measured $gamma_2): Uncertain
    {
        return Native::uncertain('rm_agn_double_power_law_per_dex_u', null, null, [$log_luminosity, $log_luminosity_star, $phi_star, $gamma_1, $gamma_2]);
    }

    /**
     * The 'propagate' form of 'double_power_law_per_dex' (lf), with the gradient; the correlation matrix is row by row, null for none.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function double_power_law_per_dex_propagate(Measured $log_luminosity, Measured $log_luminosity_star, Measured $phi_star, Measured $gamma_1, Measured $gamma_2, ?array $correlation = null): Uncertain
    {
        return Native::propagate('rm_agn_double_power_law_per_dex_propagate', null, null, [$log_luminosity, $log_luminosity_star, $phi_star, $gamma_1, $gamma_2], $correlation);
    }

    /**
     * The 'u' form of 'double_power_law_per_mag' (lf), with the standard deviation and the warning.
     */
    public static function double_power_law_per_mag_u(Measured $absolute_magnitude, Measured $magnitude_star, Measured $phi_star_per_mag, Measured $alpha, Measured $beta): Uncertain
    {
        return Native::uncertain('rm_agn_double_power_law_per_mag_u', null, null, [$absolute_magnitude, $magnitude_star, $phi_star_per_mag, $alpha, $beta]);
    }

    /**
     * The 'propagate' form of 'double_power_law_per_mag' (lf), with the gradient; the correlation matrix is row by row, null for none.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function double_power_law_per_mag_propagate(Measured $absolute_magnitude, Measured $magnitude_star, Measured $phi_star_per_mag, Measured $alpha, Measured $beta, ?array $correlation = null): Uncertain
    {
        return Native::propagate('rm_agn_double_power_law_per_mag_propagate', null, null, [$absolute_magnitude, $magnitude_star, $phi_star_per_mag, $alpha, $beta], $correlation);
    }

    /**
     * The 'u' form of 'bolometric_lf_per_dex_mpc3' (lf), with the standard deviation and the warning.
     */
    public static function bolometric_lf_per_dex_mpc3_u(Measured $log_luminosity_bol_erg_s, Measured $redshift, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_bolometric_lf_per_dex_mpc3_u', $settings ?? Settings::defaults(), null, [$log_luminosity_bol_erg_s, $redshift]);
    }

    /**
     * The 'propagate' form of 'bolometric_lf_per_dex_mpc3' (lf), with the gradient; the correlation matrix is row by row, null for none.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function bolometric_lf_per_dex_mpc3_propagate(Measured $log_luminosity_bol_erg_s, Measured $redshift, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_bolometric_lf_per_dex_mpc3_propagate', $settings ?? Settings::defaults(), null, [$log_luminosity_bol_erg_s, $redshift], $correlation);
    }

    /**
     * The 'u' form of 'xray_lf_per_dex_mpc3' (lf), with the standard deviation and the warning.
     */
    public static function xray_lf_per_dex_mpc3_u(Measured $log_luminosity_2_10_kev_erg_s, Measured $redshift, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_xray_lf_per_dex_mpc3_u', $settings ?? Settings::defaults(), null, [$log_luminosity_2_10_kev_erg_s, $redshift]);
    }

    /**
     * The 'propagate' form of 'xray_lf_per_dex_mpc3' (lf), with the gradient; the correlation matrix is row by row, null for none.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function xray_lf_per_dex_mpc3_propagate(Measured $log_luminosity_2_10_kev_erg_s, Measured $redshift, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_xray_lf_per_dex_mpc3_propagate', $settings ?? Settings::defaults(), null, [$log_luminosity_2_10_kev_erg_s, $redshift], $correlation);
    }

    /**
     * The 'u' form of 'outflow_max_velocity_km_s' (outflow), with the standard deviation and the warning.
     *
     * Result unit: km/s.
     */
    public static function outflow_max_velocity_km_s_u(Measured $velocity_shift_km_s, Measured $sigma_km_s, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_outflow_max_velocity_km_s_u', $settings ?? Settings::defaults(), null, [$velocity_shift_km_s, $sigma_km_s]);
    }

    /**
     * The 'propagate' form of 'outflow_max_velocity_km_s' (outflow), with the gradient; the correlation matrix is row by row, null for none.
     *
     * Result unit: km/s.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function outflow_max_velocity_km_s_propagate(Measured $velocity_shift_km_s, Measured $sigma_km_s, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_outflow_max_velocity_km_s_propagate', $settings ?? Settings::defaults(), null, [$velocity_shift_km_s, $sigma_km_s], $correlation);
    }

    /**
     * The 'u' form of 'ionised_gas_mass_balmer_msun' (outflow), with the standard deviation and the warning. Enums: 'line' is 'RM_AGN_GAS_LINE_*'.
     *
     * Result unit: Msun.
     */
    public static function ionised_gas_mass_balmer_msun_u(Line $line, Measured $luminosity_erg_s, Measured $density_cm3, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_ionised_gas_mass_balmer_msun_u', $settings ?? Settings::defaults(), null, [$line->value, $luminosity_erg_s, $density_cm3]);
    }

    /**
     * The 'propagate' form of 'ionised_gas_mass_balmer_msun' (outflow), with the gradient; the correlation matrix is row by row, null for none. Enums: 'line' is 'RM_AGN_GAS_LINE_*'.
     *
     * Result unit: Msun.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function ionised_gas_mass_balmer_msun_propagate(Line $line, Measured $luminosity_erg_s, Measured $density_cm3, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_ionised_gas_mass_balmer_msun_propagate', $settings ?? Settings::defaults(), null, [$line->value, $luminosity_erg_s, $density_cm3], $correlation);
    }

    /**
     * The 'u' form of 'ionised_gas_mass_oiii_msun' (outflow), with the standard deviation and the warning.
     *
     * Result unit: Msun.
     */
    public static function ionised_gas_mass_oiii_msun_u(Measured $luminosity_erg_s, Measured $density_cm3, Measured $log_oxygen_to_solar, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_ionised_gas_mass_oiii_msun_u', $settings ?? Settings::defaults(), null, [$luminosity_erg_s, $density_cm3, $log_oxygen_to_solar]);
    }

    /**
     * The 'propagate' form of 'ionised_gas_mass_oiii_msun' (outflow), with the gradient; the correlation matrix is row by row, null for none.
     *
     * Result unit: Msun.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function ionised_gas_mass_oiii_msun_propagate(Measured $luminosity_erg_s, Measured $density_cm3, Measured $log_oxygen_to_solar, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_ionised_gas_mass_oiii_msun_propagate', $settings ?? Settings::defaults(), null, [$luminosity_erg_s, $density_cm3, $log_oxygen_to_solar], $correlation);
    }

    /**
     * The 'u' form of 'mass_outflow_rate_msun_yr' (outflow), with the standard deviation and the warning.
     *
     * Result unit: Msun/yr.
     */
    public static function mass_outflow_rate_msun_yr_u(Measured $mass_msun, Measured $velocity_km_s, Measured $radius_kpc, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_mass_outflow_rate_msun_yr_u', $settings ?? Settings::defaults(), null, [$mass_msun, $velocity_km_s, $radius_kpc]);
    }

    /**
     * The 'propagate' form of 'mass_outflow_rate_msun_yr' (outflow), with the gradient; the correlation matrix is row by row, null for none.
     *
     * Result unit: Msun/yr.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function mass_outflow_rate_msun_yr_propagate(Measured $mass_msun, Measured $velocity_km_s, Measured $radius_kpc, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_mass_outflow_rate_msun_yr_propagate', $settings ?? Settings::defaults(), null, [$mass_msun, $velocity_km_s, $radius_kpc], $correlation);
    }

    /**
     * The 'u' form of 'outflow_kinetic_power_erg_s' (outflow), with the standard deviation and the warning.
     *
     * Result unit: erg/s.
     */
    public static function outflow_kinetic_power_erg_s_u(Measured $mass_rate_msun_yr, Measured $velocity_km_s, Measured $sigma_km_s, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_outflow_kinetic_power_erg_s_u', $settings ?? Settings::defaults(), null, [$mass_rate_msun_yr, $velocity_km_s, $sigma_km_s]);
    }

    /**
     * The 'propagate' form of 'outflow_kinetic_power_erg_s' (outflow), with the gradient; the correlation matrix is row by row, null for none.
     *
     * Result unit: erg/s.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function outflow_kinetic_power_erg_s_propagate(Measured $mass_rate_msun_yr, Measured $velocity_km_s, Measured $sigma_km_s, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_outflow_kinetic_power_erg_s_propagate', $settings ?? Settings::defaults(), null, [$mass_rate_msun_yr, $velocity_km_s, $sigma_km_s], $correlation);
    }

    /**
     * The 'u' form of 'outflow_momentum_rate_dyn' (outflow), with the standard deviation and the warning.
     *
     * Result unit: dyn.
     */
    public static function outflow_momentum_rate_dyn_u(Measured $mass_rate_msun_yr, Measured $velocity_km_s, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_outflow_momentum_rate_dyn_u', $settings ?? Settings::defaults(), null, [$mass_rate_msun_yr, $velocity_km_s]);
    }

    /**
     * The 'propagate' form of 'outflow_momentum_rate_dyn' (outflow), with the gradient; the correlation matrix is row by row, null for none.
     *
     * Result unit: dyn.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function outflow_momentum_rate_dyn_propagate(Measured $mass_rate_msun_yr, Measured $velocity_km_s, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_outflow_momentum_rate_dyn_propagate', $settings ?? Settings::defaults(), null, [$mass_rate_msun_yr, $velocity_km_s], $correlation);
    }

    /**
     * The 'u' form of 'radio_luminosity_w_hz' (radio), with the standard deviation and the warning.
     */
    public static function radio_luminosity_w_hz_u(Measured $flux_density_jy, Measured $luminosity_distance_mpc, Measured $redshift, Measured $spectral_index, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_radio_luminosity_w_hz_u', $settings ?? Settings::defaults(), null, [$flux_density_jy, $luminosity_distance_mpc, $redshift, $spectral_index]);
    }

    /**
     * The 'propagate' form of 'radio_luminosity_w_hz' (radio), with the gradient; the correlation matrix is row by row, null for none.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function radio_luminosity_w_hz_propagate(Measured $flux_density_jy, Measured $luminosity_distance_mpc, Measured $redshift, Measured $spectral_index, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_radio_luminosity_w_hz_propagate', $settings ?? Settings::defaults(), null, [$flux_density_jy, $luminosity_distance_mpc, $redshift, $spectral_index], $correlation);
    }

    /**
     * The 'u' form of 'radio_loudness' (radio), with the standard deviation and the warning.
     */
    public static function radio_loudness_u(Measured $flux_density_radio_jy, Measured $frequency_ghz, Measured $redshift, Measured $spectral_index, Measured $flux_density_2500_jy, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_radio_loudness_u', $settings ?? Settings::defaults(), null, [$flux_density_radio_jy, $frequency_ghz, $redshift, $spectral_index, $flux_density_2500_jy]);
    }

    /**
     * The 'propagate' form of 'radio_loudness' (radio), with the gradient; the correlation matrix is row by row, null for none.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function radio_loudness_propagate(Measured $flux_density_radio_jy, Measured $frequency_ghz, Measured $redshift, Measured $spectral_index, Measured $flux_density_2500_jy, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_radio_loudness_propagate', $settings ?? Settings::defaults(), null, [$flux_density_radio_jy, $frequency_ghz, $redshift, $spectral_index, $flux_density_2500_jy], $correlation);
    }

    /**
     * The 'u' form of 'log_radio_core_luminosity_erg_s' (radio), with the standard deviation and the warning.
     */
    public static function log_radio_core_luminosity_erg_s_u(Measured $log_luminosity_2_10_kev_erg_s, Measured $log_mass_msun, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_log_radio_core_luminosity_erg_s_u', $settings ?? Settings::defaults(), null, [$log_luminosity_2_10_kev_erg_s, $log_mass_msun]);
    }

    /**
     * The 'propagate' form of 'log_radio_core_luminosity_erg_s' (radio), with the gradient; the correlation matrix is row by row, null for none.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function log_radio_core_luminosity_erg_s_propagate(Measured $log_luminosity_2_10_kev_erg_s, Measured $log_mass_msun, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_log_radio_core_luminosity_erg_s_propagate', $settings ?? Settings::defaults(), null, [$log_luminosity_2_10_kev_erg_s, $log_mass_msun], $correlation);
    }

    /**
     * The 'budget' form of 'log_radio_core_luminosity_erg_s' (radio), with the three parts of the uncertainty.
     */
    public static function log_radio_core_luminosity_erg_s_budget(Measured $log_luminosity_2_10_kev_erg_s, Measured $log_mass_msun, ?Settings $settings = null): Budget
    {
        return Native::budget('rm_agn_log_radio_core_luminosity_erg_s_budget', $settings ?? Settings::defaults(), null, [$log_luminosity_2_10_kev_erg_s, $log_mass_msun]);
    }

    /**
     * The 'u' form of 'log_mass_msun_from_fundamental_plane' (radio), with the standard deviation and the warning.
     */
    public static function log_mass_msun_from_fundamental_plane_u(Measured $log_radio_core_luminosity_erg_s, Measured $log_luminosity_2_10_kev_erg_s, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_log_mass_msun_from_fundamental_plane_u', $settings ?? Settings::defaults(), null, [$log_radio_core_luminosity_erg_s, $log_luminosity_2_10_kev_erg_s]);
    }

    /**
     * The 'propagate' form of 'log_mass_msun_from_fundamental_plane' (radio), with the gradient; the correlation matrix is row by row, null for none.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function log_mass_msun_from_fundamental_plane_propagate(Measured $log_radio_core_luminosity_erg_s, Measured $log_luminosity_2_10_kev_erg_s, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_log_mass_msun_from_fundamental_plane_propagate', $settings ?? Settings::defaults(), null, [$log_radio_core_luminosity_erg_s, $log_luminosity_2_10_kev_erg_s], $correlation);
    }

    /**
     * The 'budget' form of 'log_mass_msun_from_fundamental_plane' (radio), with the three parts of the uncertainty.
     */
    public static function log_mass_msun_from_fundamental_plane_budget(Measured $log_radio_core_luminosity_erg_s, Measured $log_luminosity_2_10_kev_erg_s, ?Settings $settings = null): Budget
    {
        return Native::budget('rm_agn_log_mass_msun_from_fundamental_plane_budget', $settings ?? Settings::defaults(), null, [$log_radio_core_luminosity_erg_s, $log_luminosity_2_10_kev_erg_s]);
    }

    /**
     * The 'u' form of 'log_cavity_power_erg_s' (radio), with the standard deviation and the warning. The first argument is a calibration set, by key.
     */
    public static function log_cavity_power_erg_s_u(string $set_key, Measured $log_radio_luminosity_erg_s): Uncertain
    {
        return Native::uncertain('rm_agn_log_cavity_power_erg_s_u', null, $set_key, [$log_radio_luminosity_erg_s]);
    }

    /**
     * The 'propagate' form of 'log_cavity_power_erg_s' (radio), with the gradient; the correlation matrix is row by row, null for none. The first argument is a calibration set, by key.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function log_cavity_power_erg_s_propagate(string $set_key, Measured $log_radio_luminosity_erg_s, ?array $correlation = null): Uncertain
    {
        return Native::propagate('rm_agn_log_cavity_power_erg_s_propagate', null, $set_key, [$log_radio_luminosity_erg_s], $correlation);
    }

    /**
     * The 'budget' form of 'log_cavity_power_erg_s' (radio), with the three parts of the uncertainty. The first argument is a calibration set, by key.
     */
    public static function log_cavity_power_erg_s_budget(string $set_key, Measured $log_radio_luminosity_erg_s): Budget
    {
        return Native::budget('rm_agn_log_cavity_power_erg_s_budget', null, $set_key, [$log_radio_luminosity_erg_s]);
    }

    /**
     * The 'u' form of 'host_log_mass_msun' (scaling), with the standard deviation and the warning. The first argument is a calibration set, by key.
     */
    public static function host_log_mass_msun_u(string $set_key, Measured $host_property): Uncertain
    {
        return Native::uncertain('rm_agn_host_log_mass_msun_u', null, $set_key, [$host_property]);
    }

    /**
     * The 'propagate' form of 'host_log_mass_msun' (scaling), with the gradient; the correlation matrix is row by row, null for none. The first argument is a calibration set, by key.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function host_log_mass_msun_propagate(string $set_key, Measured $host_property, ?array $correlation = null): Uncertain
    {
        return Native::propagate('rm_agn_host_log_mass_msun_propagate', null, $set_key, [$host_property], $correlation);
    }

    /**
     * The 'budget' form of 'host_log_mass_msun' (scaling), with the three parts of the uncertainty. The first argument is a calibration set, by key.
     */
    public static function host_log_mass_msun_budget(string $set_key, Measured $host_property): Budget
    {
        return Native::budget('rm_agn_host_log_mass_msun_budget', null, $set_key, [$host_property]);
    }

    /**
     * The 'u' form of 'sphere_of_influence_radius_pc' (scaling), with the standard deviation and the warning.
     */
    public static function sphere_of_influence_radius_pc_u(Measured $mass_msun, Measured $velocity_dispersion_km_s, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_sphere_of_influence_radius_pc_u', $settings ?? Settings::defaults(), null, [$mass_msun, $velocity_dispersion_km_s]);
    }

    /**
     * The 'propagate' form of 'sphere_of_influence_radius_pc' (scaling), with the gradient; the correlation matrix is row by row, null for none.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function sphere_of_influence_radius_pc_propagate(Measured $mass_msun, Measured $velocity_dispersion_km_s, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_sphere_of_influence_radius_pc_propagate', $settings ?? Settings::defaults(), null, [$mass_msun, $velocity_dispersion_km_s], $correlation);
    }

    /**
     * The 'u' form of 'sphere_of_influence_angle_arcsec' (scaling), with the standard deviation and the warning.
     */
    public static function sphere_of_influence_angle_arcsec_u(Measured $mass_msun, Measured $velocity_dispersion_km_s, Measured $distance_mpc, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_sphere_of_influence_angle_arcsec_u', $settings ?? Settings::defaults(), null, [$mass_msun, $velocity_dispersion_km_s, $distance_mpc]);
    }

    /**
     * The 'propagate' form of 'sphere_of_influence_angle_arcsec' (scaling), with the gradient; the correlation matrix is row by row, null for none.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function sphere_of_influence_angle_arcsec_propagate(Measured $mass_msun, Measured $velocity_dispersion_km_s, Measured $distance_mpc, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_sphere_of_influence_angle_arcsec_propagate', $settings ?? Settings::defaults(), null, [$mass_msun, $velocity_dispersion_km_s, $distance_mpc], $correlation);
    }

    /**
     * The 'u' form of 'rest_frame_lag_days' (virial), with the standard deviation and the warning.
     */
    public static function rest_frame_lag_days_u(Measured $lag_observed_days, Measured $redshift): Uncertain
    {
        return Native::uncertain('rm_agn_rest_frame_lag_days_u', null, null, [$lag_observed_days, $redshift]);
    }

    /**
     * The 'propagate' form of 'rest_frame_lag_days' (virial), with the gradient; the correlation matrix is row by row, null for none.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function rest_frame_lag_days_propagate(Measured $lag_observed_days, Measured $redshift, ?array $correlation = null): Uncertain
    {
        return Native::propagate('rm_agn_rest_frame_lag_days_propagate', null, null, [$lag_observed_days, $redshift], $correlation);
    }

    /**
     * The 'u' form of 'virial_product_msun' (virial), with the standard deviation and the warning.
     */
    public static function virial_product_msun_u(Measured $lag_days, Measured $line_width_km_s, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_virial_product_msun_u', $settings ?? Settings::defaults(), null, [$lag_days, $line_width_km_s]);
    }

    /**
     * The 'propagate' form of 'virial_product_msun' (virial), with the gradient; the correlation matrix is row by row, null for none.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function virial_product_msun_propagate(Measured $lag_days, Measured $line_width_km_s, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_virial_product_msun_propagate', $settings ?? Settings::defaults(), null, [$lag_days, $line_width_km_s], $correlation);
    }

    /**
     * The 'u' form of 'reverberation_log_mass_msun' (virial), with the standard deviation and the warning. Enums: 'width_kind' is 'RM_AGN_WIDTH_*'.
     */
    public static function reverberation_log_mass_msun_u(WidthKind $width_kind, Measured $lag_days, Measured $line_width_km_s, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_reverberation_log_mass_msun_u', $settings ?? Settings::defaults(), null, [$width_kind->value, $lag_days, $line_width_km_s]);
    }

    /**
     * The 'propagate' form of 'reverberation_log_mass_msun' (virial), with the gradient; the correlation matrix is row by row, null for none. Enums: 'width_kind' is 'RM_AGN_WIDTH_*'.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function reverberation_log_mass_msun_propagate(WidthKind $width_kind, Measured $lag_days, Measured $line_width_km_s, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_reverberation_log_mass_msun_propagate', $settings ?? Settings::defaults(), null, [$width_kind->value, $lag_days, $line_width_km_s], $correlation);
    }

    /**
     * The 'u' form of 'virial_log_mass_msun' (virial), with the standard deviation and the warning. The first argument is a calibration set, by key.
     */
    public static function virial_log_mass_msun_u(string $set_key, Measured $line_width_km_s, Measured $luminosity_erg_s): Uncertain
    {
        return Native::uncertain('rm_agn_virial_log_mass_msun_u', null, $set_key, [$line_width_km_s, $luminosity_erg_s]);
    }

    /**
     * The 'propagate' form of 'virial_log_mass_msun' (virial), with the gradient; the correlation matrix is row by row, null for none. The first argument is a calibration set, by key.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function virial_log_mass_msun_propagate(string $set_key, Measured $line_width_km_s, Measured $luminosity_erg_s, ?array $correlation = null): Uncertain
    {
        return Native::propagate('rm_agn_virial_log_mass_msun_propagate', null, $set_key, [$line_width_km_s, $luminosity_erg_s], $correlation);
    }

    /**
     * The 'budget' form of 'virial_log_mass_msun' (virial), with the three parts of the uncertainty. The first argument is a calibration set, by key.
     */
    public static function virial_log_mass_msun_budget(string $set_key, Measured $line_width_km_s, Measured $luminosity_erg_s): Budget
    {
        return Native::budget('rm_agn_virial_log_mass_msun_budget', null, $set_key, [$line_width_km_s, $luminosity_erg_s]);
    }

    /**
     * The 'u' form of 'single_epoch_log_mass_msun' (virial), with the standard deviation and the warning. Enums: 'line' is 'RM_AGN_LINE_*'.
     */
    public static function single_epoch_log_mass_msun_u(Line $line, Measured $line_width_km_s, Measured $luminosity_erg_s, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_single_epoch_log_mass_msun_u', $settings ?? Settings::defaults(), null, [$line->value, $line_width_km_s, $luminosity_erg_s]);
    }

    /**
     * The 'propagate' form of 'single_epoch_log_mass_msun' (virial), with the gradient; the correlation matrix is row by row, null for none. Enums: 'line' is 'RM_AGN_LINE_*'.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function single_epoch_log_mass_msun_propagate(Line $line, Measured $line_width_km_s, Measured $luminosity_erg_s, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_single_epoch_log_mass_msun_propagate', $settings ?? Settings::defaults(), null, [$line->value, $line_width_km_s, $luminosity_erg_s], $correlation);
    }

    /**
     * The 'budget' form of 'single_epoch_log_mass_msun' (virial), with the three parts of the uncertainty. Enums: 'line' is 'RM_AGN_LINE_*'.
     */
    public static function single_epoch_log_mass_msun_budget(Line $line, Measured $line_width_km_s, Measured $luminosity_erg_s, ?Settings $settings = null): Budget
    {
        return Native::budget('rm_agn_single_epoch_log_mass_msun_budget', $settings ?? Settings::defaults(), null, [$line->value, $line_width_km_s, $luminosity_erg_s]);
    }

    /**
     * The 'u' form of 'radius_luminosity_log_radius_light_days' (virial), with the standard deviation and the warning. The first argument is a calibration set, by key.
     */
    public static function radius_luminosity_log_radius_light_days_u(string $set_key, Measured $luminosity_erg_s): Uncertain
    {
        return Native::uncertain('rm_agn_radius_luminosity_log_radius_light_days_u', null, $set_key, [$luminosity_erg_s]);
    }

    /**
     * The 'propagate' form of 'radius_luminosity_log_radius_light_days' (virial), with the gradient; the correlation matrix is row by row, null for none. The first argument is a calibration set, by key.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function radius_luminosity_log_radius_light_days_propagate(string $set_key, Measured $luminosity_erg_s, ?array $correlation = null): Uncertain
    {
        return Native::propagate('rm_agn_radius_luminosity_log_radius_light_days_propagate', null, $set_key, [$luminosity_erg_s], $correlation);
    }

    /**
     * The 'budget' form of 'radius_luminosity_log_radius_light_days' (virial), with the three parts of the uncertainty. The first argument is a calibration set, by key.
     */
    public static function radius_luminosity_log_radius_light_days_budget(string $set_key, Measured $luminosity_erg_s): Budget
    {
        return Native::budget('rm_agn_radius_luminosity_log_radius_light_days_budget', null, $set_key, [$luminosity_erg_s]);
    }

    /**
     * The 'u' form of 'hbeta_log_radius_light_days' (virial), with the standard deviation and the warning.
     */
    public static function hbeta_log_radius_light_days_u(Measured $luminosity_5100_erg_s, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_hbeta_log_radius_light_days_u', $settings ?? Settings::defaults(), null, [$luminosity_5100_erg_s]);
    }

    /**
     * The 'propagate' form of 'hbeta_log_radius_light_days' (virial), with the gradient; the correlation matrix is row by row, null for none.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function hbeta_log_radius_light_days_propagate(Measured $luminosity_5100_erg_s, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_hbeta_log_radius_light_days_propagate', $settings ?? Settings::defaults(), null, [$luminosity_5100_erg_s], $correlation);
    }

    /**
     * The 'budget' form of 'hbeta_log_radius_light_days' (virial), with the three parts of the uncertainty.
     */
    public static function hbeta_log_radius_light_days_budget(Measured $luminosity_5100_erg_s, ?Settings $settings = null): Budget
    {
        return Native::budget('rm_agn_hbeta_log_radius_light_days_budget', $settings ?? Settings::defaults(), null, [$luminosity_5100_erg_s]);
    }

    /**
     * The 'u' form of 'power_law_band_ratio' (xray), with the standard deviation and the warning.
     */
    public static function power_law_band_ratio_u(Measured $photon_index, Measured $from_low_kev, Measured $from_high_kev, Measured $to_low_kev, Measured $to_high_kev): Uncertain
    {
        return Native::uncertain('rm_agn_power_law_band_ratio_u', null, null, [$photon_index, $from_low_kev, $from_high_kev, $to_low_kev, $to_high_kev]);
    }

    /**
     * The 'propagate' form of 'power_law_band_ratio' (xray), with the gradient; the correlation matrix is row by row, null for none.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function power_law_band_ratio_propagate(Measured $photon_index, Measured $from_low_kev, Measured $from_high_kev, Measured $to_low_kev, Measured $to_high_kev, ?array $correlation = null): Uncertain
    {
        return Native::propagate('rm_agn_power_law_band_ratio_propagate', null, null, [$photon_index, $from_low_kev, $from_high_kev, $to_low_kev, $to_high_kev], $correlation);
    }

    /**
     * The 'u' form of 'xray_luminosity_erg_s' (xray), with the standard deviation and the warning.
     */
    public static function xray_luminosity_erg_s_u(Measured $flux_erg_s_cm2, Measured $luminosity_distance_mpc, Measured $redshift, Measured $photon_index, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_xray_luminosity_erg_s_u', $settings ?? Settings::defaults(), null, [$flux_erg_s_cm2, $luminosity_distance_mpc, $redshift, $photon_index]);
    }

    /**
     * The 'propagate' form of 'xray_luminosity_erg_s' (xray), with the gradient; the correlation matrix is row by row, null for none.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function xray_luminosity_erg_s_propagate(Measured $flux_erg_s_cm2, Measured $luminosity_distance_mpc, Measured $redshift, Measured $photon_index, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_xray_luminosity_erg_s_propagate', $settings ?? Settings::defaults(), null, [$flux_erg_s_cm2, $luminosity_distance_mpc, $redshift, $photon_index], $correlation);
    }

    /**
     * The 'u' form of 'log_luminosity_2_10_kev_from_mir_erg_s' (xray), with the standard deviation and the warning.
     */
    public static function log_luminosity_2_10_kev_from_mir_erg_s_u(Measured $x, ?Settings $settings = null): Uncertain
    {
        return Native::uncertain('rm_agn_log_luminosity_2_10_kev_from_mir_erg_s_u', $settings ?? Settings::defaults(), null, [$x]);
    }

    /**
     * The 'propagate' form of 'log_luminosity_2_10_kev_from_mir_erg_s' (xray), with the gradient; the correlation matrix is row by row, null for none.
     *
     * @param list<list<float>>|null $correlation one row each
     */
    public static function log_luminosity_2_10_kev_from_mir_erg_s_propagate(Measured $x, ?array $correlation = null, ?Settings $settings = null): Uncertain
    {
        return Native::propagate('rm_agn_log_luminosity_2_10_kev_from_mir_erg_s_propagate', $settings ?? Settings::defaults(), null, [$x], $correlation);
    }

    /**
     * For each element: the log mass in solar masses of a virial set (key), as 'rm_agn_virial_log_mass_msun'.
     *
     * @return list<float|AgnClass> one result for each element
     */
    public static function virial_log_mass_msun_batch(string $set_key, array $line_width_km_s, array $luminosity_erg_s): array
    {
        return Native::batch('rm_agn_virial_log_mass_msun_batch', null, $set_key, [$line_width_km_s, $luminosity_erg_s], false);
    }

    /**
     * For each element: the log mass in solar masses of the set of the settings block for a line, as 'rm_agn_single_epoch_log_mass_msun_with'.
     *
     * @return list<float|AgnClass> one result for each element
     */
    public static function single_epoch_log_mass_msun_batch(Line $line, array $line_width_km_s, array $luminosity_erg_s, ?Settings $settings = null): array
    {
        return Native::batch('rm_agn_single_epoch_log_mass_msun_batch', $settings ?? Settings::defaults(), null, [$line->value, $line_width_km_s, $luminosity_erg_s], false);
    }

    /**
     * For each element: the Eddington ratio of a bolometric luminosity in erg/s and a mass in solar masses.
     *
     * Result unit: 1.
     *
     * @return list<float|AgnClass> one result for each element
     */
    public static function eddington_ratio_batch(array $luminosity_bol_erg_s, array $mass_msun, ?Settings $settings = null): array
    {
        return Native::batch('rm_agn_eddington_ratio_batch', $settings ?? Settings::defaults(), null, [$luminosity_bol_erg_s, $mass_msun], false);
    }

    /**
     * For each element: the bolometric luminosity in erg/s from 'lambda L_lambda' of a band ('RM_AGN_BAND_*').
     *
     * @return list<float|AgnClass> one result for each element
     */
    public static function bolometric_luminosity_continuum_erg_s_batch(Band $band, array $luminosity_erg_s, ?Settings $settings = null): array
    {
        return Native::batch('rm_agn_bolometric_luminosity_continuum_erg_s_batch', $settings ?? Settings::defaults(), null, [$band->value, $luminosity_erg_s], false);
    }

    /**
     * For each element: the class ('RM_AGN_CLASS_*') in the [N II] diagram.
     *
     * @return list<float|AgnClass> one result for each element
     */
    public static function nii_class_batch(array $log_nii_ha, array $log_oiii_hb, ?Settings $settings = null): array
    {
        return array_map(static fn (int $c): AgnClass => AgnClass::from($c), Native::batch('rm_agn_nii_class_batch', $settings ?? Settings::defaults(), null, [$log_nii_ha, $log_oiii_hb], true));
    }

    /**
     * For each element: the class ('RM_AGN_CLASS_*') in the [S II] diagram.
     *
     * @return list<float|AgnClass> one result for each element
     */
    public static function sii_class_batch(array $log_sii_ha, array $log_oiii_hb, ?Settings $settings = null): array
    {
        return array_map(static fn (int $c): AgnClass => AgnClass::from($c), Native::batch('rm_agn_sii_class_batch', $settings ?? Settings::defaults(), null, [$log_sii_ha, $log_oiii_hb], true));
    }

    /**
     * For each element: the class ('RM_AGN_CLASS_*') in the [O I] diagram.
     *
     * @return list<float|AgnClass> one result for each element
     */
    public static function oi_class_batch(array $log_oi_ha, array $log_oiii_hb, ?Settings $settings = null): array
    {
        return array_map(static fn (int $c): AgnClass => AgnClass::from($c), Native::batch('rm_agn_oi_class_batch', $settings ?? Settings::defaults(), null, [$log_oi_ha, $log_oiii_hb], true));
    }

    /**
     * For each element: the double power law per dex; the four parameters are the same for the whole array.
     *
     * @return list<float|AgnClass> one result for each element
     */
    public static function double_power_law_per_dex_batch(array $log_luminosity, float $log_luminosity_star, float $phi_star, float $gamma_1, float $gamma_2): array
    {
        return Native::batch('rm_agn_double_power_law_per_dex_batch', null, null, [$log_luminosity, $log_luminosity_star, $phi_star, $gamma_1, $gamma_2], false);
    }

    /**
     * For each element: the double power law per magnitude; the four parameters are the same for the whole array.
     *
     * @return list<float|AgnClass> one result for each element
     */
    public static function double_power_law_per_mag_batch(array $absolute_magnitude, float $magnitude_star, float $phi_star_per_mag, float $alpha, float $beta): array
    {
        return Native::batch('rm_agn_double_power_law_per_mag_batch', null, null, [$absolute_magnitude, $magnitude_star, $phi_star_per_mag, $alpha, $beta], false);
    }

    /**
     * For each element: the bolometric quasar luminosity function per dex per Mpc^3 (log10 of erg/s and redshift).
     *
     * @return list<float|AgnClass> one result for each element
     */
    public static function bolometric_lf_per_dex_mpc3_batch(array $log_luminosity_bol_erg_s, array $redshift, ?Settings $settings = null): array
    {
        return Native::batch('rm_agn_bolometric_lf_per_dex_mpc3_batch', $settings ?? Settings::defaults(), null, [$log_luminosity_bol_erg_s, $redshift], false);
    }
}
