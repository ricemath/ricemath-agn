//! Edge sweeps in every scalar argument and representative slice elements.
use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_agn::{
    bolometric::*, diagnostics::*, eddington::*, lf::*, outflow::*, radio::*, scaling::*,
    settings::*, virial::*, xray::*, *,
};
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    f64::from_bits(1),
    -f64::from_bits(1),
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}
#[test]
fn scalar_edges_0() {
    sweep("eddington_luminosity_erg_s", [2.713e8], |[mass_msun]| {
        eddington_luminosity_erg_s(mass_msun)
    });
    sweep(
        "eddington_luminosity_erg_s_with",
        [2.713e8],
        |[mass_msun]| eddington_luminosity_erg_s_with(&Settings::DEFAULT, mass_msun),
    );
    sweep(
        "eddington_luminosity_opacity_erg_s",
        [2.713e8, 0.337],
        |[mass_msun, opacity_cm2_g]| eddington_luminosity_opacity_erg_s(mass_msun, opacity_cm2_g),
    );
    sweep(
        "eddington_luminosity_opacity_erg_s_with",
        [2.713e8, 0.337],
        |[mass_msun, opacity_cm2_g]| {
            eddington_luminosity_opacity_erg_s_with(&Settings::DEFAULT, mass_msun, opacity_cm2_g)
        },
    );
    sweep(
        "electron_scattering_opacity_cm2_g",
        [0.713],
        |[hydrogen_mass_fraction]| electron_scattering_opacity_cm2_g(hydrogen_mass_fraction),
    );
    sweep(
        "electron_scattering_opacity_cm2_g_with",
        [0.713],
        |[hydrogen_mass_fraction]| {
            electron_scattering_opacity_cm2_g_with(&Settings::DEFAULT, hydrogen_mass_fraction)
        },
    );
    sweep(
        "eddington_ratio",
        [2.713e45, 2.713e8],
        |[luminosity_bol_erg_s, mass_msun]| eddington_ratio(luminosity_bol_erg_s, mass_msun),
    );
    sweep(
        "eddington_ratio_with",
        [2.713e45, 2.713e8],
        |[luminosity_bol_erg_s, mass_msun]| {
            eddington_ratio_with(&Settings::DEFAULT, luminosity_bol_erg_s, mass_msun)
        },
    );
    sweep(
        "accretion_rate_msun_yr",
        [2.713e45],
        |[luminosity_bol_erg_s]| accretion_rate_msun_yr(luminosity_bol_erg_s),
    );
    sweep(
        "accretion_rate_msun_yr_with",
        [2.713e45],
        |[luminosity_bol_erg_s]| {
            accretion_rate_msun_yr_with(&Settings::DEFAULT, luminosity_bol_erg_s)
        },
    );
    sweep(
        "eddington_accretion_rate_msun_yr",
        [2.713e8],
        |[mass_msun]| eddington_accretion_rate_msun_yr(mass_msun),
    );
    sweep(
        "eddington_accretion_rate_msun_yr_with",
        [2.713e8],
        |[mass_msun]| eddington_accretion_rate_msun_yr_with(&Settings::DEFAULT, mass_msun),
    );
    sweep("salpeter_time_yr", [0.371], |[eddington_ratio]| {
        salpeter_time_yr(eddington_ratio)
    });
    sweep("salpeter_time_yr_with", [0.371], |[eddington_ratio]| {
        salpeter_time_yr_with(&Settings::DEFAULT, eddington_ratio)
    });
    sweep(
        "mass_after_growth_msun",
        [2.713e8, 0.371, 2.713e6],
        |[mass_msun, eddington_ratio, time_yr]| {
            mass_after_growth_msun(mass_msun, eddington_ratio, time_yr)
        },
    );
}
#[test]
fn scalar_edges_1() {
    sweep(
        "mass_after_growth_msun_with",
        [2.713e8, 0.371, 2.713e6],
        |[mass_msun, eddington_ratio, time_yr]| {
            mass_after_growth_msun_with(&Settings::DEFAULT, mass_msun, eddington_ratio, time_yr)
        },
    );
    sweep(
        "accretion_rate_thin_disc_msun_yr",
        [2.713e44, 2.713e8, 0.713],
        |[luminosity_opt_erg_s, mass_msun, cos_inclination]| {
            accretion_rate_thin_disc_msun_yr(luminosity_opt_erg_s, mass_msun, cos_inclination)
        },
    );
    sweep(
        "accretion_rate_thin_disc_msun_yr_with",
        [2.713e44, 2.713e8, 0.713],
        |[luminosity_opt_erg_s, mass_msun, cos_inclination]| {
            accretion_rate_thin_disc_msun_yr_with(
                &Settings::DEFAULT,
                luminosity_opt_erg_s,
                mass_msun,
                cos_inclination,
            )
        },
    );
    sweep(
        "dimensionless_accretion_rate_thin_disc",
        [2.713e44, 2.713e8, 0.713],
        |[luminosity_5100_erg_s, mass_msun, cos_inclination]| {
            dimensionless_accretion_rate_thin_disc(
                luminosity_5100_erg_s,
                mass_msun,
                cos_inclination,
            )
        },
    );
    sweep(
        "dimensionless_accretion_rate_thin_disc_with",
        [2.713e44, 2.713e8, 0.713],
        |[luminosity_5100_erg_s, mass_msun, cos_inclination]| {
            dimensionless_accretion_rate_thin_disc_with(
                &Settings::DEFAULT,
                luminosity_5100_erg_s,
                mass_msun,
                cos_inclination,
            )
        },
    );
    sweep(
        "rest_frame_lag_days",
        [27.13, 0.713],
        |[lag_observed_days, redshift]| rest_frame_lag_days(lag_observed_days, redshift),
    );
    sweep(
        "virial_product_msun",
        [27.13, 3713.7],
        |[lag_days, line_width_km_s]| virial_product_msun(lag_days, line_width_km_s),
    );
    sweep(
        "virial_product_msun_with",
        [27.13, 3713.7],
        |[lag_days, line_width_km_s]| {
            virial_product_msun_with(&Settings::DEFAULT, lag_days, line_width_km_s)
        },
    );
    sweep(
        "reverberation_log_mass_msun",
        [27.13, 3713.7],
        |[lag_days, line_width_km_s]| {
            reverberation_log_mass_msun(LineWidthKind::Fwhm, lag_days, line_width_km_s)
        },
    );
    sweep(
        "reverberation_log_mass_msun_with",
        [27.13, 3713.7],
        |[lag_days, line_width_km_s]| {
            reverberation_log_mass_msun_with(
                &Settings::DEFAULT,
                LineWidthKind::Fwhm,
                lag_days,
                line_width_km_s,
            )
        },
    );
    sweep(
        "virial_log_mass_msun",
        [3713.7, 2.713e44],
        |[line_width_km_s, luminosity_erg_s]| {
            virial_log_mass_msun(
                &Settings::DEFAULT.virial_hbeta,
                line_width_km_s,
                luminosity_erg_s,
            )
        },
    );
    sweep(
        "single_epoch_log_mass_msun",
        [3713.7, 2.713e44],
        |[line_width_km_s, luminosity_erg_s]| {
            single_epoch_log_mass_msun(BroadLine::HBeta, line_width_km_s, luminosity_erg_s)
        },
    );
    sweep(
        "single_epoch_log_mass_msun_with",
        [3713.7, 2.713e44],
        |[line_width_km_s, luminosity_erg_s]| {
            single_epoch_log_mass_msun_with(
                &Settings::DEFAULT,
                BroadLine::HBeta,
                line_width_km_s,
                luminosity_erg_s,
            )
        },
    );
    sweep(
        "radius_luminosity_log_radius_light_days",
        [2.713e44],
        |[luminosity_erg_s]| {
            radius_luminosity_log_radius_light_days(
                &Settings::DEFAULT.radius_luminosity_hbeta,
                luminosity_erg_s,
            )
        },
    );
    sweep(
        "hbeta_log_radius_light_days",
        [2.713e44],
        |[luminosity_5100_erg_s]| hbeta_log_radius_light_days(luminosity_5100_erg_s),
    );
}
#[test]
fn scalar_edges_2() {
    sweep(
        "hbeta_log_radius_light_days_with",
        [2.713e44],
        |[luminosity_5100_erg_s]| {
            hbeta_log_radius_light_days_with(&Settings::DEFAULT, luminosity_5100_erg_s)
        },
    );
    sweep(
        "bolometric_luminosity_constant_erg_s",
        [2.713e44],
        |[luminosity_erg_s]| {
            bolometric_luminosity_constant_erg_s(
                &Settings::DEFAULT.constant_correction,
                luminosity_erg_s,
            )
        },
    );
    sweep(
        "bolometric_luminosity_power_law_erg_s",
        [2.713e44],
        |[luminosity_erg_s]| {
            bolometric_luminosity_power_law_erg_s(
                &Settings::DEFAULT.power_law_correction,
                luminosity_erg_s,
            )
        },
    );
    sweep(
        "xray_bolometric_correction",
        [2.713e45],
        |[luminosity_bol_erg_s]| xray_bolometric_correction(luminosity_bol_erg_s),
    );
    sweep(
        "xray_bolometric_correction_with",
        [2.713e45],
        |[luminosity_bol_erg_s]| {
            xray_bolometric_correction_with(&Settings::DEFAULT, luminosity_bol_erg_s)
        },
    );
    sweep(
        "bolometric_luminosity_xray_erg_s",
        [2.713e43],
        |[luminosity_2_10_kev_erg_s]| bolometric_luminosity_xray_erg_s(luminosity_2_10_kev_erg_s),
    );
    sweep(
        "bolometric_luminosity_xray_erg_s_with",
        [2.713e43],
        |[luminosity_2_10_kev_erg_s]| {
            bolometric_luminosity_xray_erg_s_with(&Settings::DEFAULT, luminosity_2_10_kev_erg_s)
        },
    );
    sweep(
        "alpha_ox",
        [2.713e30, 2.713e26],
        |[luminosity_2500_erg_s_hz, luminosity_2_kev_erg_s_hz]| {
            alpha_ox(luminosity_2500_erg_s_hz, luminosity_2_kev_erg_s_hz)
        },
    );
    sweep(
        "alpha_ox_with",
        [2.713e30, 2.713e26],
        |[luminosity_2500_erg_s_hz, luminosity_2_kev_erg_s_hz]| {
            alpha_ox_with(
                &Settings::DEFAULT,
                luminosity_2500_erg_s_hz,
                luminosity_2_kev_erg_s_hz,
            )
        },
    );
    sweep(
        "bolometric_luminosity_continuum_erg_s",
        [2.713e44],
        |[luminosity_erg_s]| {
            bolometric_luminosity_continuum_erg_s(ContinuumBand::Angstrom5100, luminosity_erg_s)
        },
    );
    sweep(
        "bolometric_luminosity_continuum_erg_s_with",
        [2.713e44],
        |[luminosity_erg_s]| {
            bolometric_luminosity_continuum_erg_s_with(
                &Settings::DEFAULT,
                ContinuumBand::Angstrom5100,
                luminosity_erg_s,
            )
        },
    );
    sweep(
        "log_luminosity_2_kev_erg_s_hz",
        [30.713],
        |[log_luminosity_2500_erg_s_hz]| {
            log_luminosity_2_kev_erg_s_hz(log_luminosity_2500_erg_s_hz)
        },
    );
    sweep("log_luminosity_2_kev_erg_s_hz_with", [30.713], |[x]| {
        log_luminosity_2_kev_erg_s_hz_with(&Settings::DEFAULT, x)
    });
    sweep(
        "alpha_ox_expected",
        [30.713],
        |[log_luminosity_2500_erg_s_hz]| alpha_ox_expected(log_luminosity_2500_erg_s_hz),
    );
    sweep("alpha_ox_expected_with", [30.713], |[x]| {
        alpha_ox_expected_with(&Settings::DEFAULT, x)
    });
}
#[test]
fn scalar_edges_3() {
    sweep(
        "power_law_band_ratio",
        [1.713, 0.713, 2.713, 2.713, 9.713],
        |[
            photon_index,
            from_low_kev,
            from_high_kev,
            to_low_kev,
            to_high_kev,
        ]| {
            power_law_band_ratio(
                photon_index,
                from_low_kev,
                from_high_kev,
                to_low_kev,
                to_high_kev,
            )
        },
    );
    sweep(
        "xray_luminosity_erg_s",
        [2.713e-12, 271.3, 0.713, 1.713],
        |[
            flux_erg_s_cm2,
            luminosity_distance_mpc,
            redshift,
            photon_index,
        ]| {
            xray_luminosity_erg_s(
                flux_erg_s_cm2,
                luminosity_distance_mpc,
                redshift,
                photon_index,
            )
        },
    );
    sweep(
        "xray_luminosity_erg_s_with",
        [2.713e-12, 271.3, 0.713, 1.713],
        |[
            flux_erg_s_cm2,
            luminosity_distance_mpc,
            redshift,
            photon_index,
        ]| {
            xray_luminosity_erg_s_with(
                &Settings::DEFAULT,
                flux_erg_s_cm2,
                luminosity_distance_mpc,
                redshift,
                photon_index,
            )
        },
    );
    sweep(
        "log_luminosity_2_10_kev_from_mir_erg_s",
        [44.713],
        |[log_luminosity_12um_erg_s]| {
            log_luminosity_2_10_kev_from_mir_erg_s(log_luminosity_12um_erg_s)
        },
    );
    sweep(
        "log_luminosity_2_10_kev_from_mir_erg_s_with",
        [44.713],
        |[x]| log_luminosity_2_10_kev_from_mir_erg_s_with(&Settings::DEFAULT, x),
    );
    sweep(
        "radio_luminosity_w_hz",
        [0.03713, 271.3, 0.713, -0.713],
        |[
            flux_density_jy,
            luminosity_distance_mpc,
            redshift,
            spectral_index,
        ]| {
            radio_luminosity_w_hz(
                flux_density_jy,
                luminosity_distance_mpc,
                redshift,
                spectral_index,
            )
        },
    );
    sweep(
        "radio_luminosity_w_hz_with",
        [0.03713, 271.3, 0.713, -0.713],
        |[
            flux_density_jy,
            luminosity_distance_mpc,
            redshift,
            spectral_index,
        ]| {
            radio_luminosity_w_hz_with(
                &Settings::DEFAULT,
                flux_density_jy,
                luminosity_distance_mpc,
                redshift,
                spectral_index,
            )
        },
    );
    sweep(
        "radio_loudness",
        [0.03713, 4.713, 0.713, -0.713, 0.000_271_3],
        |[
            flux_density_radio_jy,
            frequency_ghz,
            redshift,
            spectral_index,
            flux_density_2500_jy,
        ]| {
            radio_loudness(
                flux_density_radio_jy,
                frequency_ghz,
                redshift,
                spectral_index,
                flux_density_2500_jy,
            )
        },
    );
    sweep(
        "radio_loudness_with",
        [0.03713, 4.713, 0.713, -0.713, 0.000_271_3],
        |[
            flux_density_radio_jy,
            frequency_ghz,
            redshift,
            spectral_index,
            flux_density_2500_jy,
        ]| {
            radio_loudness_with(
                &Settings::DEFAULT,
                flux_density_radio_jy,
                frequency_ghz,
                redshift,
                spectral_index,
                flux_density_2500_jy,
            )
        },
    );
    sweep(
        "log_radio_core_luminosity_erg_s",
        [43.713, 8.713],
        |[log_luminosity_2_10_kev_erg_s, log_mass_msun]| {
            log_radio_core_luminosity_erg_s(log_luminosity_2_10_kev_erg_s, log_mass_msun)
        },
    );
    sweep(
        "log_radio_core_luminosity_erg_s_with",
        [43.713, 8.713],
        |[log_luminosity_2_10_kev_erg_s, log_mass_msun]| {
            log_radio_core_luminosity_erg_s_with(
                &Settings::DEFAULT,
                log_luminosity_2_10_kev_erg_s,
                log_mass_msun,
            )
        },
    );
    sweep(
        "log_mass_msun_from_fundamental_plane",
        [39.713, 43.713],
        |[
            log_radio_core_luminosity_erg_s,
            log_luminosity_2_10_kev_erg_s,
        ]| {
            log_mass_msun_from_fundamental_plane(
                log_radio_core_luminosity_erg_s,
                log_luminosity_2_10_kev_erg_s,
            )
        },
    );
    sweep(
        "log_mass_msun_from_fundamental_plane_with",
        [39.713, 43.713],
        |[
            log_radio_core_luminosity_erg_s,
            log_luminosity_2_10_kev_erg_s,
        ]| {
            log_mass_msun_from_fundamental_plane_with(
                &Settings::DEFAULT,
                log_radio_core_luminosity_erg_s,
                log_luminosity_2_10_kev_erg_s,
            )
        },
    );
    sweep(
        "log_cavity_power_erg_s",
        [40.713],
        |[log_radio_luminosity_erg_s]| {
            log_cavity_power_erg_s(
                &Settings::DEFAULT.cavity_power_radio,
                log_radio_luminosity_erg_s,
            )
        },
    );
    sweep("host_log_mass_msun", [271.3], |[host_property]| {
        host_log_mass_msun(
            &Settings::DEFAULT.scaling_velocity_dispersion,
            host_property,
        )
    });
}
#[test]
fn scalar_edges_4() {
    sweep(
        "log_mass_msun_from_velocity_dispersion",
        [271.3],
        |[host_property]| log_mass_msun_from_velocity_dispersion(host_property),
    );
    sweep(
        "log_mass_msun_from_bulge_mass",
        [2.713e10],
        |[host_property]| log_mass_msun_from_bulge_mass(host_property),
    );
    sweep(
        "log_mass_msun_from_bulge_luminosity_k",
        [2.713e10],
        |[host_property]| log_mass_msun_from_bulge_luminosity_k(host_property),
    );
    sweep(
        "log_mass_msun_from_bulge_luminosity_v",
        [2.713e10],
        |[host_property]| log_mass_msun_from_bulge_luminosity_v(host_property),
    );
    sweep(
        "log_mass_msun_from_stellar_mass",
        [2.713e10],
        |[host_property]| log_mass_msun_from_stellar_mass(host_property),
    );
    sweep(
        "sphere_of_influence_radius_pc",
        [2.713e8, 271.3],
        |[mass_msun, velocity_dispersion_km_s]| {
            sphere_of_influence_radius_pc(mass_msun, velocity_dispersion_km_s)
        },
    );
    sweep(
        "sphere_of_influence_radius_pc_with",
        [2.713e8, 271.3],
        |[mass_msun, velocity_dispersion_km_s]| {
            sphere_of_influence_radius_pc_with(
                &Settings::DEFAULT,
                mass_msun,
                velocity_dispersion_km_s,
            )
        },
    );
    sweep(
        "sphere_of_influence_angle_arcsec",
        [2.713e8, 271.3, 27.13],
        |[mass_msun, velocity_dispersion_km_s, distance_mpc]| {
            sphere_of_influence_angle_arcsec(mass_msun, velocity_dispersion_km_s, distance_mpc)
        },
    );
    sweep(
        "sphere_of_influence_angle_arcsec_with",
        [2.713e8, 271.3, 27.13],
        |[mass_msun, velocity_dispersion_km_s, distance_mpc]| {
            sphere_of_influence_angle_arcsec_with(
                &Settings::DEFAULT,
                mass_msun,
                velocity_dispersion_km_s,
                distance_mpc,
            )
        },
    );
    sweep("demarcation_log_ratio", [-0.713], |[log_x]| {
        demarcation_log_ratio(
            &Demarcation::Hyperbola(Settings::DEFAULT.nii_star_forming_limit),
            log_x,
        )
    });
    sweep(
        "demarcation_excess_dex",
        [-0.713, 0.713],
        |[log_x, log_y]| {
            demarcation_excess_dex(
                &Demarcation::Hyperbola(Settings::DEFAULT.nii_star_forming_limit),
                log_x,
                log_y,
            )
        },
    );
    sweep("nii_class", [-0.713, 0.713], |[log_nii_ha, log_oiii_hb]| {
        nii_class(log_nii_ha, log_oiii_hb)
    });
    sweep(
        "nii_class_with",
        [-0.713, 0.713],
        |[log_nii_ha, log_oiii_hb]| nii_class_with(&Settings::DEFAULT, log_nii_ha, log_oiii_hb),
    );
    sweep("sii_class", [-0.713, 0.713], |[log_sii_ha, log_oiii_hb]| {
        sii_class(log_sii_ha, log_oiii_hb)
    });
    sweep(
        "sii_class_with",
        [-0.713, 0.713],
        |[log_sii_ha, log_oiii_hb]| sii_class_with(&Settings::DEFAULT, log_sii_ha, log_oiii_hb),
    );
}
#[test]
fn scalar_edges_5() {
    sweep("oi_class", [-1.713, 0.713], |[log_oi_ha, log_oiii_hb]| {
        oi_class(log_oi_ha, log_oiii_hb)
    });
    sweep(
        "oi_class_with",
        [-1.713, 0.713],
        |[log_oi_ha, log_oiii_hb]| oi_class_with(&Settings::DEFAULT, log_oi_ha, log_oiii_hb),
    );
    sweep(
        "combined_class",
        [-0.713, -0.713, -1.713, 0.713],
        |[log_nii_ha, log_sii_ha, log_oi_ha, log_oiii_hb]| {
            combined_class(log_nii_ha, log_sii_ha, log_oi_ha, log_oiii_hb)
        },
    );
    sweep(
        "combined_class_with",
        [-0.713, -0.713, -1.713, 0.713],
        |[log_nii_ha, log_sii_ha, log_oi_ha, log_oiii_hb]| {
            combined_class_with(
                &Settings::DEFAULT,
                log_nii_ha,
                log_sii_ha,
                log_oi_ha,
                log_oiii_hb,
            )
        },
    );
    sweep("electron_density_cm3", [1.13], |[ratio]| {
        electron_density_cm3(DensityDoublet::Sii, ratio)
    });
    sweep("electron_density_cm3_with", [1.13], |[ratio]| {
        electron_density_cm3_with(&Settings::DEFAULT, DensityDoublet::Sii, ratio)
    });
    sweep("electron_temperature_oiii_k", [137.13], |[ratio]| {
        electron_temperature_oiii_k(ratio)
    });
    sweep("electron_temperature_oiii_k_with", [137.13], |[ratio]| {
        electron_temperature_oiii_k_with(&Settings::DEFAULT, ratio)
    });
    sweep(
        "outflow_max_velocity_km_s",
        [-271.3, 271.3],
        |[velocity_shift_km_s, sigma_km_s]| {
            outflow_max_velocity_km_s(velocity_shift_km_s, sigma_km_s)
        },
    );
    sweep(
        "outflow_max_velocity_km_s_with",
        [-271.3, 271.3],
        |[velocity_shift_km_s, sigma_km_s]| {
            outflow_max_velocity_km_s_with(&Settings::DEFAULT, velocity_shift_km_s, sigma_km_s)
        },
    );
    sweep(
        "ionised_gas_mass_balmer_msun",
        [2.713e44, 271.3],
        |[luminosity_erg_s, density_cm3]| {
            ionised_gas_mass_balmer_msun(GasMassLine::Hbeta, luminosity_erg_s, density_cm3)
        },
    );
    sweep(
        "ionised_gas_mass_balmer_msun_with",
        [2.713e44, 271.3],
        |[luminosity_erg_s, density_cm3]| {
            ionised_gas_mass_balmer_msun_with(
                &Settings::DEFAULT,
                GasMassLine::Hbeta,
                luminosity_erg_s,
                density_cm3,
            )
        },
    );
    sweep(
        "ionised_gas_mass_oiii_msun",
        [2.713e44, 271.3, 0.137],
        |[luminosity_erg_s, density_cm3, log_oxygen_to_solar]| {
            ionised_gas_mass_oiii_msun(luminosity_erg_s, density_cm3, log_oxygen_to_solar)
        },
    );
    sweep(
        "ionised_gas_mass_oiii_msun_with",
        [2.713e44, 271.3, 0.137],
        |[luminosity_erg_s, density_cm3, log_oxygen_to_solar]| {
            ionised_gas_mass_oiii_msun_with(
                &Settings::DEFAULT,
                luminosity_erg_s,
                density_cm3,
                log_oxygen_to_solar,
            )
        },
    );
    sweep(
        "mass_outflow_rate_msun_yr",
        [2.713e8, 713.7, 2.713],
        |[mass_msun, velocity_km_s, radius_kpc]| {
            mass_outflow_rate_msun_yr(mass_msun, velocity_km_s, radius_kpc)
        },
    );
}
#[test]
fn scalar_edges_6() {
    sweep(
        "mass_outflow_rate_msun_yr_with",
        [2.713e8, 713.7, 2.713],
        |[mass_msun, velocity_km_s, radius_kpc]| {
            mass_outflow_rate_msun_yr_with(&Settings::DEFAULT, mass_msun, velocity_km_s, radius_kpc)
        },
    );
    sweep(
        "outflow_kinetic_power_erg_s",
        [27.13, 713.7, 271.3],
        |[mass_rate_msun_yr, velocity_km_s, sigma_km_s]| {
            outflow_kinetic_power_erg_s(mass_rate_msun_yr, velocity_km_s, sigma_km_s)
        },
    );
    sweep(
        "outflow_kinetic_power_erg_s_with",
        [27.13, 713.7, 271.3],
        |[mass_rate_msun_yr, velocity_km_s, sigma_km_s]| {
            outflow_kinetic_power_erg_s_with(
                &Settings::DEFAULT,
                mass_rate_msun_yr,
                velocity_km_s,
                sigma_km_s,
            )
        },
    );
    sweep(
        "outflow_momentum_rate_dyn",
        [27.13, 713.7],
        |[mass_rate_msun_yr, velocity_km_s]| {
            outflow_momentum_rate_dyn(mass_rate_msun_yr, velocity_km_s)
        },
    );
    sweep(
        "outflow_momentum_rate_dyn_with",
        [27.13, 713.7],
        |[mass_rate_msun_yr, velocity_km_s]| {
            outflow_momentum_rate_dyn_with(&Settings::DEFAULT, mass_rate_msun_yr, velocity_km_s)
        },
    );
    sweep(
        "double_power_law_per_dex",
        [44.713, 45.713, 2.713e-6, 0.713, 2.713],
        |[
            log_luminosity,
            log_luminosity_star,
            phi_star,
            gamma_1,
            gamma_2,
        ]| {
            double_power_law_per_dex(
                log_luminosity,
                log_luminosity_star,
                phi_star,
                gamma_1,
                gamma_2,
            )
        },
    );
    sweep(
        "double_power_law_per_mag",
        [-23.713, -24.713, 2.713e-6, -1.713, -3.713],
        |[
            absolute_magnitude,
            magnitude_star,
            phi_star_per_mag,
            alpha,
            beta,
        ]| {
            double_power_law_per_mag(
                absolute_magnitude,
                magnitude_star,
                phi_star_per_mag,
                alpha,
                beta,
            )
        },
    );
    sweep(
        "double_power_law_mag_parameters",
        [2.713e-6, 0.713, 2.713],
        |[phi_star_per_dex, gamma_1, gamma_2]| {
            double_power_law_mag_parameters(phi_star_per_dex, gamma_1, gamma_2)
        },
    );
    sweep(
        "bolometric_lf_per_dex_mpc3",
        [45.713, 0.713],
        |[log_luminosity_bol_erg_s, redshift]| {
            bolometric_lf_per_dex_mpc3(log_luminosity_bol_erg_s, redshift)
        },
    );
    sweep(
        "bolometric_lf_per_dex_mpc3_with",
        [45.713, 0.713],
        |[log_luminosity_bol_erg_s, redshift]| {
            bolometric_lf_per_dex_mpc3_with(&Settings::DEFAULT, log_luminosity_bol_erg_s, redshift)
        },
    );
    sweep(
        "xray_lf_per_dex_mpc3",
        [43.713, 0.713],
        |[log_luminosity_2_10_kev_erg_s, redshift]| {
            xray_lf_per_dex_mpc3(log_luminosity_2_10_kev_erg_s, redshift)
        },
    );
    sweep(
        "xray_lf_per_dex_mpc3_with",
        [43.713, 0.713],
        |[log_luminosity_2_10_kev_erg_s, redshift]| {
            xray_lf_per_dex_mpc3_with(&Settings::DEFAULT, log_luminosity_2_10_kev_erg_s, redshift)
        },
    );
    sweep(
        "irac_agn_selected",
        [1.713, 2.713, 4.713, 8.713],
        |[
            flux_density_ch1,
            flux_density_ch2,
            flux_density_ch3,
            flux_density_ch4,
        ]| {
            irac_agn_selected(
                flux_density_ch1,
                flux_density_ch2,
                flux_density_ch3,
                flux_density_ch4,
            )
        },
    );
    sweep(
        "irac_agn_selected_with",
        [1.713, 2.713, 4.713, 8.713],
        |[
            flux_density_ch1,
            flux_density_ch2,
            flux_density_ch3,
            flux_density_ch4,
        ]| {
            irac_agn_selected_with(
                &Settings::DEFAULT,
                flux_density_ch1,
                flux_density_ch2,
                flux_density_ch3,
                flux_density_ch4,
            )
        },
    );
}
#[test]
fn slice_and_integer_edges() {
    sweep(
        "profile_velocities",
        [-271.3, 13.7, 371.3, 0.137, 2.713, 0.713],
        |[a, b, c, d, e, f]| profile_velocities(&[a, b, c], &[d, e, f]),
    );
    sweep(
        "gaussian_sum_velocities",
        [2.713, 13.7, 271.3],
        |[flux, velocity_km_s, sigma_km_s]| {
            gaussian_sum_velocities(&[GaussianComponent {
                flux,
                velocity_km_s,
                sigma_km_s,
            }])
        },
    );
    sweep("one_over_va_density", [271.3, 371.3, 0.713], |[a, b, c]| {
        one_over_va_density(&[a, b], c)
    });
    sweep(
        "binned_density",
        [43.713, 44.713, 271.3, 371.3],
        |[a, b, c, d]| binned_density(13, &[a, b], &[c, d]),
    );
    for count in [0, 1, u64::MAX] {
        run("binned_density count", &[], || {
            binned_density(count, &[43.713, 44.713], &[271.3, 371.3])
        });
    }
    for a in [0, -1, i64::MIN, i64::MAX] {
        for b in [0, -1, i64::MIN, i64::MAX, 1] {
            run("fraction", &[], || Ok::<_, Error>(exact::fraction(a, b)));
            run("set_fraction", &[], || {
                let mut s = Settings::DEFAULT;
                s.set_fraction("radiative_efficiency", a, b)
            });
        }
    }
    sweep("log10_from_linear", [271.3, 1.713], |[v, s]| {
        Measured::new(v, s)
            .map_err(UncertainError::from)
            .and_then(uncertain::log10_from_linear)
    });
    // docs/methods/uncertain.md: linear_from_log10 has no error check. Measured permits
    // a NaN value; the unchecked conversion preserves it, and huge bounds may be infinite.
    for v in SPECIAL {
        for sd in SPECIAL {
            let result = catch_unwind(|| Measured::new(v, sd).map(uncertain::linear_from_log10));
            assert!(result.is_ok(), "linear_from_log10({v:?}, {sd:?}) panicked");
            if let Ok(Ok(value)) = result {
                if !v.is_nan() {
                    assert!(!format!("{value:?}").contains("NaN"));
                }
            }
        }
    }
    sweep("set", [0.137, 0.017], |[v, s]| {
        Measured::new(v, s).map_err(|_| ()).and_then(|m| {
            let mut s = Settings::DEFAULT;
            s.set("radiative_efficiency", m).map_err(|_| ())
        })
    });
}
#[test]
fn empty_and_wrong_lengths() {
    for (a, b) in [
        (&[][..], &[][..]),
        (&[1.0][..], &[][..]),
        (&[1.0, 2.0][..], &[1.0][..]),
    ] {
        assert!(profile_velocities(a, b).is_err());
        assert!(binned_density(1, a, b).is_err());
    }
    assert!(gaussian_sum_velocities(&[]).is_err());
    assert!(one_over_va_density(&[], 0.713).is_err());
}
// not here: apply_env_text: metadata or text method with no numeric argument; pinned in tests/plain_api.rs.
// not here: apply_env_var: metadata or text method with no numeric argument; pinned in tests/plain_api.rs.
// not here: apply_yaml: metadata or text method with no numeric argument; pinned in tests/plain_api.rs.
// not here: batch_kernel: kernel selection has no numeric arguments; exercised in tests/batch.rs.
// not here: by_key: calibration lookup/validation has no numeric arguments; pinned in tests/plain_api.rs.
// not here: fingerprint: metadata or text method with no numeric argument; pinned in tests/plain_api.rs.
// not here: force_scalar_kernel: kernel selection has no numeric arguments; exercised in tests/batch.rs.
// not here: from_yaml: metadata or text method with no numeric argument; pinned in tests/plain_api.rs.
// not here: get: metadata or text method with no numeric argument; pinned in tests/plain_api.rs.
// not here: info: metadata or text method with no numeric argument; pinned in tests/plain_api.rs.
// not here: is_valid: calibration lookup/validation has no numeric arguments; pinned in tests/plain_api.rs.
// not here: named_set_value: metadata or text method with no numeric argument; pinned in tests/plain_api.rs.
// not here: set_named: metadata or text method with no numeric argument; pinned in tests/plain_api.rs.
// not here: settings_align: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_apply_env_text: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_apply_env_var: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_apply_yaml: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_default: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_fingerprint: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_get: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_info: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_info_count: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_set: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_set_fraction: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_set_named: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_size: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_validate: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: settings_yaml: C boundary wrapper; exercised by capi/tests/calls.rs and Rust Settings calls.
// not here: solar_mass: metadata or text method with no numeric argument; pinned in tests/plain_api.rs.
// not here: validate: metadata or text method with no numeric argument; pinned in tests/plain_api.rs.
// not here: yaml: metadata or text method with no numeric argument; pinned in tests/plain_api.rs.
