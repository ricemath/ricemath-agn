// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
// Each function calls the Java class of the same name. No calculation is done here.

package com.ricemath.agn.kotlin

import com.ricemath.agn.Agn
import com.ricemath.agn.AgnArrays
import com.ricemath.agn.AgnClass
import com.ricemath.agn.Band
import com.ricemath.agn.Budget
import com.ricemath.agn.Doublet
import com.ricemath.agn.Line
import com.ricemath.agn.Measured
import com.ricemath.agn.Settings
import com.ricemath.agn.Uncertain
import com.ricemath.agn.WidthKind

/**
 * The Eddington luminosity in erg/s of a mass in solar masses (default settings).
 *
 * Result unit: erg/s.
 * Formula: 4 pi G M m_p c mu_e / sigma_T.
 * Source: record eddington_pure_h.
 *
 * @param mass_msun the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun eddington_luminosity_erg_s(
    mass_msun: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.eddington_luminosity_erg_s(mass_msun, settings)

/**
 * The Eddington luminosity in erg/s of a mass in solar masses (default settings).
 *
 * Result unit: erg/s.
 * Formula: 4 pi G M m_p c mu_e / sigma_T.
 * Source: record eddington_pure_h.
 *
 * @param mass_msun the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun eddington_luminosity_erg_s_u(
    mass_msun: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.eddington_luminosity_erg_s_u(mass_msun, settings)

/**
 * The Eddington luminosity in erg/s of a mass in solar masses (default settings).
 *
 * Result unit: erg/s.
 * Formula: 4 pi G M m_p c mu_e / sigma_T.
 * Source: record eddington_pure_h.
 *
 * @param mass_msun the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun eddington_luminosity_erg_s_propagate(
    mass_msun: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.eddington_luminosity_erg_s_propagate(mass_msun, correlation, settings)

/**
 * The Eddington luminosity in erg/s for a given opacity in cm^2/g.
 *
 * Result unit: erg/s.
 * Formula: 4 pi G M c / kappa.
 * Source: record eddington_kappa.
 *
 * @param mass_msun the argument (see the name for the unit)
 * @param opacity_cm2_g the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun eddington_luminosity_opacity_erg_s(
    mass_msun: Double,
    opacity_cm2_g: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.eddington_luminosity_opacity_erg_s(mass_msun, opacity_cm2_g, settings)

/**
 * The Eddington luminosity in erg/s for a given opacity in cm^2/g.
 *
 * Result unit: erg/s.
 * Formula: 4 pi G M c / kappa.
 * Source: record eddington_kappa.
 *
 * @param mass_msun the number with its standard deviation (see the name for the unit)
 * @param opacity_cm2_g the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun eddington_luminosity_opacity_erg_s_u(
    mass_msun: Measured,
    opacity_cm2_g: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.eddington_luminosity_opacity_erg_s_u(mass_msun, opacity_cm2_g, settings)

/**
 * The Eddington luminosity in erg/s for a given opacity in cm^2/g.
 *
 * Result unit: erg/s.
 * Formula: 4 pi G M c / kappa.
 * Source: record eddington_kappa.
 *
 * @param mass_msun the number with its standard deviation (see the name for the unit)
 * @param opacity_cm2_g the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun eddington_luminosity_opacity_erg_s_propagate(
    mass_msun: Measured,
    opacity_cm2_g: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.eddington_luminosity_opacity_erg_s_propagate(mass_msun, opacity_cm2_g, correlation, settings)

/**
 * The electron scattering opacity in cm^2/g of a hydrogen mass fraction.
 *
 * Result unit: cm^2/g.
 * Formula: sigma_T (1 + X) / (2 m_u), derived.
 * Source: record none (derived).
 *
 * @param hydrogen_mass_fraction the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun electron_scattering_opacity_cm2_g(
    hydrogen_mass_fraction: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.electron_scattering_opacity_cm2_g(hydrogen_mass_fraction, settings)

/**
 * The electron scattering opacity in cm^2/g of a hydrogen mass fraction.
 *
 * Result unit: cm^2/g.
 * Formula: sigma_T (1 + X) / (2 m_u), derived.
 * Source: record none (derived).
 *
 * @param hydrogen_mass_fraction the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun electron_scattering_opacity_cm2_g_u(
    hydrogen_mass_fraction: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.electron_scattering_opacity_cm2_g_u(hydrogen_mass_fraction, settings)

/**
 * The electron scattering opacity in cm^2/g of a hydrogen mass fraction.
 *
 * Result unit: cm^2/g.
 * Formula: sigma_T (1 + X) / (2 m_u), derived.
 * Source: record none (derived).
 *
 * @param hydrogen_mass_fraction the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun electron_scattering_opacity_cm2_g_propagate(
    hydrogen_mass_fraction: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.electron_scattering_opacity_cm2_g_propagate(hydrogen_mass_fraction, correlation, settings)

/**
 * The Eddington ratio of a bolometric luminosity in erg/s and a mass in solar masses.
 *
 * Result unit: 1.
 * Formula: L / eddington_luminosity_erg_s(M).
 * Source: record eddington_pure_h.
 *
 * @param luminosity_bol_erg_s the argument (see the name for the unit)
 * @param mass_msun the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun eddington_ratio(
    luminosity_bol_erg_s: Double,
    mass_msun: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.eddington_ratio(luminosity_bol_erg_s, mass_msun, settings)

/**
 * The Eddington ratio of a bolometric luminosity in erg/s and a mass in solar masses.
 *
 * Result unit: 1.
 * Formula: L / eddington_luminosity_erg_s(M).
 * Source: record eddington_pure_h.
 *
 * @param luminosity_bol_erg_s the number with its standard deviation (see the name for the unit)
 * @param mass_msun the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun eddington_ratio_u(
    luminosity_bol_erg_s: Measured,
    mass_msun: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.eddington_ratio_u(luminosity_bol_erg_s, mass_msun, settings)

/**
 * The Eddington ratio of a bolometric luminosity in erg/s and a mass in solar masses.
 *
 * Result unit: 1.
 * Formula: L / eddington_luminosity_erg_s(M).
 * Source: record eddington_pure_h.
 *
 * @param luminosity_bol_erg_s the number with its standard deviation (see the name for the unit)
 * @param mass_msun the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun eddington_ratio_propagate(
    luminosity_bol_erg_s: Measured,
    mass_msun: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.eddington_ratio_propagate(luminosity_bol_erg_s, mass_msun, correlation, settings)

/**
 * The accretion rate in Msun/yr of a bolometric luminosity in erg/s.
 *
 * Result unit: Msun/yr.
 * Formula: L / (eta c^2), derived.
 * Source: record none (derived).
 *
 * @param luminosity_bol_erg_s the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun accretion_rate_msun_yr(
    luminosity_bol_erg_s: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.accretion_rate_msun_yr(luminosity_bol_erg_s, settings)

/**
 * The accretion rate in Msun/yr of a bolometric luminosity in erg/s.
 *
 * Result unit: Msun/yr.
 * Formula: L / (eta c^2), derived.
 * Source: record none (derived).
 *
 * @param luminosity_bol_erg_s the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun accretion_rate_msun_yr_u(
    luminosity_bol_erg_s: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.accretion_rate_msun_yr_u(luminosity_bol_erg_s, settings)

/**
 * The accretion rate in Msun/yr of a bolometric luminosity in erg/s.
 *
 * Result unit: Msun/yr.
 * Formula: L / (eta c^2), derived.
 * Source: record none (derived).
 *
 * @param luminosity_bol_erg_s the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun accretion_rate_msun_yr_propagate(
    luminosity_bol_erg_s: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.accretion_rate_msun_yr_propagate(luminosity_bol_erg_s, correlation, settings)

/**
 * The Eddington accretion rate in Msun/yr of a mass in solar masses.
 *
 * Result unit: Msun/yr.
 * Formula: eddington_luminosity_erg_s(M) / (k c^2), derived.
 * Source: record eddington_kappa.
 *
 * @param mass_msun the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun eddington_accretion_rate_msun_yr(
    mass_msun: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.eddington_accretion_rate_msun_yr(mass_msun, settings)

/**
 * The Eddington accretion rate in Msun/yr of a mass in solar masses.
 *
 * Result unit: Msun/yr.
 * Formula: eddington_luminosity_erg_s(M) / (k c^2), derived.
 * Source: record eddington_kappa.
 *
 * @param mass_msun the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun eddington_accretion_rate_msun_yr_u(
    mass_msun: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.eddington_accretion_rate_msun_yr_u(mass_msun, settings)

/**
 * The Eddington accretion rate in Msun/yr of a mass in solar masses.
 *
 * Result unit: Msun/yr.
 * Formula: eddington_luminosity_erg_s(M) / (k c^2), derived.
 * Source: record eddington_kappa.
 *
 * @param mass_msun the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun eddington_accretion_rate_msun_yr_propagate(
    mass_msun: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.eddington_accretion_rate_msun_yr_propagate(mass_msun, correlation, settings)

/**
 * The Salpeter time in years of an Eddington ratio.
 *
 * Result unit: yr.
 * Formula: eta sigma_T c / ((1 - eta) 4 pi G m_p mu_e) / ratio.
 * Source: record yutremaine02_salpeter.
 *
 * @param eddington_ratio the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun salpeter_time_yr(eddington_ratio: Double, settings: Settings = Settings.defaults()): Double =
    Agn.salpeter_time_yr(eddington_ratio, settings)

/**
 * The Salpeter time in years of an Eddington ratio.
 *
 * Result unit: yr.
 * Formula: eta sigma_T c / ((1 - eta) 4 pi G m_p mu_e) / ratio.
 * Source: record yutremaine02_salpeter.
 *
 * @param eddington_ratio the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun salpeter_time_yr_u(
    eddington_ratio: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.salpeter_time_yr_u(eddington_ratio, settings)

/**
 * The Salpeter time in years of an Eddington ratio.
 *
 * Result unit: yr.
 * Formula: eta sigma_T c / ((1 - eta) 4 pi G m_p mu_e) / ratio.
 * Source: record yutremaine02_salpeter.
 *
 * @param eddington_ratio the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun salpeter_time_yr_propagate(
    eddington_ratio: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.salpeter_time_yr_propagate(eddington_ratio, correlation, settings)

/**
 * The mass in solar masses after growth at a constant Eddington ratio for a time in years.
 *
 * Result unit: Msun.
 * Formula: M exp(t / salpeter_time_yr(ratio)), derived.
 * Source: record yutremaine02_salpeter.
 *
 * @param mass_msun the argument (see the name for the unit)
 * @param eddington_ratio the argument (see the name for the unit)
 * @param time_yr the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun mass_after_growth_msun(
    mass_msun: Double,
    eddington_ratio: Double,
    time_yr: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.mass_after_growth_msun(mass_msun, eddington_ratio, time_yr, settings)

/**
 * The mass in solar masses after growth at a constant Eddington ratio for a time in years.
 *
 * Result unit: Msun.
 * Formula: M exp(t / salpeter_time_yr(ratio)), derived.
 * Source: record yutremaine02_salpeter.
 *
 * @param mass_msun the number with its standard deviation (see the name for the unit)
 * @param eddington_ratio the number with its standard deviation (see the name for the unit)
 * @param time_yr the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun mass_after_growth_msun_u(
    mass_msun: Measured,
    eddington_ratio: Measured,
    time_yr: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.mass_after_growth_msun_u(mass_msun, eddington_ratio, time_yr, settings)

/**
 * The mass in solar masses after growth at a constant Eddington ratio for a time in years.
 *
 * Result unit: Msun.
 * Formula: M exp(t / salpeter_time_yr(ratio)), derived.
 * Source: record yutremaine02_salpeter.
 *
 * @param mass_msun the number with its standard deviation (see the name for the unit)
 * @param eddington_ratio the number with its standard deviation (see the name for the unit)
 * @param time_yr the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun mass_after_growth_msun_propagate(
    mass_msun: Measured,
    eddington_ratio: Measured,
    time_yr: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.mass_after_growth_msun_propagate(mass_msun, eddington_ratio, time_yr, correlation, settings)

/**
 * The thin disc accretion rate in Msun/yr from the optical luminosity in erg/s, the mass in solar masses and the cosine of the inclination.
 *
 * Result unit: Msun/yr.
 * Formula: coefficient (L_opt / reference_luminosity / cos i)^luminosity_exponent (M / reference_mass)^mass_exponent.
 * Source: record davislaor11_mdot.
 *
 * @param luminosity_opt_erg_s the argument (see the name for the unit)
 * @param mass_msun the argument (see the name for the unit)
 * @param cos_inclination the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun accretion_rate_thin_disc_msun_yr(
    luminosity_opt_erg_s: Double,
    mass_msun: Double,
    cos_inclination: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.accretion_rate_thin_disc_msun_yr(luminosity_opt_erg_s, mass_msun, cos_inclination, settings)

/**
 * The thin disc accretion rate in Msun/yr from the optical luminosity in erg/s, the mass in solar masses and the cosine of the inclination.
 *
 * Result unit: Msun/yr.
 * Formula: coefficient (L_opt / reference_luminosity / cos i)^luminosity_exponent (M / reference_mass)^mass_exponent.
 * Source: record davislaor11_mdot.
 *
 * @param luminosity_opt_erg_s the number with its standard deviation (see the name for the unit)
 * @param mass_msun the number with its standard deviation (see the name for the unit)
 * @param cos_inclination the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun accretion_rate_thin_disc_msun_yr_u(
    luminosity_opt_erg_s: Measured,
    mass_msun: Measured,
    cos_inclination: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.accretion_rate_thin_disc_msun_yr_u(luminosity_opt_erg_s, mass_msun, cos_inclination, settings)

/**
 * The thin disc accretion rate in Msun/yr from the optical luminosity in erg/s, the mass in solar masses and the cosine of the inclination.
 *
 * Result unit: Msun/yr.
 * Formula: coefficient (L_opt / reference_luminosity / cos i)^luminosity_exponent (M / reference_mass)^mass_exponent.
 * Source: record davislaor11_mdot.
 *
 * @param luminosity_opt_erg_s the number with its standard deviation (see the name for the unit)
 * @param mass_msun the number with its standard deviation (see the name for the unit)
 * @param cos_inclination the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun accretion_rate_thin_disc_msun_yr_propagate(
    luminosity_opt_erg_s: Measured,
    mass_msun: Measured,
    cos_inclination: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.accretion_rate_thin_disc_msun_yr_propagate(luminosity_opt_erg_s, mass_msun, cos_inclination, correlation, settings)

/**
 * The thin disc accretion rate in Msun/yr from the optical luminosity in erg/s, the mass in solar masses and the cosine of the inclination.
 *
 * Result unit: Msun/yr.
 * Formula: coefficient (L_opt / reference_luminosity / cos i)^luminosity_exponent (M / reference_mass)^mass_exponent.
 * Source: record davislaor11_mdot.
 *
 * @param luminosity_opt_erg_s the number with its standard deviation (see the name for the unit)
 * @param mass_msun the number with its standard deviation (see the name for the unit)
 * @param cos_inclination the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the three parts of the uncertainty and their total
 */
fun accretion_rate_thin_disc_msun_yr_budget(
    luminosity_opt_erg_s: Measured,
    mass_msun: Measured,
    cos_inclination: Measured,
    settings: Settings = Settings.defaults(),
): Budget =
    Agn.accretion_rate_thin_disc_msun_yr_budget(luminosity_opt_erg_s, mass_msun, cos_inclination, settings)

/**
 * The dimensionless thin disc accretion rate from the luminosity at 5100 Angstrom in erg/s.
 *
 * Source: record see spec/functions/dimensionless_accretion_rate_thin_disc.yaml.
 *
 * @param luminosity_5100_erg_s the argument (see the name for the unit)
 * @param mass_msun the argument (see the name for the unit)
 * @param cos_inclination the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun dimensionless_accretion_rate_thin_disc(
    luminosity_5100_erg_s: Double,
    mass_msun: Double,
    cos_inclination: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.dimensionless_accretion_rate_thin_disc(luminosity_5100_erg_s, mass_msun, cos_inclination, settings)

/**
 * The dimensionless thin disc accretion rate from the luminosity at 5100 Angstrom in erg/s.
 *
 * Source: record see spec/functions/dimensionless_accretion_rate_thin_disc.yaml.
 *
 * @param luminosity_5100_erg_s the number with its standard deviation (see the name for the unit)
 * @param mass_msun the number with its standard deviation (see the name for the unit)
 * @param cos_inclination the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun dimensionless_accretion_rate_thin_disc_u(
    luminosity_5100_erg_s: Measured,
    mass_msun: Measured,
    cos_inclination: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.dimensionless_accretion_rate_thin_disc_u(luminosity_5100_erg_s, mass_msun, cos_inclination, settings)

/**
 * The dimensionless thin disc accretion rate from the luminosity at 5100 Angstrom in erg/s.
 *
 * Source: record see spec/functions/dimensionless_accretion_rate_thin_disc.yaml.
 *
 * @param luminosity_5100_erg_s the number with its standard deviation (see the name for the unit)
 * @param mass_msun the number with its standard deviation (see the name for the unit)
 * @param cos_inclination the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun dimensionless_accretion_rate_thin_disc_propagate(
    luminosity_5100_erg_s: Measured,
    mass_msun: Measured,
    cos_inclination: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.dimensionless_accretion_rate_thin_disc_propagate(luminosity_5100_erg_s, mass_msun, cos_inclination, correlation, settings)

/**
 * The dimensionless thin disc accretion rate from the luminosity at 5100 Angstrom in erg/s.
 *
 * Source: record see spec/functions/dimensionless_accretion_rate_thin_disc.yaml.
 *
 * @param luminosity_5100_erg_s the number with its standard deviation (see the name for the unit)
 * @param mass_msun the number with its standard deviation (see the name for the unit)
 * @param cos_inclination the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the three parts of the uncertainty and their total
 */
fun dimensionless_accretion_rate_thin_disc_budget(
    luminosity_5100_erg_s: Measured,
    mass_msun: Measured,
    cos_inclination: Measured,
    settings: Settings = Settings.defaults(),
): Budget =
    Agn.dimensionless_accretion_rate_thin_disc_budget(luminosity_5100_erg_s, mass_msun, cos_inclination, settings)

/**
 * The rest frame lag in days of an observed lag in days at a redshift.
 *
 * Source: record see spec/functions/rest_frame_lag_days.yaml.
 *
 * @param lag_observed_days the argument (see the name for the unit)
 * @param redshift the argument (see the name for the unit)
 * @return the result
 */
fun rest_frame_lag_days(lag_observed_days: Double, redshift: Double): Double =
    Agn.rest_frame_lag_days(lag_observed_days, redshift)

/**
 * The rest frame lag in days of an observed lag in days at a redshift.
 *
 * Source: record see spec/functions/rest_frame_lag_days.yaml.
 *
 * @param lag_observed_days the number with its standard deviation (see the name for the unit)
 * @param redshift the number with its standard deviation (see the name for the unit)
 * @return the value, the standard deviation and a warning (or null)
 */
fun rest_frame_lag_days_u(lag_observed_days: Measured, redshift: Measured): Uncertain =
    Agn.rest_frame_lag_days_u(lag_observed_days, redshift)

/**
 * The rest frame lag in days of an observed lag in days at a redshift.
 *
 * Source: record see spec/functions/rest_frame_lag_days.yaml.
 *
 * @param lag_observed_days the number with its standard deviation (see the name for the unit)
 * @param redshift the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @return the value, the standard deviation and a warning (or null)
 */
fun rest_frame_lag_days_propagate(
    lag_observed_days: Measured,
    redshift: Measured,
    correlation: Array<DoubleArray>,
): Uncertain =
    Agn.rest_frame_lag_days_propagate(lag_observed_days, redshift, correlation)

/**
 * The virial product in solar masses of a lag in days and a line width in km/s.
 *
 * Source: record see spec/functions/virial_product_msun.yaml.
 *
 * @param lag_days the argument (see the name for the unit)
 * @param line_width_km_s the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun virial_product_msun(
    lag_days: Double,
    line_width_km_s: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.virial_product_msun(lag_days, line_width_km_s, settings)

/**
 * The virial product in solar masses of a lag in days and a line width in km/s.
 *
 * Source: record see spec/functions/virial_product_msun.yaml.
 *
 * @param lag_days the number with its standard deviation (see the name for the unit)
 * @param line_width_km_s the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun virial_product_msun_u(
    lag_days: Measured,
    line_width_km_s: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.virial_product_msun_u(lag_days, line_width_km_s, settings)

/**
 * The virial product in solar masses of a lag in days and a line width in km/s.
 *
 * Source: record see spec/functions/virial_product_msun.yaml.
 *
 * @param lag_days the number with its standard deviation (see the name for the unit)
 * @param line_width_km_s the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun virial_product_msun_propagate(
    lag_days: Measured,
    line_width_km_s: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.virial_product_msun_propagate(lag_days, line_width_km_s, correlation, settings)

/**
 * The log mass in solar masses from a lag; 'width_kind' is 'RM_AGN_WIDTH_*'.
 *
 * Source: record see spec/functions/reverberation_log_mass_msun.yaml.
 *
 * @param width_kind the argument (see the name for the unit)
 * @param lag_days the argument (see the name for the unit)
 * @param line_width_km_s the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun reverberation_log_mass_msun(
    width_kind: WidthKind,
    lag_days: Double,
    line_width_km_s: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.reverberation_log_mass_msun(width_kind, lag_days, line_width_km_s, settings)

/**
 * The log mass in solar masses from a lag; 'width_kind' is 'RM_AGN_WIDTH_*'.
 *
 * Source: record see spec/functions/reverberation_log_mass_msun.yaml.
 *
 * @param width_kind the argument (see the name for the unit)
 * @param lag_days the number with its standard deviation (see the name for the unit)
 * @param line_width_km_s the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun reverberation_log_mass_msun_u(
    width_kind: WidthKind,
    lag_days: Measured,
    line_width_km_s: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.reverberation_log_mass_msun_u(width_kind, lag_days, line_width_km_s, settings)

/**
 * The log mass in solar masses from a lag; 'width_kind' is 'RM_AGN_WIDTH_*'.
 *
 * Source: record see spec/functions/reverberation_log_mass_msun.yaml.
 *
 * @param width_kind the argument (see the name for the unit)
 * @param lag_days the number with its standard deviation (see the name for the unit)
 * @param line_width_km_s the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun reverberation_log_mass_msun_propagate(
    width_kind: WidthKind,
    lag_days: Measured,
    line_width_km_s: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.reverberation_log_mass_msun_propagate(width_kind, lag_days, line_width_km_s, correlation, settings)

/**
 * The single epoch log mass in solar masses of a line ('RM_AGN_LINE_*'), a width in km/s and a luminosity in erg/s.
 *
 * Source: record see spec/functions/single_epoch_log_mass_msun.yaml.
 *
 * @param line the argument (see the name for the unit)
 * @param line_width_km_s the argument (see the name for the unit)
 * @param luminosity_erg_s the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun single_epoch_log_mass_msun(
    line: Line,
    line_width_km_s: Double,
    luminosity_erg_s: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.single_epoch_log_mass_msun(line, line_width_km_s, luminosity_erg_s, settings)

/**
 * The single epoch log mass in solar masses of a line ('RM_AGN_LINE_*'), a width in km/s and a luminosity in erg/s.
 *
 * Source: record see spec/functions/single_epoch_log_mass_msun.yaml.
 *
 * @param line the argument (see the name for the unit)
 * @param line_width_km_s the number with its standard deviation (see the name for the unit)
 * @param luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun single_epoch_log_mass_msun_u(
    line: Line,
    line_width_km_s: Measured,
    luminosity_erg_s: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.single_epoch_log_mass_msun_u(line, line_width_km_s, luminosity_erg_s, settings)

/**
 * The single epoch log mass in solar masses of a line ('RM_AGN_LINE_*'), a width in km/s and a luminosity in erg/s.
 *
 * Source: record see spec/functions/single_epoch_log_mass_msun.yaml.
 *
 * @param line the argument (see the name for the unit)
 * @param line_width_km_s the number with its standard deviation (see the name for the unit)
 * @param luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun single_epoch_log_mass_msun_propagate(
    line: Line,
    line_width_km_s: Measured,
    luminosity_erg_s: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.single_epoch_log_mass_msun_propagate(line, line_width_km_s, luminosity_erg_s, correlation, settings)

/**
 * The single epoch log mass in solar masses of a line ('RM_AGN_LINE_*'), a width in km/s and a luminosity in erg/s.
 *
 * Source: record see spec/functions/single_epoch_log_mass_msun.yaml.
 *
 * @param line the argument (see the name for the unit)
 * @param line_width_km_s the number with its standard deviation (see the name for the unit)
 * @param luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the three parts of the uncertainty and their total
 */
fun single_epoch_log_mass_msun_budget(
    line: Line,
    line_width_km_s: Measured,
    luminosity_erg_s: Measured,
    settings: Settings = Settings.defaults(),
): Budget =
    Agn.single_epoch_log_mass_msun_budget(line, line_width_km_s, luminosity_erg_s, settings)

/**
 * The log radius in light days of the H-beta region from the luminosity at 5100 Angstrom in erg/s.
 *
 * Source: record see spec/functions/hbeta_log_radius_light_days.yaml.
 *
 * @param luminosity_5100_erg_s the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun hbeta_log_radius_light_days(
    luminosity_5100_erg_s: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.hbeta_log_radius_light_days(luminosity_5100_erg_s, settings)

/**
 * The log radius in light days of the H-beta region from the luminosity at 5100 Angstrom in erg/s.
 *
 * Source: record see spec/functions/hbeta_log_radius_light_days.yaml.
 *
 * @param luminosity_5100_erg_s the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun hbeta_log_radius_light_days_u(
    luminosity_5100_erg_s: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.hbeta_log_radius_light_days_u(luminosity_5100_erg_s, settings)

/**
 * The log radius in light days of the H-beta region from the luminosity at 5100 Angstrom in erg/s.
 *
 * Source: record see spec/functions/hbeta_log_radius_light_days.yaml.
 *
 * @param luminosity_5100_erg_s the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun hbeta_log_radius_light_days_propagate(
    luminosity_5100_erg_s: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.hbeta_log_radius_light_days_propagate(luminosity_5100_erg_s, correlation, settings)

/**
 * The log radius in light days of the H-beta region from the luminosity at 5100 Angstrom in erg/s.
 *
 * Source: record see spec/functions/hbeta_log_radius_light_days.yaml.
 *
 * @param luminosity_5100_erg_s the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the three parts of the uncertainty and their total
 */
fun hbeta_log_radius_light_days_budget(
    luminosity_5100_erg_s: Measured,
    settings: Settings = Settings.defaults(),
): Budget =
    Agn.hbeta_log_radius_light_days_budget(luminosity_5100_erg_s, settings)

/**
 * The X-ray bolometric correction of a bolometric luminosity in erg/s.
 *
 * Source: record see spec/functions/xray_bolometric_correction.yaml.
 *
 * @param luminosity_bol_erg_s the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun xray_bolometric_correction(
    luminosity_bol_erg_s: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.xray_bolometric_correction(luminosity_bol_erg_s, settings)

/**
 * The X-ray bolometric correction of a bolometric luminosity in erg/s.
 *
 * Source: record see spec/functions/xray_bolometric_correction.yaml.
 *
 * @param luminosity_bol_erg_s the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun xray_bolometric_correction_u(
    luminosity_bol_erg_s: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.xray_bolometric_correction_u(luminosity_bol_erg_s, settings)

/**
 * The X-ray bolometric correction of a bolometric luminosity in erg/s.
 *
 * Source: record see spec/functions/xray_bolometric_correction.yaml.
 *
 * @param luminosity_bol_erg_s the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun xray_bolometric_correction_propagate(
    luminosity_bol_erg_s: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.xray_bolometric_correction_propagate(luminosity_bol_erg_s, correlation, settings)

/**
 * The X-ray bolometric correction of a bolometric luminosity in erg/s.
 *
 * Source: record see spec/functions/xray_bolometric_correction.yaml.
 *
 * @param luminosity_bol_erg_s the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the three parts of the uncertainty and their total
 */
fun xray_bolometric_correction_budget(
    luminosity_bol_erg_s: Measured,
    settings: Settings = Settings.defaults(),
): Budget =
    Agn.xray_bolometric_correction_budget(luminosity_bol_erg_s, settings)

/**
 * The bolometric luminosity in erg/s from the 2-10 keV luminosity in erg/s.
 *
 * Source: record see spec/functions/bolometric_luminosity_xray_erg_s.yaml.
 *
 * @param luminosity_2_10_kev_erg_s the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun bolometric_luminosity_xray_erg_s(
    luminosity_2_10_kev_erg_s: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.bolometric_luminosity_xray_erg_s(luminosity_2_10_kev_erg_s, settings)

/**
 * The bolometric luminosity in erg/s from the 2-10 keV luminosity in erg/s.
 *
 * Source: record see spec/functions/bolometric_luminosity_xray_erg_s.yaml.
 *
 * @param luminosity_2_10_kev_erg_s the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun bolometric_luminosity_xray_erg_s_u(
    luminosity_2_10_kev_erg_s: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.bolometric_luminosity_xray_erg_s_u(luminosity_2_10_kev_erg_s, settings)

/**
 * The bolometric luminosity in erg/s from the 2-10 keV luminosity in erg/s.
 *
 * Source: record see spec/functions/bolometric_luminosity_xray_erg_s.yaml.
 *
 * @param luminosity_2_10_kev_erg_s the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun bolometric_luminosity_xray_erg_s_propagate(
    luminosity_2_10_kev_erg_s: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.bolometric_luminosity_xray_erg_s_propagate(luminosity_2_10_kev_erg_s, correlation, settings)

/**
 * The bolometric luminosity in erg/s from the 2-10 keV luminosity in erg/s.
 *
 * Source: record see spec/functions/bolometric_luminosity_xray_erg_s.yaml.
 *
 * @param luminosity_2_10_kev_erg_s the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the three parts of the uncertainty and their total
 */
fun bolometric_luminosity_xray_erg_s_budget(
    luminosity_2_10_kev_erg_s: Measured,
    settings: Settings = Settings.defaults(),
): Budget =
    Agn.bolometric_luminosity_xray_erg_s_budget(luminosity_2_10_kev_erg_s, settings)

/**
 * The optical to X-ray spectral index from the luminosities at 2500 Angstrom and 2 keV in erg/s/Hz.
 *
 * Source: record see spec/functions/alpha_ox.yaml.
 *
 * @param luminosity_2500_erg_s_hz the argument (see the name for the unit)
 * @param luminosity_2_kev_erg_s_hz the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun alpha_ox(
    luminosity_2500_erg_s_hz: Double,
    luminosity_2_kev_erg_s_hz: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.alpha_ox(luminosity_2500_erg_s_hz, luminosity_2_kev_erg_s_hz, settings)

/**
 * The optical to X-ray spectral index from the luminosities at 2500 Angstrom and 2 keV in erg/s/Hz.
 *
 * Source: record see spec/functions/alpha_ox.yaml.
 *
 * @param luminosity_2500_erg_s_hz the number with its standard deviation (see the name for the unit)
 * @param luminosity_2_kev_erg_s_hz the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun alpha_ox_u(
    luminosity_2500_erg_s_hz: Measured,
    luminosity_2_kev_erg_s_hz: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.alpha_ox_u(luminosity_2500_erg_s_hz, luminosity_2_kev_erg_s_hz, settings)

/**
 * The optical to X-ray spectral index from the luminosities at 2500 Angstrom and 2 keV in erg/s/Hz.
 *
 * Source: record see spec/functions/alpha_ox.yaml.
 *
 * @param luminosity_2500_erg_s_hz the number with its standard deviation (see the name for the unit)
 * @param luminosity_2_kev_erg_s_hz the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun alpha_ox_propagate(
    luminosity_2500_erg_s_hz: Measured,
    luminosity_2_kev_erg_s_hz: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.alpha_ox_propagate(luminosity_2500_erg_s_hz, luminosity_2_kev_erg_s_hz, correlation, settings)

/**
 * The bolometric luminosity in erg/s from 'lambda L_lambda' of a band ('RM_AGN_BAND_*').
 *
 * Source: record see spec/functions/bolometric_luminosity_continuum_erg_s.yaml.
 *
 * @param band the argument (see the name for the unit)
 * @param luminosity_erg_s the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun bolometric_luminosity_continuum_erg_s(
    band: Band,
    luminosity_erg_s: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.bolometric_luminosity_continuum_erg_s(band, luminosity_erg_s, settings)

/**
 * The bolometric luminosity in erg/s from 'lambda L_lambda' of a band ('RM_AGN_BAND_*').
 *
 * Source: record see spec/functions/bolometric_luminosity_continuum_erg_s.yaml.
 *
 * @param band the argument (see the name for the unit)
 * @param luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun bolometric_luminosity_continuum_erg_s_u(
    band: Band,
    luminosity_erg_s: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.bolometric_luminosity_continuum_erg_s_u(band, luminosity_erg_s, settings)

/**
 * The bolometric luminosity in erg/s from 'lambda L_lambda' of a band ('RM_AGN_BAND_*').
 *
 * Source: record see spec/functions/bolometric_luminosity_continuum_erg_s.yaml.
 *
 * @param band the argument (see the name for the unit)
 * @param luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun bolometric_luminosity_continuum_erg_s_propagate(
    band: Band,
    luminosity_erg_s: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.bolometric_luminosity_continuum_erg_s_propagate(band, luminosity_erg_s, correlation, settings)

/**
 * The log luminosity at 2 keV in erg/s/Hz from the log luminosity at 2500 Angstrom.
 *
 * Source: record see spec/functions/log_luminosity_2_kev_erg_s_hz.yaml.
 *
 * @param log_luminosity_2500_erg_s_hz the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun log_luminosity_2_kev_erg_s_hz(
    log_luminosity_2500_erg_s_hz: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.log_luminosity_2_kev_erg_s_hz(log_luminosity_2500_erg_s_hz, settings)

/**
 * The log luminosity at 2 keV in erg/s/Hz from the log luminosity at 2500 Angstrom.
 *
 * Source: record see spec/functions/log_luminosity_2_kev_erg_s_hz.yaml.
 *
 * @param log_luminosity_2500_erg_s_hz the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun log_luminosity_2_kev_erg_s_hz_u(
    log_luminosity_2500_erg_s_hz: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.log_luminosity_2_kev_erg_s_hz_u(log_luminosity_2500_erg_s_hz, settings)

/**
 * The log luminosity at 2 keV in erg/s/Hz from the log luminosity at 2500 Angstrom.
 *
 * Source: record see spec/functions/log_luminosity_2_kev_erg_s_hz.yaml.
 *
 * @param log_luminosity_2500_erg_s_hz the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun log_luminosity_2_kev_erg_s_hz_propagate(
    log_luminosity_2500_erg_s_hz: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.log_luminosity_2_kev_erg_s_hz_propagate(log_luminosity_2500_erg_s_hz, correlation, settings)

/**
 * The log luminosity at 2 keV in erg/s/Hz from the log luminosity at 2500 Angstrom.
 *
 * Source: record see spec/functions/log_luminosity_2_kev_erg_s_hz.yaml.
 *
 * @param log_luminosity_2500_erg_s_hz the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the three parts of the uncertainty and their total
 */
fun log_luminosity_2_kev_erg_s_hz_budget(
    log_luminosity_2500_erg_s_hz: Measured,
    settings: Settings = Settings.defaults(),
): Budget =
    Agn.log_luminosity_2_kev_erg_s_hz_budget(log_luminosity_2500_erg_s_hz, settings)

/**
 * The expected optical to X-ray index from the log luminosity at 2500 Angstrom.
 *
 * Source: record see spec/functions/alpha_ox_expected.yaml.
 *
 * @param log_luminosity_2500_erg_s_hz the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun alpha_ox_expected(
    log_luminosity_2500_erg_s_hz: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.alpha_ox_expected(log_luminosity_2500_erg_s_hz, settings)

/**
 * The expected optical to X-ray index from the log luminosity at 2500 Angstrom.
 *
 * Source: record see spec/functions/alpha_ox_expected.yaml.
 *
 * @param log_luminosity_2500_erg_s_hz the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun alpha_ox_expected_u(
    log_luminosity_2500_erg_s_hz: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.alpha_ox_expected_u(log_luminosity_2500_erg_s_hz, settings)

/**
 * The expected optical to X-ray index from the log luminosity at 2500 Angstrom.
 *
 * Source: record see spec/functions/alpha_ox_expected.yaml.
 *
 * @param log_luminosity_2500_erg_s_hz the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun alpha_ox_expected_propagate(
    log_luminosity_2500_erg_s_hz: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.alpha_ox_expected_propagate(log_luminosity_2500_erg_s_hz, correlation, settings)

/**
 * The ratio of the power law flux in a target band to that in a source band (energies in keV).
 *
 * Source: record see spec/functions/power_law_band_ratio.yaml.
 *
 * @param photon_index the argument (see the name for the unit)
 * @param from_low_kev the argument (see the name for the unit)
 * @param from_high_kev the argument (see the name for the unit)
 * @param to_low_kev the argument (see the name for the unit)
 * @param to_high_kev the argument (see the name for the unit)
 * @return the result
 */
fun power_law_band_ratio(
    photon_index: Double,
    from_low_kev: Double,
    from_high_kev: Double,
    to_low_kev: Double,
    to_high_kev: Double,
): Double =
    Agn.power_law_band_ratio(photon_index, from_low_kev, from_high_kev, to_low_kev, to_high_kev)

/**
 * The ratio of the power law flux in a target band to that in a source band (energies in keV).
 *
 * Source: record see spec/functions/power_law_band_ratio.yaml.
 *
 * @param photon_index the number with its standard deviation (see the name for the unit)
 * @param from_low_kev the number with its standard deviation (see the name for the unit)
 * @param from_high_kev the number with its standard deviation (see the name for the unit)
 * @param to_low_kev the number with its standard deviation (see the name for the unit)
 * @param to_high_kev the number with its standard deviation (see the name for the unit)
 * @return the value, the standard deviation and a warning (or null)
 */
fun power_law_band_ratio_u(
    photon_index: Measured,
    from_low_kev: Measured,
    from_high_kev: Measured,
    to_low_kev: Measured,
    to_high_kev: Measured,
): Uncertain =
    Agn.power_law_band_ratio_u(photon_index, from_low_kev, from_high_kev, to_low_kev, to_high_kev)

/**
 * The ratio of the power law flux in a target band to that in a source band (energies in keV).
 *
 * Source: record see spec/functions/power_law_band_ratio.yaml.
 *
 * @param photon_index the number with its standard deviation (see the name for the unit)
 * @param from_low_kev the number with its standard deviation (see the name for the unit)
 * @param from_high_kev the number with its standard deviation (see the name for the unit)
 * @param to_low_kev the number with its standard deviation (see the name for the unit)
 * @param to_high_kev the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @return the value, the standard deviation and a warning (or null)
 */
fun power_law_band_ratio_propagate(
    photon_index: Measured,
    from_low_kev: Measured,
    from_high_kev: Measured,
    to_low_kev: Measured,
    to_high_kev: Measured,
    correlation: Array<DoubleArray>,
): Uncertain =
    Agn.power_law_band_ratio_propagate(photon_index, from_low_kev, from_high_kev, to_low_kev, to_high_kev, correlation)

/**
 * The 2-10 keV luminosity in erg/s from a flux in erg/s/cm^2, a distance in Mpc, a redshift and a photon index.
 *
 * Source: record see spec/functions/xray_luminosity_erg_s.yaml.
 *
 * @param flux_erg_s_cm2 the argument (see the name for the unit)
 * @param luminosity_distance_mpc the argument (see the name for the unit)
 * @param redshift the argument (see the name for the unit)
 * @param photon_index the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun xray_luminosity_erg_s(
    flux_erg_s_cm2: Double,
    luminosity_distance_mpc: Double,
    redshift: Double,
    photon_index: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.xray_luminosity_erg_s(flux_erg_s_cm2, luminosity_distance_mpc, redshift, photon_index, settings)

/**
 * The 2-10 keV luminosity in erg/s from a flux in erg/s/cm^2, a distance in Mpc, a redshift and a photon index.
 *
 * Source: record see spec/functions/xray_luminosity_erg_s.yaml.
 *
 * @param flux_erg_s_cm2 the number with its standard deviation (see the name for the unit)
 * @param luminosity_distance_mpc the number with its standard deviation (see the name for the unit)
 * @param redshift the number with its standard deviation (see the name for the unit)
 * @param photon_index the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun xray_luminosity_erg_s_u(
    flux_erg_s_cm2: Measured,
    luminosity_distance_mpc: Measured,
    redshift: Measured,
    photon_index: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.xray_luminosity_erg_s_u(flux_erg_s_cm2, luminosity_distance_mpc, redshift, photon_index, settings)

/**
 * The 2-10 keV luminosity in erg/s from a flux in erg/s/cm^2, a distance in Mpc, a redshift and a photon index.
 *
 * Source: record see spec/functions/xray_luminosity_erg_s.yaml.
 *
 * @param flux_erg_s_cm2 the number with its standard deviation (see the name for the unit)
 * @param luminosity_distance_mpc the number with its standard deviation (see the name for the unit)
 * @param redshift the number with its standard deviation (see the name for the unit)
 * @param photon_index the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun xray_luminosity_erg_s_propagate(
    flux_erg_s_cm2: Measured,
    luminosity_distance_mpc: Measured,
    redshift: Measured,
    photon_index: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.xray_luminosity_erg_s_propagate(flux_erg_s_cm2, luminosity_distance_mpc, redshift, photon_index, correlation, settings)

/**
 * The log 2-10 keV luminosity in erg/s from the log luminosity at 12 um in erg/s.
 *
 * Source: record see spec/functions/log_luminosity_2_10_kev_from_mir_erg_s.yaml.
 *
 * @param log_luminosity_12um_erg_s the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun log_luminosity_2_10_kev_from_mir_erg_s(
    log_luminosity_12um_erg_s: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.log_luminosity_2_10_kev_from_mir_erg_s(log_luminosity_12um_erg_s, settings)

/**
 * The log 2-10 keV luminosity in erg/s from the log luminosity at 12 um in erg/s.
 *
 * Source: record see spec/functions/log_luminosity_2_10_kev_from_mir_erg_s.yaml.
 *
 * @param log_luminosity_12um_erg_s the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun log_luminosity_2_10_kev_from_mir_erg_s_u(
    log_luminosity_12um_erg_s: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.log_luminosity_2_10_kev_from_mir_erg_s_u(log_luminosity_12um_erg_s, settings)

/**
 * The log 2-10 keV luminosity in erg/s from the log luminosity at 12 um in erg/s.
 *
 * Source: record see spec/functions/log_luminosity_2_10_kev_from_mir_erg_s.yaml.
 *
 * @param log_luminosity_12um_erg_s the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun log_luminosity_2_10_kev_from_mir_erg_s_propagate(
    log_luminosity_12um_erg_s: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.log_luminosity_2_10_kev_from_mir_erg_s_propagate(log_luminosity_12um_erg_s, correlation, settings)

/**
 * The radio luminosity in W/Hz from a flux density in Jy, a distance in Mpc, a redshift and a spectral index.
 *
 * Source: record see spec/functions/radio_luminosity_w_hz.yaml.
 *
 * @param flux_density_jy the argument (see the name for the unit)
 * @param luminosity_distance_mpc the argument (see the name for the unit)
 * @param redshift the argument (see the name for the unit)
 * @param spectral_index the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun radio_luminosity_w_hz(
    flux_density_jy: Double,
    luminosity_distance_mpc: Double,
    redshift: Double,
    spectral_index: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.radio_luminosity_w_hz(flux_density_jy, luminosity_distance_mpc, redshift, spectral_index, settings)

/**
 * The radio luminosity in W/Hz from a flux density in Jy, a distance in Mpc, a redshift and a spectral index.
 *
 * Source: record see spec/functions/radio_luminosity_w_hz.yaml.
 *
 * @param flux_density_jy the number with its standard deviation (see the name for the unit)
 * @param luminosity_distance_mpc the number with its standard deviation (see the name for the unit)
 * @param redshift the number with its standard deviation (see the name for the unit)
 * @param spectral_index the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun radio_luminosity_w_hz_u(
    flux_density_jy: Measured,
    luminosity_distance_mpc: Measured,
    redshift: Measured,
    spectral_index: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.radio_luminosity_w_hz_u(flux_density_jy, luminosity_distance_mpc, redshift, spectral_index, settings)

/**
 * The radio luminosity in W/Hz from a flux density in Jy, a distance in Mpc, a redshift and a spectral index.
 *
 * Source: record see spec/functions/radio_luminosity_w_hz.yaml.
 *
 * @param flux_density_jy the number with its standard deviation (see the name for the unit)
 * @param luminosity_distance_mpc the number with its standard deviation (see the name for the unit)
 * @param redshift the number with its standard deviation (see the name for the unit)
 * @param spectral_index the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun radio_luminosity_w_hz_propagate(
    flux_density_jy: Measured,
    luminosity_distance_mpc: Measured,
    redshift: Measured,
    spectral_index: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.radio_luminosity_w_hz_propagate(flux_density_jy, luminosity_distance_mpc, redshift, spectral_index, correlation, settings)

/**
 * The radio loudness from the radio flux density in Jy at a frequency in GHz and the flux density at 2500 Angstrom in Jy.
 *
 * Source: record see spec/functions/radio_loudness.yaml.
 *
 * @param flux_density_radio_jy the argument (see the name for the unit)
 * @param frequency_ghz the argument (see the name for the unit)
 * @param redshift the argument (see the name for the unit)
 * @param spectral_index the argument (see the name for the unit)
 * @param flux_density_2500_jy the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun radio_loudness(
    flux_density_radio_jy: Double,
    frequency_ghz: Double,
    redshift: Double,
    spectral_index: Double,
    flux_density_2500_jy: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.radio_loudness(flux_density_radio_jy, frequency_ghz, redshift, spectral_index, flux_density_2500_jy, settings)

/**
 * The radio loudness from the radio flux density in Jy at a frequency in GHz and the flux density at 2500 Angstrom in Jy.
 *
 * Source: record see spec/functions/radio_loudness.yaml.
 *
 * @param flux_density_radio_jy the number with its standard deviation (see the name for the unit)
 * @param frequency_ghz the number with its standard deviation (see the name for the unit)
 * @param redshift the number with its standard deviation (see the name for the unit)
 * @param spectral_index the number with its standard deviation (see the name for the unit)
 * @param flux_density_2500_jy the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun radio_loudness_u(
    flux_density_radio_jy: Measured,
    frequency_ghz: Measured,
    redshift: Measured,
    spectral_index: Measured,
    flux_density_2500_jy: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.radio_loudness_u(flux_density_radio_jy, frequency_ghz, redshift, spectral_index, flux_density_2500_jy, settings)

/**
 * The radio loudness from the radio flux density in Jy at a frequency in GHz and the flux density at 2500 Angstrom in Jy.
 *
 * Source: record see spec/functions/radio_loudness.yaml.
 *
 * @param flux_density_radio_jy the number with its standard deviation (see the name for the unit)
 * @param frequency_ghz the number with its standard deviation (see the name for the unit)
 * @param redshift the number with its standard deviation (see the name for the unit)
 * @param spectral_index the number with its standard deviation (see the name for the unit)
 * @param flux_density_2500_jy the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun radio_loudness_propagate(
    flux_density_radio_jy: Measured,
    frequency_ghz: Measured,
    redshift: Measured,
    spectral_index: Measured,
    flux_density_2500_jy: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.radio_loudness_propagate(flux_density_radio_jy, frequency_ghz, redshift, spectral_index, flux_density_2500_jy, correlation, settings)

/**
 * The log radio core luminosity in erg/s from the log 2-10 keV luminosity in erg/s and the log mass in solar masses.
 *
 * Source: record see spec/functions/log_radio_core_luminosity_erg_s.yaml.
 *
 * @param log_luminosity_2_10_kev_erg_s the argument (see the name for the unit)
 * @param log_mass_msun the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun log_radio_core_luminosity_erg_s(
    log_luminosity_2_10_kev_erg_s: Double,
    log_mass_msun: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.log_radio_core_luminosity_erg_s(log_luminosity_2_10_kev_erg_s, log_mass_msun, settings)

/**
 * The log radio core luminosity in erg/s from the log 2-10 keV luminosity in erg/s and the log mass in solar masses.
 *
 * Source: record see spec/functions/log_radio_core_luminosity_erg_s.yaml.
 *
 * @param log_luminosity_2_10_kev_erg_s the number with its standard deviation (see the name for the unit)
 * @param log_mass_msun the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun log_radio_core_luminosity_erg_s_u(
    log_luminosity_2_10_kev_erg_s: Measured,
    log_mass_msun: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.log_radio_core_luminosity_erg_s_u(log_luminosity_2_10_kev_erg_s, log_mass_msun, settings)

/**
 * The log radio core luminosity in erg/s from the log 2-10 keV luminosity in erg/s and the log mass in solar masses.
 *
 * Source: record see spec/functions/log_radio_core_luminosity_erg_s.yaml.
 *
 * @param log_luminosity_2_10_kev_erg_s the number with its standard deviation (see the name for the unit)
 * @param log_mass_msun the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun log_radio_core_luminosity_erg_s_propagate(
    log_luminosity_2_10_kev_erg_s: Measured,
    log_mass_msun: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.log_radio_core_luminosity_erg_s_propagate(log_luminosity_2_10_kev_erg_s, log_mass_msun, correlation, settings)

/**
 * The log radio core luminosity in erg/s from the log 2-10 keV luminosity in erg/s and the log mass in solar masses.
 *
 * Source: record see spec/functions/log_radio_core_luminosity_erg_s.yaml.
 *
 * @param log_luminosity_2_10_kev_erg_s the number with its standard deviation (see the name for the unit)
 * @param log_mass_msun the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the three parts of the uncertainty and their total
 */
fun log_radio_core_luminosity_erg_s_budget(
    log_luminosity_2_10_kev_erg_s: Measured,
    log_mass_msun: Measured,
    settings: Settings = Settings.defaults(),
): Budget =
    Agn.log_radio_core_luminosity_erg_s_budget(log_luminosity_2_10_kev_erg_s, log_mass_msun, settings)

/**
 * The log mass in solar masses from the fundamental plane.
 *
 * Source: record see spec/functions/log_mass_msun_from_fundamental_plane.yaml.
 *
 * @param log_radio_core_luminosity_erg_s the argument (see the name for the unit)
 * @param log_luminosity_2_10_kev_erg_s the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun log_mass_msun_from_fundamental_plane(
    log_radio_core_luminosity_erg_s: Double,
    log_luminosity_2_10_kev_erg_s: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.log_mass_msun_from_fundamental_plane(log_radio_core_luminosity_erg_s, log_luminosity_2_10_kev_erg_s, settings)

/**
 * The log mass in solar masses from the fundamental plane.
 *
 * Source: record see spec/functions/log_mass_msun_from_fundamental_plane.yaml.
 *
 * @param log_radio_core_luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @param log_luminosity_2_10_kev_erg_s the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun log_mass_msun_from_fundamental_plane_u(
    log_radio_core_luminosity_erg_s: Measured,
    log_luminosity_2_10_kev_erg_s: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.log_mass_msun_from_fundamental_plane_u(log_radio_core_luminosity_erg_s, log_luminosity_2_10_kev_erg_s, settings)

/**
 * The log mass in solar masses from the fundamental plane.
 *
 * Source: record see spec/functions/log_mass_msun_from_fundamental_plane.yaml.
 *
 * @param log_radio_core_luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @param log_luminosity_2_10_kev_erg_s the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun log_mass_msun_from_fundamental_plane_propagate(
    log_radio_core_luminosity_erg_s: Measured,
    log_luminosity_2_10_kev_erg_s: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.log_mass_msun_from_fundamental_plane_propagate(log_radio_core_luminosity_erg_s, log_luminosity_2_10_kev_erg_s, correlation, settings)

/**
 * The log mass in solar masses from the fundamental plane.
 *
 * Source: record see spec/functions/log_mass_msun_from_fundamental_plane.yaml.
 *
 * @param log_radio_core_luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @param log_luminosity_2_10_kev_erg_s the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the three parts of the uncertainty and their total
 */
fun log_mass_msun_from_fundamental_plane_budget(
    log_radio_core_luminosity_erg_s: Measured,
    log_luminosity_2_10_kev_erg_s: Measured,
    settings: Settings = Settings.defaults(),
): Budget =
    Agn.log_mass_msun_from_fundamental_plane_budget(log_radio_core_luminosity_erg_s, log_luminosity_2_10_kev_erg_s, settings)

/**
 * The log mass in solar masses of a virial set (key, for example 'vp06_hbeta_fwhm_l5100'), a line width in km/s and a luminosity in erg/s.
 *
 * Source: record see spec/functions/virial_log_mass_msun.yaml.
 *
 * @param setKey the key of the calibration set
 * @param line_width_km_s the argument (see the name for the unit)
 * @param luminosity_erg_s the argument (see the name for the unit)
 * @return the result
 */
fun virial_log_mass_msun(
    setKey: String,
    line_width_km_s: Double,
    luminosity_erg_s: Double,
): Double =
    Agn.virial_log_mass_msun(setKey, line_width_km_s, luminosity_erg_s)

/**
 * The log mass in solar masses of a virial set (key, for example 'vp06_hbeta_fwhm_l5100'), a line width in km/s and a luminosity in erg/s.
 *
 * Source: record see spec/functions/virial_log_mass_msun.yaml.
 *
 * @param setKey the key of the calibration set
 * @param line_width_km_s the number with its standard deviation (see the name for the unit)
 * @param luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @return the value, the standard deviation and a warning (or null)
 */
fun virial_log_mass_msun_u(
    setKey: String,
    line_width_km_s: Measured,
    luminosity_erg_s: Measured,
): Uncertain =
    Agn.virial_log_mass_msun_u(setKey, line_width_km_s, luminosity_erg_s)

/**
 * The log mass in solar masses of a virial set (key, for example 'vp06_hbeta_fwhm_l5100'), a line width in km/s and a luminosity in erg/s.
 *
 * Source: record see spec/functions/virial_log_mass_msun.yaml.
 *
 * @param setKey the key of the calibration set
 * @param line_width_km_s the number with its standard deviation (see the name for the unit)
 * @param luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @return the value, the standard deviation and a warning (or null)
 */
fun virial_log_mass_msun_propagate(
    setKey: String,
    line_width_km_s: Measured,
    luminosity_erg_s: Measured,
    correlation: Array<DoubleArray>,
): Uncertain =
    Agn.virial_log_mass_msun_propagate(setKey, line_width_km_s, luminosity_erg_s, correlation)

/**
 * The log mass in solar masses of a virial set (key, for example 'vp06_hbeta_fwhm_l5100'), a line width in km/s and a luminosity in erg/s.
 *
 * Source: record see spec/functions/virial_log_mass_msun.yaml.
 *
 * @param setKey the key of the calibration set
 * @param line_width_km_s the number with its standard deviation (see the name for the unit)
 * @param luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @return the three parts of the uncertainty and their total
 */
fun virial_log_mass_msun_budget(
    setKey: String,
    line_width_km_s: Measured,
    luminosity_erg_s: Measured,
): Budget =
    Agn.virial_log_mass_msun_budget(setKey, line_width_km_s, luminosity_erg_s)

/**
 * The log radius in light days of a radius-luminosity set (key, for example 'bentz13_rl_all') and a luminosity in erg/s.
 *
 * Source: record see spec/functions/radius_luminosity_log_radius_light_days.yaml.
 *
 * @param setKey the key of the calibration set
 * @param luminosity_erg_s the argument (see the name for the unit)
 * @return the result
 */
fun radius_luminosity_log_radius_light_days(setKey: String, luminosity_erg_s: Double): Double =
    Agn.radius_luminosity_log_radius_light_days(setKey, luminosity_erg_s)

/**
 * The log radius in light days of a radius-luminosity set (key, for example 'bentz13_rl_all') and a luminosity in erg/s.
 *
 * Source: record see spec/functions/radius_luminosity_log_radius_light_days.yaml.
 *
 * @param setKey the key of the calibration set
 * @param luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @return the value, the standard deviation and a warning (or null)
 */
fun radius_luminosity_log_radius_light_days_u(
    setKey: String,
    luminosity_erg_s: Measured,
): Uncertain =
    Agn.radius_luminosity_log_radius_light_days_u(setKey, luminosity_erg_s)

/**
 * The log radius in light days of a radius-luminosity set (key, for example 'bentz13_rl_all') and a luminosity in erg/s.
 *
 * Source: record see spec/functions/radius_luminosity_log_radius_light_days.yaml.
 *
 * @param setKey the key of the calibration set
 * @param luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @return the value, the standard deviation and a warning (or null)
 */
fun radius_luminosity_log_radius_light_days_propagate(
    setKey: String,
    luminosity_erg_s: Measured,
    correlation: Array<DoubleArray>,
): Uncertain =
    Agn.radius_luminosity_log_radius_light_days_propagate(setKey, luminosity_erg_s, correlation)

/**
 * The log radius in light days of a radius-luminosity set (key, for example 'bentz13_rl_all') and a luminosity in erg/s.
 *
 * Source: record see spec/functions/radius_luminosity_log_radius_light_days.yaml.
 *
 * @param setKey the key of the calibration set
 * @param luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @return the three parts of the uncertainty and their total
 */
fun radius_luminosity_log_radius_light_days_budget(
    setKey: String,
    luminosity_erg_s: Measured,
): Budget =
    Agn.radius_luminosity_log_radius_light_days_budget(setKey, luminosity_erg_s)

/**
 * The bolometric luminosity in erg/s with a constant correction set (key, for example 'heckman04_oiii').
 *
 * Source: record see spec/functions/bolometric_luminosity_constant_erg_s.yaml.
 *
 * @param setKey the key of the calibration set
 * @param luminosity_erg_s the argument (see the name for the unit)
 * @return the result
 */
fun bolometric_luminosity_constant_erg_s(setKey: String, luminosity_erg_s: Double): Double =
    Agn.bolometric_luminosity_constant_erg_s(setKey, luminosity_erg_s)

/**
 * The bolometric luminosity in erg/s with a constant correction set (key, for example 'heckman04_oiii').
 *
 * Source: record see spec/functions/bolometric_luminosity_constant_erg_s.yaml.
 *
 * @param setKey the key of the calibration set
 * @param luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @return the value, the standard deviation and a warning (or null)
 */
fun bolometric_luminosity_constant_erg_s_u(setKey: String, luminosity_erg_s: Measured): Uncertain =
    Agn.bolometric_luminosity_constant_erg_s_u(setKey, luminosity_erg_s)

/**
 * The bolometric luminosity in erg/s with a constant correction set (key, for example 'heckman04_oiii').
 *
 * Source: record see spec/functions/bolometric_luminosity_constant_erg_s.yaml.
 *
 * @param setKey the key of the calibration set
 * @param luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @return the value, the standard deviation and a warning (or null)
 */
fun bolometric_luminosity_constant_erg_s_propagate(
    setKey: String,
    luminosity_erg_s: Measured,
    correlation: Array<DoubleArray>,
): Uncertain =
    Agn.bolometric_luminosity_constant_erg_s_propagate(setKey, luminosity_erg_s, correlation)

/**
 * The bolometric luminosity in erg/s with a constant correction set (key, for example 'heckman04_oiii').
 *
 * Source: record see spec/functions/bolometric_luminosity_constant_erg_s.yaml.
 *
 * @param setKey the key of the calibration set
 * @param luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @return the three parts of the uncertainty and their total
 */
fun bolometric_luminosity_constant_erg_s_budget(
    setKey: String,
    luminosity_erg_s: Measured,
): Budget =
    Agn.bolometric_luminosity_constant_erg_s_budget(setKey, luminosity_erg_s)

/**
 * The bolometric luminosity in erg/s with a power law correction set (key, for example 'netzer19_5100').
 *
 * Source: record see spec/functions/bolometric_luminosity_power_law_erg_s.yaml.
 *
 * @param setKey the key of the calibration set
 * @param luminosity_erg_s the argument (see the name for the unit)
 * @return the result
 */
fun bolometric_luminosity_power_law_erg_s(setKey: String, luminosity_erg_s: Double): Double =
    Agn.bolometric_luminosity_power_law_erg_s(setKey, luminosity_erg_s)

/**
 * The bolometric luminosity in erg/s with a power law correction set (key, for example 'netzer19_5100').
 *
 * Source: record see spec/functions/bolometric_luminosity_power_law_erg_s.yaml.
 *
 * @param setKey the key of the calibration set
 * @param luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @return the value, the standard deviation and a warning (or null)
 */
fun bolometric_luminosity_power_law_erg_s_u(setKey: String, luminosity_erg_s: Measured): Uncertain =
    Agn.bolometric_luminosity_power_law_erg_s_u(setKey, luminosity_erg_s)

/**
 * The bolometric luminosity in erg/s with a power law correction set (key, for example 'netzer19_5100').
 *
 * Source: record see spec/functions/bolometric_luminosity_power_law_erg_s.yaml.
 *
 * @param setKey the key of the calibration set
 * @param luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @return the value, the standard deviation and a warning (or null)
 */
fun bolometric_luminosity_power_law_erg_s_propagate(
    setKey: String,
    luminosity_erg_s: Measured,
    correlation: Array<DoubleArray>,
): Uncertain =
    Agn.bolometric_luminosity_power_law_erg_s_propagate(setKey, luminosity_erg_s, correlation)

/**
 * The log cavity power in erg/s of a log linear set (key 'cavagnolo10_14' or 'cavagnolo10_200_400') and a log radio luminosity in erg/s.
 *
 * Source: record see spec/functions/log_cavity_power_erg_s.yaml.
 *
 * @param setKey the key of the calibration set
 * @param log_radio_luminosity_erg_s the argument (see the name for the unit)
 * @return the result
 */
fun log_cavity_power_erg_s(setKey: String, log_radio_luminosity_erg_s: Double): Double =
    Agn.log_cavity_power_erg_s(setKey, log_radio_luminosity_erg_s)

/**
 * The log cavity power in erg/s of a log linear set (key 'cavagnolo10_14' or 'cavagnolo10_200_400') and a log radio luminosity in erg/s.
 *
 * Source: record see spec/functions/log_cavity_power_erg_s.yaml.
 *
 * @param setKey the key of the calibration set
 * @param log_radio_luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @return the value, the standard deviation and a warning (or null)
 */
fun log_cavity_power_erg_s_u(setKey: String, log_radio_luminosity_erg_s: Measured): Uncertain =
    Agn.log_cavity_power_erg_s_u(setKey, log_radio_luminosity_erg_s)

/**
 * The log cavity power in erg/s of a log linear set (key 'cavagnolo10_14' or 'cavagnolo10_200_400') and a log radio luminosity in erg/s.
 *
 * Source: record see spec/functions/log_cavity_power_erg_s.yaml.
 *
 * @param setKey the key of the calibration set
 * @param log_radio_luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @return the value, the standard deviation and a warning (or null)
 */
fun log_cavity_power_erg_s_propagate(
    setKey: String,
    log_radio_luminosity_erg_s: Measured,
    correlation: Array<DoubleArray>,
): Uncertain =
    Agn.log_cavity_power_erg_s_propagate(setKey, log_radio_luminosity_erg_s, correlation)

/**
 * The log cavity power in erg/s of a log linear set (key 'cavagnolo10_14' or 'cavagnolo10_200_400') and a log radio luminosity in erg/s.
 *
 * Source: record see spec/functions/log_cavity_power_erg_s.yaml.
 *
 * @param setKey the key of the calibration set
 * @param log_radio_luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @return the three parts of the uncertainty and their total
 */
fun log_cavity_power_erg_s_budget(setKey: String, log_radio_luminosity_erg_s: Measured): Budget =
    Agn.log_cavity_power_erg_s_budget(setKey, log_radio_luminosity_erg_s)

/**
 * The log mass in solar masses from the velocity dispersion in km/s (default relation).
 *
 * Source: record see spec/functions/log_mass_msun_from_velocity_dispersion.yaml.
 *
 * @param velocity_dispersion_km_s the argument (see the name for the unit)
 * @return the result
 */
fun log_mass_msun_from_velocity_dispersion(velocity_dispersion_km_s: Double): Double =
    Agn.log_mass_msun_from_velocity_dispersion(velocity_dispersion_km_s)

/**
 * The log mass in solar masses from the bulge mass in solar masses (default relation).
 *
 * Source: record see spec/functions/log_mass_msun_from_bulge_mass.yaml.
 *
 * @param bulge_mass_msun the argument (see the name for the unit)
 * @return the result
 */
fun log_mass_msun_from_bulge_mass(bulge_mass_msun: Double): Double =
    Agn.log_mass_msun_from_bulge_mass(bulge_mass_msun)

/**
 * The log mass in solar masses from the K band bulge luminosity in solar luminosities (default relation).
 *
 * Source: record see spec/functions/log_mass_msun_from_bulge_luminosity_k.yaml.
 *
 * @param bulge_luminosity_k_lsun the argument (see the name for the unit)
 * @return the result
 */
fun log_mass_msun_from_bulge_luminosity_k(bulge_luminosity_k_lsun: Double): Double =
    Agn.log_mass_msun_from_bulge_luminosity_k(bulge_luminosity_k_lsun)

/**
 * The log mass in solar masses from the V band bulge luminosity in solar luminosities (default relation).
 *
 * Source: record see spec/functions/log_mass_msun_from_bulge_luminosity_v.yaml.
 *
 * @param bulge_luminosity_v_lsun the argument (see the name for the unit)
 * @return the result
 */
fun log_mass_msun_from_bulge_luminosity_v(bulge_luminosity_v_lsun: Double): Double =
    Agn.log_mass_msun_from_bulge_luminosity_v(bulge_luminosity_v_lsun)

/**
 * The log mass in solar masses from the stellar mass in solar masses (default relation).
 *
 * Source: record see spec/functions/log_mass_msun_from_stellar_mass.yaml.
 *
 * @param stellar_mass_msun the argument (see the name for the unit)
 * @return the result
 */
fun log_mass_msun_from_stellar_mass(stellar_mass_msun: Double): Double =
    Agn.log_mass_msun_from_stellar_mass(stellar_mass_msun)

/**
 * The radius in pc of the sphere of influence of a mass in solar masses and a dispersion in km/s.
 *
 * Source: record see spec/functions/sphere_of_influence_radius_pc.yaml.
 *
 * @param mass_msun the argument (see the name for the unit)
 * @param velocity_dispersion_km_s the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun sphere_of_influence_radius_pc(
    mass_msun: Double,
    velocity_dispersion_km_s: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.sphere_of_influence_radius_pc(mass_msun, velocity_dispersion_km_s, settings)

/**
 * The radius in pc of the sphere of influence of a mass in solar masses and a dispersion in km/s.
 *
 * Source: record see spec/functions/sphere_of_influence_radius_pc.yaml.
 *
 * @param mass_msun the number with its standard deviation (see the name for the unit)
 * @param velocity_dispersion_km_s the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun sphere_of_influence_radius_pc_u(
    mass_msun: Measured,
    velocity_dispersion_km_s: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.sphere_of_influence_radius_pc_u(mass_msun, velocity_dispersion_km_s, settings)

/**
 * The radius in pc of the sphere of influence of a mass in solar masses and a dispersion in km/s.
 *
 * Source: record see spec/functions/sphere_of_influence_radius_pc.yaml.
 *
 * @param mass_msun the number with its standard deviation (see the name for the unit)
 * @param velocity_dispersion_km_s the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun sphere_of_influence_radius_pc_propagate(
    mass_msun: Measured,
    velocity_dispersion_km_s: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.sphere_of_influence_radius_pc_propagate(mass_msun, velocity_dispersion_km_s, correlation, settings)

/**
 * The angle in arcsec of the sphere of influence at a distance in Mpc.
 *
 * Source: record see spec/functions/sphere_of_influence_angle_arcsec.yaml.
 *
 * @param mass_msun the argument (see the name for the unit)
 * @param velocity_dispersion_km_s the argument (see the name for the unit)
 * @param distance_mpc the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun sphere_of_influence_angle_arcsec(
    mass_msun: Double,
    velocity_dispersion_km_s: Double,
    distance_mpc: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.sphere_of_influence_angle_arcsec(mass_msun, velocity_dispersion_km_s, distance_mpc, settings)

/**
 * The angle in arcsec of the sphere of influence at a distance in Mpc.
 *
 * Source: record see spec/functions/sphere_of_influence_angle_arcsec.yaml.
 *
 * @param mass_msun the number with its standard deviation (see the name for the unit)
 * @param velocity_dispersion_km_s the number with its standard deviation (see the name for the unit)
 * @param distance_mpc the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun sphere_of_influence_angle_arcsec_u(
    mass_msun: Measured,
    velocity_dispersion_km_s: Measured,
    distance_mpc: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.sphere_of_influence_angle_arcsec_u(mass_msun, velocity_dispersion_km_s, distance_mpc, settings)

/**
 * The angle in arcsec of the sphere of influence at a distance in Mpc.
 *
 * Source: record see spec/functions/sphere_of_influence_angle_arcsec.yaml.
 *
 * @param mass_msun the number with its standard deviation (see the name for the unit)
 * @param velocity_dispersion_km_s the number with its standard deviation (see the name for the unit)
 * @param distance_mpc the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun sphere_of_influence_angle_arcsec_propagate(
    mass_msun: Measured,
    velocity_dispersion_km_s: Measured,
    distance_mpc: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.sphere_of_influence_angle_arcsec_propagate(mass_msun, velocity_dispersion_km_s, distance_mpc, correlation, settings)

/**
 * The log mass in solar masses of a host scaling set (key, for example 'kh13_msigma') and the host property in the unit of the set.
 *
 * Source: record see spec/functions/host_log_mass_msun.yaml.
 *
 * @param setKey the key of the calibration set
 * @param host_property the argument (see the name for the unit)
 * @return the result
 */
fun host_log_mass_msun(setKey: String, host_property: Double): Double =
    Agn.host_log_mass_msun(setKey, host_property)

/**
 * The log mass in solar masses of a host scaling set (key, for example 'kh13_msigma') and the host property in the unit of the set.
 *
 * Source: record see spec/functions/host_log_mass_msun.yaml.
 *
 * @param setKey the key of the calibration set
 * @param host_property the number with its standard deviation (see the name for the unit)
 * @return the value, the standard deviation and a warning (or null)
 */
fun host_log_mass_msun_u(setKey: String, host_property: Measured): Uncertain =
    Agn.host_log_mass_msun_u(setKey, host_property)

/**
 * The log mass in solar masses of a host scaling set (key, for example 'kh13_msigma') and the host property in the unit of the set.
 *
 * Source: record see spec/functions/host_log_mass_msun.yaml.
 *
 * @param setKey the key of the calibration set
 * @param host_property the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @return the value, the standard deviation and a warning (or null)
 */
fun host_log_mass_msun_propagate(
    setKey: String,
    host_property: Measured,
    correlation: Array<DoubleArray>,
): Uncertain =
    Agn.host_log_mass_msun_propagate(setKey, host_property, correlation)

/**
 * The log mass in solar masses of a host scaling set (key, for example 'kh13_msigma') and the host property in the unit of the set.
 *
 * Source: record see spec/functions/host_log_mass_msun.yaml.
 *
 * @param setKey the key of the calibration set
 * @param host_property the number with its standard deviation (see the name for the unit)
 * @return the three parts of the uncertainty and their total
 */
fun host_log_mass_msun_budget(setKey: String, host_property: Measured): Budget =
    Agn.host_log_mass_msun_budget(setKey, host_property)

/**
 * The log line ratio 'y' on a demarcation curve (key, for example 'ka03_sf_nii') at 'log_x'.
 *
 * Source: record see spec/functions/demarcation_log_ratio.yaml.
 *
 * @param setKey the key of the calibration set
 * @param log_x the argument (see the name for the unit)
 * @return the result
 */
fun demarcation_log_ratio(setKey: String, log_x: Double): Double =
    Agn.demarcation_log_ratio(setKey, log_x)

/**
 * The log line ratio 'y' on a demarcation curve (key, for example 'ka03_sf_nii') at 'log_x'.
 *
 * Source: record see spec/functions/demarcation_log_ratio.yaml.
 *
 * @param setKey the key of the calibration set
 * @param log_x the number with its standard deviation (see the name for the unit)
 * @return the value, the standard deviation and a warning (or null)
 */
fun demarcation_log_ratio_u(setKey: String, log_x: Measured): Uncertain =
    Agn.demarcation_log_ratio_u(setKey, log_x)

/**
 * The log line ratio 'y' on a demarcation curve (key, for example 'ka03_sf_nii') at 'log_x'.
 *
 * Source: record see spec/functions/demarcation_log_ratio.yaml.
 *
 * @param setKey the key of the calibration set
 * @param log_x the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @return the value, the standard deviation and a warning (or null)
 */
fun demarcation_log_ratio_propagate(
    setKey: String,
    log_x: Measured,
    correlation: Array<DoubleArray>,
): Uncertain =
    Agn.demarcation_log_ratio_propagate(setKey, log_x, correlation)

/**
 * The excess in dex of a point above a demarcation curve (key, for example 'ka03_sf_nii').
 *
 * Source: record see spec/functions/demarcation_excess_dex.yaml.
 *
 * @param setKey the key of the calibration set
 * @param log_x the argument (see the name for the unit)
 * @param log_y the argument (see the name for the unit)
 * @return the result
 */
fun demarcation_excess_dex(setKey: String, log_x: Double, log_y: Double): Double =
    Agn.demarcation_excess_dex(setKey, log_x, log_y)

/**
 * The excess in dex of a point above a demarcation curve (key, for example 'ka03_sf_nii').
 *
 * Source: record see spec/functions/demarcation_excess_dex.yaml.
 *
 * @param setKey the key of the calibration set
 * @param log_x the number with its standard deviation (see the name for the unit)
 * @param log_y the number with its standard deviation (see the name for the unit)
 * @return the value, the standard deviation and a warning (or null)
 */
fun demarcation_excess_dex_u(setKey: String, log_x: Measured, log_y: Measured): Uncertain =
    Agn.demarcation_excess_dex_u(setKey, log_x, log_y)

/**
 * The excess in dex of a point above a demarcation curve (key, for example 'ka03_sf_nii').
 *
 * Source: record see spec/functions/demarcation_excess_dex.yaml.
 *
 * @param setKey the key of the calibration set
 * @param log_x the number with its standard deviation (see the name for the unit)
 * @param log_y the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @return the value, the standard deviation and a warning (or null)
 */
fun demarcation_excess_dex_propagate(
    setKey: String,
    log_x: Measured,
    log_y: Measured,
    correlation: Array<DoubleArray>,
): Uncertain =
    Agn.demarcation_excess_dex_propagate(setKey, log_x, log_y, correlation)

/**
 * The class ('RM_AGN_CLASS_*') in the [N II] diagram.
 *
 * Source: record see spec/functions/nii_class.yaml.
 *
 * @param log_nii_ha the argument (see the name for the unit)
 * @param log_oiii_hb the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun nii_class(
    log_nii_ha: Double,
    log_oiii_hb: Double,
    settings: Settings = Settings.defaults(),
): AgnClass =
    Agn.nii_class(log_nii_ha, log_oiii_hb, settings)

/**
 * The class ('RM_AGN_CLASS_*') in the [S II] diagram.
 *
 * Source: record see spec/functions/sii_class.yaml.
 *
 * @param log_sii_ha the argument (see the name for the unit)
 * @param log_oiii_hb the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun sii_class(
    log_sii_ha: Double,
    log_oiii_hb: Double,
    settings: Settings = Settings.defaults(),
): AgnClass =
    Agn.sii_class(log_sii_ha, log_oiii_hb, settings)

/**
 * The class ('RM_AGN_CLASS_*') in the [O I] diagram.
 *
 * Source: record see spec/functions/oi_class.yaml.
 *
 * @param log_oi_ha the argument (see the name for the unit)
 * @param log_oiii_hb the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun oi_class(
    log_oi_ha: Double,
    log_oiii_hb: Double,
    settings: Settings = Settings.defaults(),
): AgnClass =
    Agn.oi_class(log_oi_ha, log_oiii_hb, settings)

/**
 * The class ('RM_AGN_CLASS_*') of the three diagrams together.
 *
 * Source: record see spec/functions/combined_class.yaml.
 *
 * @param log_nii_ha the argument (see the name for the unit)
 * @param log_sii_ha the argument (see the name for the unit)
 * @param log_oi_ha the argument (see the name for the unit)
 * @param log_oiii_hb the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun combined_class(
    log_nii_ha: Double,
    log_sii_ha: Double,
    log_oi_ha: Double,
    log_oiii_hb: Double,
    settings: Settings = Settings.defaults(),
): AgnClass =
    Agn.combined_class(log_nii_ha, log_sii_ha, log_oi_ha, log_oiii_hb, settings)

/**
 * The electron density in cm^-3 of a doublet ('RM_AGN_DOUBLET_*') and its line ratio.
 *
 * Source: record see spec/functions/electron_density_cm3.yaml.
 *
 * @param doublet the argument (see the name for the unit)
 * @param ratio the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun electron_density_cm3(
    doublet: Doublet,
    ratio: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.electron_density_cm3(doublet, ratio, settings)

/**
 * The electron density in cm^-3 of a doublet ('RM_AGN_DOUBLET_*') and its line ratio.
 *
 * Source: record see spec/functions/electron_density_cm3.yaml.
 *
 * @param doublet the argument (see the name for the unit)
 * @param ratio the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun electron_density_cm3_u(
    doublet: Doublet,
    ratio: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.electron_density_cm3_u(doublet, ratio, settings)

/**
 * The electron density in cm^-3 of a doublet ('RM_AGN_DOUBLET_*') and its line ratio.
 *
 * Source: record see spec/functions/electron_density_cm3.yaml.
 *
 * @param doublet the argument (see the name for the unit)
 * @param ratio the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun electron_density_cm3_propagate(
    doublet: Doublet,
    ratio: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.electron_density_cm3_propagate(doublet, ratio, correlation, settings)

/**
 * The [O III] electron temperature in K of the line ratio.
 *
 * Source: record see spec/functions/electron_temperature_oiii_k.yaml.
 *
 * @param ratio the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun electron_temperature_oiii_k(ratio: Double, settings: Settings = Settings.defaults()): Double =
    Agn.electron_temperature_oiii_k(ratio, settings)

/**
 * The [O III] electron temperature in K of the line ratio.
 *
 * Source: record see spec/functions/electron_temperature_oiii_k.yaml.
 *
 * @param ratio the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun electron_temperature_oiii_k_u(
    ratio: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.electron_temperature_oiii_k_u(ratio, settings)

/**
 * The [O III] electron temperature in K of the line ratio.
 *
 * Source: record see spec/functions/electron_temperature_oiii_k.yaml.
 *
 * @param ratio the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun electron_temperature_oiii_k_propagate(
    ratio: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.electron_temperature_oiii_k_propagate(ratio, correlation, settings)

/**
 * The maximum outflow velocity in km/s of a shift and a width in km/s.
 *
 * Result unit: km/s.
 * Formula: |shift| + outflow_velocity_sigma_factor sigma.
 * Source: record fiore17_vmax.
 *
 * @param velocity_shift_km_s the argument (see the name for the unit)
 * @param sigma_km_s the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun outflow_max_velocity_km_s(
    velocity_shift_km_s: Double,
    sigma_km_s: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.outflow_max_velocity_km_s(velocity_shift_km_s, sigma_km_s, settings)

/**
 * The maximum outflow velocity in km/s of a shift and a width in km/s.
 *
 * Result unit: km/s.
 * Formula: |shift| + outflow_velocity_sigma_factor sigma.
 * Source: record fiore17_vmax.
 *
 * @param velocity_shift_km_s the number with its standard deviation (see the name for the unit)
 * @param sigma_km_s the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun outflow_max_velocity_km_s_u(
    velocity_shift_km_s: Measured,
    sigma_km_s: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.outflow_max_velocity_km_s_u(velocity_shift_km_s, sigma_km_s, settings)

/**
 * The maximum outflow velocity in km/s of a shift and a width in km/s.
 *
 * Result unit: km/s.
 * Formula: |shift| + outflow_velocity_sigma_factor sigma.
 * Source: record fiore17_vmax.
 *
 * @param velocity_shift_km_s the number with its standard deviation (see the name for the unit)
 * @param sigma_km_s the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun outflow_max_velocity_km_s_propagate(
    velocity_shift_km_s: Measured,
    sigma_km_s: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.outflow_max_velocity_km_s_propagate(velocity_shift_km_s, sigma_km_s, correlation, settings)

/**
 * The ionised gas mass in solar masses from a Balmer line ('RM_AGN_GAS_LINE_*'), a luminosity in erg/s and a density in cm^-3.
 *
 * Result unit: Msun.
 * Formula: mass_msun C (L / luminosity_ref_erg_s) / (n / density_ref_cm3).
 * Source: record carniani15_mass_hbeta, fiore17_mass_hbeta, nesvadba17_mass_hbeta, nesvadba17_mass_halpha.
 *
 * @param line the argument (see the name for the unit)
 * @param luminosity_erg_s the argument (see the name for the unit)
 * @param density_cm3 the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun ionised_gas_mass_balmer_msun(
    line: Line,
    luminosity_erg_s: Double,
    density_cm3: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.ionised_gas_mass_balmer_msun(line, luminosity_erg_s, density_cm3, settings)

/**
 * The ionised gas mass in solar masses from a Balmer line ('RM_AGN_GAS_LINE_*'), a luminosity in erg/s and a density in cm^-3.
 *
 * Result unit: Msun.
 * Formula: mass_msun C (L / luminosity_ref_erg_s) / (n / density_ref_cm3).
 * Source: record carniani15_mass_hbeta, fiore17_mass_hbeta, nesvadba17_mass_hbeta, nesvadba17_mass_halpha.
 *
 * @param line the argument (see the name for the unit)
 * @param luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @param density_cm3 the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun ionised_gas_mass_balmer_msun_u(
    line: Line,
    luminosity_erg_s: Measured,
    density_cm3: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.ionised_gas_mass_balmer_msun_u(line, luminosity_erg_s, density_cm3, settings)

/**
 * The ionised gas mass in solar masses from a Balmer line ('RM_AGN_GAS_LINE_*'), a luminosity in erg/s and a density in cm^-3.
 *
 * Result unit: Msun.
 * Formula: mass_msun C (L / luminosity_ref_erg_s) / (n / density_ref_cm3).
 * Source: record carniani15_mass_hbeta, fiore17_mass_hbeta, nesvadba17_mass_hbeta, nesvadba17_mass_halpha.
 *
 * @param line the argument (see the name for the unit)
 * @param luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @param density_cm3 the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun ionised_gas_mass_balmer_msun_propagate(
    line: Line,
    luminosity_erg_s: Measured,
    density_cm3: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.ionised_gas_mass_balmer_msun_propagate(line, luminosity_erg_s, density_cm3, correlation, settings)

/**
 * The ionised gas mass in solar masses from [O III], a luminosity in erg/s, a density in cm^-3 and the log oxygen abundance to solar.
 *
 * Result unit: Msun.
 * Formula: mass_msun C (L / luminosity_ref_erg_s) / (n / density_ref_cm3) / 10^log_oxygen_to_solar.
 * Source: record carniani15_mass_oiii, fiore17_mass_oiii, canodiaz12_mass_oiii.
 *
 * @param luminosity_erg_s the argument (see the name for the unit)
 * @param density_cm3 the argument (see the name for the unit)
 * @param log_oxygen_to_solar the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun ionised_gas_mass_oiii_msun(
    luminosity_erg_s: Double,
    density_cm3: Double,
    log_oxygen_to_solar: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.ionised_gas_mass_oiii_msun(luminosity_erg_s, density_cm3, log_oxygen_to_solar, settings)

/**
 * The ionised gas mass in solar masses from [O III], a luminosity in erg/s, a density in cm^-3 and the log oxygen abundance to solar.
 *
 * Result unit: Msun.
 * Formula: mass_msun C (L / luminosity_ref_erg_s) / (n / density_ref_cm3) / 10^log_oxygen_to_solar.
 * Source: record carniani15_mass_oiii, fiore17_mass_oiii, canodiaz12_mass_oiii.
 *
 * @param luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @param density_cm3 the number with its standard deviation (see the name for the unit)
 * @param log_oxygen_to_solar the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun ionised_gas_mass_oiii_msun_u(
    luminosity_erg_s: Measured,
    density_cm3: Measured,
    log_oxygen_to_solar: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.ionised_gas_mass_oiii_msun_u(luminosity_erg_s, density_cm3, log_oxygen_to_solar, settings)

/**
 * The ionised gas mass in solar masses from [O III], a luminosity in erg/s, a density in cm^-3 and the log oxygen abundance to solar.
 *
 * Result unit: Msun.
 * Formula: mass_msun C (L / luminosity_ref_erg_s) / (n / density_ref_cm3) / 10^log_oxygen_to_solar.
 * Source: record carniani15_mass_oiii, fiore17_mass_oiii, canodiaz12_mass_oiii.
 *
 * @param luminosity_erg_s the number with its standard deviation (see the name for the unit)
 * @param density_cm3 the number with its standard deviation (see the name for the unit)
 * @param log_oxygen_to_solar the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun ionised_gas_mass_oiii_msun_propagate(
    luminosity_erg_s: Measured,
    density_cm3: Measured,
    log_oxygen_to_solar: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.ionised_gas_mass_oiii_msun_propagate(luminosity_erg_s, density_cm3, log_oxygen_to_solar, correlation, settings)

/**
 * The mass outflow rate in Msun/yr of a mass in solar masses, a velocity in km/s and a radius in kpc.
 *
 * Result unit: Msun/yr.
 * Formula: B M v / R with B = outflow_geometry_factor.
 * Source: record fiore17_rate, carniani15_rate_thin.
 *
 * @param mass_msun the argument (see the name for the unit)
 * @param velocity_km_s the argument (see the name for the unit)
 * @param radius_kpc the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun mass_outflow_rate_msun_yr(
    mass_msun: Double,
    velocity_km_s: Double,
    radius_kpc: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.mass_outflow_rate_msun_yr(mass_msun, velocity_km_s, radius_kpc, settings)

/**
 * The mass outflow rate in Msun/yr of a mass in solar masses, a velocity in km/s and a radius in kpc.
 *
 * Result unit: Msun/yr.
 * Formula: B M v / R with B = outflow_geometry_factor.
 * Source: record fiore17_rate, carniani15_rate_thin.
 *
 * @param mass_msun the number with its standard deviation (see the name for the unit)
 * @param velocity_km_s the number with its standard deviation (see the name for the unit)
 * @param radius_kpc the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun mass_outflow_rate_msun_yr_u(
    mass_msun: Measured,
    velocity_km_s: Measured,
    radius_kpc: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.mass_outflow_rate_msun_yr_u(mass_msun, velocity_km_s, radius_kpc, settings)

/**
 * The mass outflow rate in Msun/yr of a mass in solar masses, a velocity in km/s and a radius in kpc.
 *
 * Result unit: Msun/yr.
 * Formula: B M v / R with B = outflow_geometry_factor.
 * Source: record fiore17_rate, carniani15_rate_thin.
 *
 * @param mass_msun the number with its standard deviation (see the name for the unit)
 * @param velocity_km_s the number with its standard deviation (see the name for the unit)
 * @param radius_kpc the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun mass_outflow_rate_msun_yr_propagate(
    mass_msun: Measured,
    velocity_km_s: Measured,
    radius_kpc: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.mass_outflow_rate_msun_yr_propagate(mass_msun, velocity_km_s, radius_kpc, correlation, settings)

/**
 * The kinetic power in erg/s of an outflow of a rate in Msun/yr, a velocity and a width in km/s.
 *
 * Result unit: erg/s.
 * Formula: (Mdot / 2)(v^2 + 3 sigma^2), derived.
 * Source: record none (derived).
 *
 * @param mass_rate_msun_yr the argument (see the name for the unit)
 * @param velocity_km_s the argument (see the name for the unit)
 * @param sigma_km_s the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun outflow_kinetic_power_erg_s(
    mass_rate_msun_yr: Double,
    velocity_km_s: Double,
    sigma_km_s: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.outflow_kinetic_power_erg_s(mass_rate_msun_yr, velocity_km_s, sigma_km_s, settings)

/**
 * The kinetic power in erg/s of an outflow of a rate in Msun/yr, a velocity and a width in km/s.
 *
 * Result unit: erg/s.
 * Formula: (Mdot / 2)(v^2 + 3 sigma^2), derived.
 * Source: record none (derived).
 *
 * @param mass_rate_msun_yr the number with its standard deviation (see the name for the unit)
 * @param velocity_km_s the number with its standard deviation (see the name for the unit)
 * @param sigma_km_s the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun outflow_kinetic_power_erg_s_u(
    mass_rate_msun_yr: Measured,
    velocity_km_s: Measured,
    sigma_km_s: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.outflow_kinetic_power_erg_s_u(mass_rate_msun_yr, velocity_km_s, sigma_km_s, settings)

/**
 * The kinetic power in erg/s of an outflow of a rate in Msun/yr, a velocity and a width in km/s.
 *
 * Result unit: erg/s.
 * Formula: (Mdot / 2)(v^2 + 3 sigma^2), derived.
 * Source: record none (derived).
 *
 * @param mass_rate_msun_yr the number with its standard deviation (see the name for the unit)
 * @param velocity_km_s the number with its standard deviation (see the name for the unit)
 * @param sigma_km_s the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun outflow_kinetic_power_erg_s_propagate(
    mass_rate_msun_yr: Measured,
    velocity_km_s: Measured,
    sigma_km_s: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.outflow_kinetic_power_erg_s_propagate(mass_rate_msun_yr, velocity_km_s, sigma_km_s, correlation, settings)

/**
 * The momentum rate in dyn of an outflow of a rate in Msun/yr and a velocity in km/s.
 *
 * Result unit: dyn.
 * Formula: Mdot v, derived.
 * Source: record none (derived).
 *
 * @param mass_rate_msun_yr the argument (see the name for the unit)
 * @param velocity_km_s the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun outflow_momentum_rate_dyn(
    mass_rate_msun_yr: Double,
    velocity_km_s: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.outflow_momentum_rate_dyn(mass_rate_msun_yr, velocity_km_s, settings)

/**
 * The momentum rate in dyn of an outflow of a rate in Msun/yr and a velocity in km/s.
 *
 * Result unit: dyn.
 * Formula: Mdot v, derived.
 * Source: record none (derived).
 *
 * @param mass_rate_msun_yr the number with its standard deviation (see the name for the unit)
 * @param velocity_km_s the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun outflow_momentum_rate_dyn_u(
    mass_rate_msun_yr: Measured,
    velocity_km_s: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.outflow_momentum_rate_dyn_u(mass_rate_msun_yr, velocity_km_s, settings)

/**
 * The momentum rate in dyn of an outflow of a rate in Msun/yr and a velocity in km/s.
 *
 * Result unit: dyn.
 * Formula: Mdot v, derived.
 * Source: record none (derived).
 *
 * @param mass_rate_msun_yr the number with its standard deviation (see the name for the unit)
 * @param velocity_km_s the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun outflow_momentum_rate_dyn_propagate(
    mass_rate_msun_yr: Measured,
    velocity_km_s: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.outflow_momentum_rate_dyn_propagate(mass_rate_msun_yr, velocity_km_s, correlation, settings)

/**
 * The double power law per dex of the log luminosity.
 *
 * Source: record see spec/functions/double_power_law_per_dex.yaml.
 *
 * @param log_luminosity the argument (see the name for the unit)
 * @param log_luminosity_star the argument (see the name for the unit)
 * @param phi_star the argument (see the name for the unit)
 * @param gamma_1 the argument (see the name for the unit)
 * @param gamma_2 the argument (see the name for the unit)
 * @return the result
 */
fun double_power_law_per_dex(
    log_luminosity: Double,
    log_luminosity_star: Double,
    phi_star: Double,
    gamma_1: Double,
    gamma_2: Double,
): Double =
    Agn.double_power_law_per_dex(log_luminosity, log_luminosity_star, phi_star, gamma_1, gamma_2)

/**
 * The double power law per dex of the log luminosity.
 *
 * Source: record see spec/functions/double_power_law_per_dex.yaml.
 *
 * @param log_luminosity the number with its standard deviation (see the name for the unit)
 * @param log_luminosity_star the number with its standard deviation (see the name for the unit)
 * @param phi_star the number with its standard deviation (see the name for the unit)
 * @param gamma_1 the number with its standard deviation (see the name for the unit)
 * @param gamma_2 the number with its standard deviation (see the name for the unit)
 * @return the value, the standard deviation and a warning (or null)
 */
fun double_power_law_per_dex_u(
    log_luminosity: Measured,
    log_luminosity_star: Measured,
    phi_star: Measured,
    gamma_1: Measured,
    gamma_2: Measured,
): Uncertain =
    Agn.double_power_law_per_dex_u(log_luminosity, log_luminosity_star, phi_star, gamma_1, gamma_2)

/**
 * The double power law per dex of the log luminosity.
 *
 * Source: record see spec/functions/double_power_law_per_dex.yaml.
 *
 * @param log_luminosity the number with its standard deviation (see the name for the unit)
 * @param log_luminosity_star the number with its standard deviation (see the name for the unit)
 * @param phi_star the number with its standard deviation (see the name for the unit)
 * @param gamma_1 the number with its standard deviation (see the name for the unit)
 * @param gamma_2 the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @return the value, the standard deviation and a warning (or null)
 */
fun double_power_law_per_dex_propagate(
    log_luminosity: Measured,
    log_luminosity_star: Measured,
    phi_star: Measured,
    gamma_1: Measured,
    gamma_2: Measured,
    correlation: Array<DoubleArray>,
): Uncertain =
    Agn.double_power_law_per_dex_propagate(log_luminosity, log_luminosity_star, phi_star, gamma_1, gamma_2, correlation)

/**
 * The double power law per magnitude of the absolute magnitude.
 *
 * Source: record see spec/functions/double_power_law_per_mag.yaml.
 *
 * @param absolute_magnitude the argument (see the name for the unit)
 * @param magnitude_star the argument (see the name for the unit)
 * @param phi_star_per_mag the argument (see the name for the unit)
 * @param alpha the argument (see the name for the unit)
 * @param beta the argument (see the name for the unit)
 * @return the result
 */
fun double_power_law_per_mag(
    absolute_magnitude: Double,
    magnitude_star: Double,
    phi_star_per_mag: Double,
    alpha: Double,
    beta: Double,
): Double =
    Agn.double_power_law_per_mag(absolute_magnitude, magnitude_star, phi_star_per_mag, alpha, beta)

/**
 * The double power law per magnitude of the absolute magnitude.
 *
 * Source: record see spec/functions/double_power_law_per_mag.yaml.
 *
 * @param absolute_magnitude the number with its standard deviation (see the name for the unit)
 * @param magnitude_star the number with its standard deviation (see the name for the unit)
 * @param phi_star_per_mag the number with its standard deviation (see the name for the unit)
 * @param alpha the number with its standard deviation (see the name for the unit)
 * @param beta the number with its standard deviation (see the name for the unit)
 * @return the value, the standard deviation and a warning (or null)
 */
fun double_power_law_per_mag_u(
    absolute_magnitude: Measured,
    magnitude_star: Measured,
    phi_star_per_mag: Measured,
    alpha: Measured,
    beta: Measured,
): Uncertain =
    Agn.double_power_law_per_mag_u(absolute_magnitude, magnitude_star, phi_star_per_mag, alpha, beta)

/**
 * The double power law per magnitude of the absolute magnitude.
 *
 * Source: record see spec/functions/double_power_law_per_mag.yaml.
 *
 * @param absolute_magnitude the number with its standard deviation (see the name for the unit)
 * @param magnitude_star the number with its standard deviation (see the name for the unit)
 * @param phi_star_per_mag the number with its standard deviation (see the name for the unit)
 * @param alpha the number with its standard deviation (see the name for the unit)
 * @param beta the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @return the value, the standard deviation and a warning (or null)
 */
fun double_power_law_per_mag_propagate(
    absolute_magnitude: Measured,
    magnitude_star: Measured,
    phi_star_per_mag: Measured,
    alpha: Measured,
    beta: Measured,
    correlation: Array<DoubleArray>,
): Uncertain =
    Agn.double_power_law_per_mag_propagate(absolute_magnitude, magnitude_star, phi_star_per_mag, alpha, beta, correlation)

/**
 * The bolometric luminosity function per dex per Mpc^3 of a log luminosity in erg/s and a redshift.
 *
 * Source: record see spec/functions/bolometric_lf_per_dex_mpc3.yaml.
 *
 * @param log_luminosity_bol_erg_s the argument (see the name for the unit)
 * @param redshift the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun bolometric_lf_per_dex_mpc3(
    log_luminosity_bol_erg_s: Double,
    redshift: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.bolometric_lf_per_dex_mpc3(log_luminosity_bol_erg_s, redshift, settings)

/**
 * The bolometric luminosity function per dex per Mpc^3 of a log luminosity in erg/s and a redshift.
 *
 * Source: record see spec/functions/bolometric_lf_per_dex_mpc3.yaml.
 *
 * @param log_luminosity_bol_erg_s the number with its standard deviation (see the name for the unit)
 * @param redshift the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun bolometric_lf_per_dex_mpc3_u(
    log_luminosity_bol_erg_s: Measured,
    redshift: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.bolometric_lf_per_dex_mpc3_u(log_luminosity_bol_erg_s, redshift, settings)

/**
 * The bolometric luminosity function per dex per Mpc^3 of a log luminosity in erg/s and a redshift.
 *
 * Source: record see spec/functions/bolometric_lf_per_dex_mpc3.yaml.
 *
 * @param log_luminosity_bol_erg_s the number with its standard deviation (see the name for the unit)
 * @param redshift the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun bolometric_lf_per_dex_mpc3_propagate(
    log_luminosity_bol_erg_s: Measured,
    redshift: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.bolometric_lf_per_dex_mpc3_propagate(log_luminosity_bol_erg_s, redshift, correlation, settings)

/**
 * The X-ray luminosity function per dex per Mpc^3 of a log 2-10 keV luminosity in erg/s and a redshift.
 *
 * Source: record see spec/functions/xray_lf_per_dex_mpc3.yaml.
 *
 * @param log_luminosity_2_10_kev_erg_s the argument (see the name for the unit)
 * @param redshift the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun xray_lf_per_dex_mpc3(
    log_luminosity_2_10_kev_erg_s: Double,
    redshift: Double,
    settings: Settings = Settings.defaults(),
): Double =
    Agn.xray_lf_per_dex_mpc3(log_luminosity_2_10_kev_erg_s, redshift, settings)

/**
 * The X-ray luminosity function per dex per Mpc^3 of a log 2-10 keV luminosity in erg/s and a redshift.
 *
 * Source: record see spec/functions/xray_lf_per_dex_mpc3.yaml.
 *
 * @param log_luminosity_2_10_kev_erg_s the number with its standard deviation (see the name for the unit)
 * @param redshift the number with its standard deviation (see the name for the unit)
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun xray_lf_per_dex_mpc3_u(
    log_luminosity_2_10_kev_erg_s: Measured,
    redshift: Measured,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.xray_lf_per_dex_mpc3_u(log_luminosity_2_10_kev_erg_s, redshift, settings)

/**
 * The X-ray luminosity function per dex per Mpc^3 of a log 2-10 keV luminosity in erg/s and a redshift.
 *
 * Source: record see spec/functions/xray_lf_per_dex_mpc3.yaml.
 *
 * @param log_luminosity_2_10_kev_erg_s the number with its standard deviation (see the name for the unit)
 * @param redshift the number with its standard deviation (see the name for the unit)
 * @param correlation the correlation matrix of the numbers, one row for each number
 * @param settings the settings
 * @return the value, the standard deviation and a warning (or null)
 */
fun xray_lf_per_dex_mpc3_propagate(
    log_luminosity_2_10_kev_erg_s: Measured,
    redshift: Measured,
    correlation: Array<DoubleArray>,
    settings: Settings = Settings.defaults(),
): Uncertain =
    Agn.xray_lf_per_dex_mpc3_propagate(log_luminosity_2_10_kev_erg_s, redshift, correlation, settings)

/**
 * 1 when the four IRAC flux densities pass the AGN selection, else 0.
 *
 * Source: record see spec/functions/irac_agn_selected.yaml.
 *
 * @param flux_density_ch1 the argument (see the name for the unit)
 * @param flux_density_ch2 the argument (see the name for the unit)
 * @param flux_density_ch3 the argument (see the name for the unit)
 * @param flux_density_ch4 the argument (see the name for the unit)
 * @param settings the settings
 * @return the result
 */
fun irac_agn_selected(
    flux_density_ch1: Double,
    flux_density_ch2: Double,
    flux_density_ch3: Double,
    flux_density_ch4: Double,
    settings: Settings = Settings.defaults(),
): Boolean =
    Agn.irac_agn_selected(flux_density_ch1, flux_density_ch2, flux_density_ch3, flux_density_ch4, settings)

/**
 * For each element: the log mass in solar masses of a virial set (key), as 'rm_agn_virial_log_mass_msun'.
 * Writes every row; a failed row is NaN or AgnClass.NONE.
 * @throws AgnException on a native error; failedIndex() names the first failed row
 * @throws IllegalArgumentException when array lengths differ
 * @param set_key the input (see its name for the unit)
 * @param line_width_km_s the input (see its name for the unit)
 * @param luminosity_erg_s the input (see its name for the unit)
 * @param out_values caller-owned output, with the same length as each input array
 */
fun virial_log_mass_msun_batch(
    set_key: String,
    line_width_km_s: DoubleArray,
    luminosity_erg_s: DoubleArray,
    out_values: DoubleArray,
): Unit =
    Agn.virial_log_mass_msun_batch(set_key, line_width_km_s, luminosity_erg_s, out_values)

/**
 * For each element: the log mass in solar masses of the set of the settings block for a line, as 'rm_agn_single_epoch_log_mass_msun_with'.
 * Writes every row; a failed row is NaN or AgnClass.NONE.
 * @throws AgnException on a native error; failedIndex() names the first failed row
 * @throws IllegalArgumentException when array lengths differ
 * @param line the input (see its name for the unit)
 * @param line_width_km_s the input (see its name for the unit)
 * @param luminosity_erg_s the input (see its name for the unit)
 * @param out_values caller-owned output, with the same length as each input array
 * @param settings settings, or null for the settings of the process
 */
fun single_epoch_log_mass_msun_batch(
    line: Line,
    line_width_km_s: DoubleArray,
    luminosity_erg_s: DoubleArray,
    out_values: DoubleArray,
    settings: Settings = Settings.defaults(),
): Unit =
    Agn.single_epoch_log_mass_msun_batch(line, line_width_km_s, luminosity_erg_s, out_values, settings)

/**
 * For each element: the Eddington ratio of a bolometric luminosity in erg/s and a mass in solar masses.
 * Writes every row; a failed row is NaN or AgnClass.NONE.
 * @throws AgnException on a native error; failedIndex() names the first failed row
 * @throws IllegalArgumentException when array lengths differ
 * @param luminosity_bol_erg_s the input (see its name for the unit)
 * @param mass_msun the input (see its name for the unit)
 * @param out_values caller-owned output, with the same length as each input array
 * @param settings settings, or null for the settings of the process
 */
fun eddington_ratio_batch(
    luminosity_bol_erg_s: DoubleArray,
    mass_msun: DoubleArray,
    out_values: DoubleArray,
    settings: Settings = Settings.defaults(),
): Unit =
    Agn.eddington_ratio_batch(luminosity_bol_erg_s, mass_msun, out_values, settings)

/**
 * For each element: the bolometric luminosity in erg/s from 'lambda L_lambda' of a band ('RM_AGN_BAND_*').
 * Writes every row; a failed row is NaN or AgnClass.NONE.
 * @throws AgnException on a native error; failedIndex() names the first failed row
 * @throws IllegalArgumentException when array lengths differ
 * @param band the input (see its name for the unit)
 * @param luminosity_erg_s the input (see its name for the unit)
 * @param out_values caller-owned output, with the same length as each input array
 * @param settings settings, or null for the settings of the process
 */
fun bolometric_luminosity_continuum_erg_s_batch(
    band: Band,
    luminosity_erg_s: DoubleArray,
    out_values: DoubleArray,
    settings: Settings = Settings.defaults(),
): Unit =
    Agn.bolometric_luminosity_continuum_erg_s_batch(band, luminosity_erg_s, out_values, settings)

/**
 * For each element: the class ('RM_AGN_CLASS_*') in the [N II] diagram.
 * Writes every row; a failed row is NaN or AgnClass.NONE.
 * @throws AgnException on a native error; failedIndex() names the first failed row
 * @throws IllegalArgumentException when array lengths differ
 * @param log_nii_ha the input (see its name for the unit)
 * @param log_oiii_hb the input (see its name for the unit)
 * @param out_values caller-owned output, with the same length as each input array
 * @param settings settings, or null for the settings of the process
 */
fun nii_class_batch(
    log_nii_ha: DoubleArray,
    log_oiii_hb: DoubleArray,
    out_values: Array<AgnClass>,
    settings: Settings = Settings.defaults(),
): Unit =
    Agn.nii_class_batch(log_nii_ha, log_oiii_hb, out_values, settings)

/**
 * For each element: the class ('RM_AGN_CLASS_*') in the [S II] diagram.
 * Writes every row; a failed row is NaN or AgnClass.NONE.
 * @throws AgnException on a native error; failedIndex() names the first failed row
 * @throws IllegalArgumentException when array lengths differ
 * @param log_sii_ha the input (see its name for the unit)
 * @param log_oiii_hb the input (see its name for the unit)
 * @param out_values caller-owned output, with the same length as each input array
 * @param settings settings, or null for the settings of the process
 */
fun sii_class_batch(
    log_sii_ha: DoubleArray,
    log_oiii_hb: DoubleArray,
    out_values: Array<AgnClass>,
    settings: Settings = Settings.defaults(),
): Unit =
    Agn.sii_class_batch(log_sii_ha, log_oiii_hb, out_values, settings)

/**
 * For each element: the class ('RM_AGN_CLASS_*') in the [O I] diagram.
 * Writes every row; a failed row is NaN or AgnClass.NONE.
 * @throws AgnException on a native error; failedIndex() names the first failed row
 * @throws IllegalArgumentException when array lengths differ
 * @param log_oi_ha the input (see its name for the unit)
 * @param log_oiii_hb the input (see its name for the unit)
 * @param out_values caller-owned output, with the same length as each input array
 * @param settings settings, or null for the settings of the process
 */
fun oi_class_batch(
    log_oi_ha: DoubleArray,
    log_oiii_hb: DoubleArray,
    out_values: Array<AgnClass>,
    settings: Settings = Settings.defaults(),
): Unit =
    Agn.oi_class_batch(log_oi_ha, log_oiii_hb, out_values, settings)

/**
 * For each element: the double power law per dex; the four parameters are the same for the whole array.
 * Writes every row; a failed row is NaN or AgnClass.NONE.
 * @throws AgnException on a native error; failedIndex() names the first failed row
 * @throws IllegalArgumentException when array lengths differ
 * @param log_luminosity the input (see its name for the unit)
 * @param log_luminosity_star the input (see its name for the unit)
 * @param phi_star the input (see its name for the unit)
 * @param gamma_1 the input (see its name for the unit)
 * @param gamma_2 the input (see its name for the unit)
 * @param out_values caller-owned output, with the same length as each input array
 */
fun double_power_law_per_dex_batch(
    log_luminosity: DoubleArray,
    log_luminosity_star: Double,
    phi_star: Double,
    gamma_1: Double,
    gamma_2: Double,
    out_values: DoubleArray,
): Unit =
    Agn.double_power_law_per_dex_batch(log_luminosity, log_luminosity_star, phi_star, gamma_1, gamma_2, out_values)

/**
 * For each element: the double power law per magnitude; the four parameters are the same for the whole array.
 * Writes every row; a failed row is NaN or AgnClass.NONE.
 * @throws AgnException on a native error; failedIndex() names the first failed row
 * @throws IllegalArgumentException when array lengths differ
 * @param absolute_magnitude the input (see its name for the unit)
 * @param magnitude_star the input (see its name for the unit)
 * @param phi_star_per_mag the input (see its name for the unit)
 * @param alpha the input (see its name for the unit)
 * @param beta the input (see its name for the unit)
 * @param out_values caller-owned output, with the same length as each input array
 */
fun double_power_law_per_mag_batch(
    absolute_magnitude: DoubleArray,
    magnitude_star: Double,
    phi_star_per_mag: Double,
    alpha: Double,
    beta: Double,
    out_values: DoubleArray,
): Unit =
    Agn.double_power_law_per_mag_batch(absolute_magnitude, magnitude_star, phi_star_per_mag, alpha, beta, out_values)

/**
 * For each element: the bolometric quasar luminosity function per dex per Mpc^3 (log10 of erg/s and redshift).
 * Writes every row; a failed row is NaN or AgnClass.NONE.
 * @throws AgnException on a native error; failedIndex() names the first failed row
 * @throws IllegalArgumentException when array lengths differ
 * @param log_luminosity_bol_erg_s the input (see its name for the unit)
 * @param redshift the input (see its name for the unit)
 * @param out_values caller-owned output, with the same length as each input array
 * @param settings settings, or null for the settings of the process
 */
fun bolometric_lf_per_dex_mpc3_batch(
    log_luminosity_bol_erg_s: DoubleArray,
    redshift: DoubleArray,
    out_values: DoubleArray,
    settings: Settings = Settings.defaults(),
): Unit =
    Agn.bolometric_lf_per_dex_mpc3_batch(log_luminosity_bol_erg_s, redshift, out_values, settings)

/**
 * The velocities of a sampled line profile.
 *
 * @param velocityKmS the velocity of each sample in km/s, increasing
 * @param flux the flux of each sample
 * @return the velocities
 */
fun profile_velocities(velocityKmS: DoubleArray, flux: DoubleArray): AgnArrays.LineVelocities =
    AgnArrays.profile_velocities(velocityKmS, flux)

/**
 * The velocities of a sum of Gaussian components.
 *
 * @param components the components
 * @return the velocities
 */
fun gaussian_sum_velocities(
    components: Array<AgnArrays.GaussianComponent>,
): AgnArrays.LineVelocities =
    AgnArrays.gaussian_sum_velocities(components)

/**
 * The parameters of the magnitude form of a double power law.
 *
 * @param phiStarPerDex the normalisation for each dex
 * @param gamma1 the first slope
 * @param gamma2 the second slope
 * @return the parameters
 */
fun double_power_law_mag_parameters(
    phiStarPerDex: Double,
    gamma1: Double,
    gamma2: Double,
): AgnArrays.MagParameters =
    AgnArrays.double_power_law_mag_parameters(phiStarPerDex, gamma1, gamma2)

/**
 * The number density by the 1/Va method.
 *
 * @param accessibleVolumesMpc3 the accessible volume of each object in Mpc^3
 * @param binWidth the width of the bin
 * @return the density with its standard deviation
 */
fun one_over_va_density(accessibleVolumesMpc3: DoubleArray, binWidth: Double): Uncertain =
    AgnArrays.one_over_va_density(accessibleVolumesMpc3, binWidth)

/**
 * The number density of a bin from a count and the accessible volumes.
 *
 * @param count the number of objects
 * @param nodes the nodes of the bin
 * @param accessibleVolumesMpc3 the accessible volumes in Mpc^3
 * @return the density with its standard deviation
 */
fun binned_density(count: Long, nodes: DoubleArray, accessibleVolumesMpc3: DoubleArray): Uncertain =
    AgnArrays.binned_density(count, nodes, accessibleVolumesMpc3)
