// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
// The plain functions of all doubles, for the replay test.

package com.ricemath.agn.kotlin

/** A plain function: its name, whether it takes a set key, and the number of numbers. */
class PlainEntry(
    val name: String,
    val keyed: Boolean,
    val count: Int,
    val call: (String, DoubleArray) -> Double,
)

/** The plain functions. */
val plainTable: List<PlainEntry> = listOf(
    PlainEntry("rest_frame_lag_days", false, 2) { k, a -> rest_frame_lag_days(a[0], a[1]) },
    PlainEntry("power_law_band_ratio", false, 5) { k, a -> power_law_band_ratio(a[0], a[1], a[2], a[3], a[4]) },
    PlainEntry("virial_log_mass_msun", true, 2) { k, a -> virial_log_mass_msun(k, a[0], a[1]) },
    PlainEntry("radius_luminosity_log_radius_light_days", true, 1) { k, a -> radius_luminosity_log_radius_light_days(k, a[0]) },
    PlainEntry("bolometric_luminosity_constant_erg_s", true, 1) { k, a -> bolometric_luminosity_constant_erg_s(k, a[0]) },
    PlainEntry("bolometric_luminosity_power_law_erg_s", true, 1) { k, a -> bolometric_luminosity_power_law_erg_s(k, a[0]) },
    PlainEntry("log_cavity_power_erg_s", true, 1) { k, a -> log_cavity_power_erg_s(k, a[0]) },
    PlainEntry("log_mass_msun_from_velocity_dispersion", false, 1) { k, a -> log_mass_msun_from_velocity_dispersion(a[0]) },
    PlainEntry("log_mass_msun_from_bulge_mass", false, 1) { k, a -> log_mass_msun_from_bulge_mass(a[0]) },
    PlainEntry("log_mass_msun_from_bulge_luminosity_k", false, 1) { k, a -> log_mass_msun_from_bulge_luminosity_k(a[0]) },
    PlainEntry("log_mass_msun_from_bulge_luminosity_v", false, 1) { k, a -> log_mass_msun_from_bulge_luminosity_v(a[0]) },
    PlainEntry("log_mass_msun_from_stellar_mass", false, 1) { k, a -> log_mass_msun_from_stellar_mass(a[0]) },
    PlainEntry("host_log_mass_msun", true, 1) { k, a -> host_log_mass_msun(k, a[0]) },
    PlainEntry("demarcation_log_ratio", true, 1) { k, a -> demarcation_log_ratio(k, a[0]) },
    PlainEntry("demarcation_excess_dex", true, 2) { k, a -> demarcation_excess_dex(k, a[0], a[1]) },
    PlainEntry("double_power_law_per_dex", false, 5) { k, a -> double_power_law_per_dex(a[0], a[1], a[2], a[3], a[4]) },
    PlainEntry("double_power_law_per_mag", false, 5) { k, a -> double_power_law_per_mag(a[0], a[1], a[2], a[3], a[4]) },
)
