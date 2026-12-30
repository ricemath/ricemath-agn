"""pyrmathagn: Python interface of ricemath-agn (formulas for active galactic nuclei).

The module object `settings` holds the settings of the process: defaults, then the file that the variable
`RICEMATH_CONFIG` names, then the variables `RICEMATH_AGN_*`, then what the program sets. The argument
`settings=` of one call is the last word. The package never searches a folder for a file.
"""
# ruff: noqa: F401
import os
from collections.abc import Mapping
from pathlib import Path

from . import _ffi
from .errors import AgnError, ConfigError, from_status
from .settings import Measured, Settings, load_env_file

__version__ = "0.1.0"
__all__ = [
    "AgnError",
    "Band",
    "Budget",
    "Caution",
    "Class",
    "ConfigError",
    "Doublet",
    "Line",
    "LineVelocities",
    "MagParameters",
    "Measured",
    "Settings",
    "Uncertain",
    "WarningKind",
    "WidthKind",
    "accretion_rate_msun_yr",
    "accretion_rate_thin_disc_msun_yr",
    "accretion_rate_thin_disc_msun_yr_budget",
    "alpha_ox",
    "alpha_ox_expected",
    "binned_density",
    "bolometric_lf_per_dex_mpc3",
    "bolometric_lf_per_dex_mpc3_batch",
    "bolometric_luminosity_constant_erg_s",
    "bolometric_luminosity_constant_erg_s_budget",
    "bolometric_luminosity_continuum_erg_s",
    "bolometric_luminosity_continuum_erg_s_batch",
    "bolometric_luminosity_power_law_erg_s",
    "bolometric_luminosity_xray_erg_s",
    "bolometric_luminosity_xray_erg_s_budget",
    "calibrations",
    "combined_class",
    "demarcation_excess_dex",
    "demarcation_log_ratio",
    "dimensionless_accretion_rate_thin_disc",
    "dimensionless_accretion_rate_thin_disc_budget",
    "double_power_law_mag_parameters",
    "double_power_law_per_dex",
    "double_power_law_per_dex_batch",
    "double_power_law_per_mag",
    "double_power_law_per_mag_batch",
    "eddington_accretion_rate_msun_yr",
    "eddington_luminosity_erg_s",
    "eddington_luminosity_opacity_erg_s",
    "eddington_ratio",
    "eddington_ratio_batch",
    "electron_density_cm3",
    "electron_scattering_opacity_cm2_g",
    "electron_temperature_oiii_k",
    "gaussian_sum_velocities",
    "hbeta_log_radius_light_days",
    "hbeta_log_radius_light_days_budget",
    "host_log_mass_msun",
    "host_log_mass_msun_budget",
    "ionised_gas_mass_balmer_msun",
    "ionised_gas_mass_oiii_msun",
    "irac_agn_selected",
    "load_env_file",
    "log_cavity_power_erg_s",
    "log_cavity_power_erg_s_budget",
    "log_luminosity_2_10_kev_from_mir_erg_s",
    "log_luminosity_2_kev_erg_s_hz",
    "log_luminosity_2_kev_erg_s_hz_budget",
    "log_mass_msun_from_bulge_luminosity_k",
    "log_mass_msun_from_bulge_luminosity_v",
    "log_mass_msun_from_bulge_mass",
    "log_mass_msun_from_fundamental_plane",
    "log_mass_msun_from_fundamental_plane_budget",
    "log_mass_msun_from_stellar_mass",
    "log_mass_msun_from_velocity_dispersion",
    "log_radio_core_luminosity_erg_s",
    "log_radio_core_luminosity_erg_s_budget",
    "mass_after_growth_msun",
    "mass_outflow_rate_msun_yr",
    "nii_class",
    "nii_class_batch",
    "oi_class",
    "oi_class_batch",
    "one_over_va_density",
    "outflow_kinetic_power_erg_s",
    "outflow_max_velocity_km_s",
    "outflow_momentum_rate_dyn",
    "power_law_band_ratio",
    "profile_velocities",
    "radio_loudness",
    "radio_luminosity_w_hz",
    "radius_luminosity_log_radius_light_days",
    "radius_luminosity_log_radius_light_days_budget",
    "rest_frame_lag_days",
    "reverberation_log_mass_msun",
    "salpeter_time_yr",
    "settings",
    "sii_class",
    "sii_class_batch",
    "single_epoch_log_mass_msun",
    "single_epoch_log_mass_msun_batch",
    "single_epoch_log_mass_msun_budget",
    "sphere_of_influence_angle_arcsec",
    "sphere_of_influence_radius_pc",
    "virial_log_mass_msun",
    "virial_log_mass_msun_batch",
    "virial_log_mass_msun_budget",
    "virial_product_msun",
    "xray_bolometric_correction",
    "xray_bolometric_correction_budget",
    "xray_lf_per_dex_mpc3",
    "xray_luminosity_erg_s",
]

def _initial():
    result = Settings()
    path = os.environ.get("RICEMATH_CONFIG")
    if path:
        text = Path(path).read_text(encoding="utf-8")
        result.apply_yaml(text, file=path)
    result.apply_environ(os.environ)
    return result


settings: Settings = _initial()


def _resolve(override):
    """The block of one call: the argument is a Settings, a mapping of changes to the module settings, or None."""
    if override is None:
        return settings
    if isinstance(override, Settings):
        return override
    if isinstance(override, Mapping):
        local = settings.copy()
        local.update(override)
        return local
    raise TypeError("settings must be a Settings, a mapping or None")


from . import functions as _functions
from ._runtime import (
    Band,
    Budget,
    Caution,
    Class,
    Doublet,
    Line,
    Uncertain,
    WarningKind,
    WidthKind,
)
from .arrays import (
    LineVelocities,
    MagParameters,
    binned_density,
    double_power_law_mag_parameters,
    gaussian_sum_velocities,
    one_over_va_density,
    profile_velocities,
)
from .batch import (
    bolometric_lf_per_dex_mpc3_batch,
    bolometric_luminosity_continuum_erg_s_batch,
    double_power_law_per_dex_batch,
    double_power_law_per_mag_batch,
    eddington_ratio_batch,
    nii_class_batch,
    oi_class_batch,
    sii_class_batch,
    single_epoch_log_mass_msun_batch,
    virial_log_mass_msun_batch,
)
from .functions import *
