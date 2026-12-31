"""Generate assistant examples from documented calls and existing oracle inputs.

Run with PYTHONPATH=python python3 tools/oracle/assistant.py. Results are observed
Python outputs, not independent numerical accuracy fixtures. The numerical oracle
TSVs remain the independent checks. Descriptions and units come from functions.md,
the function specifications and the bibliography; no outside source is required.
"""

import ast
import csv
import importlib
import inspect
import json
import runpy
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CHECK = runpy.run_path(str(ROOT / "tools/check_assistant.py"))
PACKAGE = importlib.import_module("pyrmathagn")
# Quantity-first descriptions and names used in observational questions.
DESCRIPTIONS = """
accretion_rate_msun_yr|Gas supply rate from total emitted light|mass feeding rate;inflow rate
accretion_rate_thin_disc_msun_yr|Gas supply rate from optical disc light, mass and viewing angle|optical accretion rate;thin disk feeding rate
dimensionless_accretion_rate_thin_disc|Gas supply relative to the Eddington scale from optical disc light|dimensionless feeding rate;super Eddington accretion
alpha_ox|Optical to X-ray brightness slope from two monochromatic luminosities|optical X ray spectral slope;UV X ray index
alpha_ox_expected|Expected optical to X-ray brightness slope from ultraviolet light|predicted UV X ray index;expected optical X ray slope
binned_density|Number density from a source count and accessible volumes across a bin|Page Carrera estimator;count volume integral
bolometric_lf_per_dex_mpc3|Number density of nuclei at a total luminosity and redshift|bolometric luminosity function;quasar population density
bolometric_luminosity_constant_erg_s|Total emitted light from a band with a constant correction|constant bolometric correction;O III total luminosity
bolometric_luminosity_continuum_erg_s|Total emitted light from an optical or ultraviolet continuum band|continuum bolometric luminosity;optical UV total light
bolometric_luminosity_power_law_erg_s|Total emitted light from a band with a luminosity dependent power law|Netzer bolometric correction;power law total luminosity
bolometric_luminosity_xray_erg_s|Total emitted light from the hard X-ray luminosity|X ray bolometric luminosity;hard X ray total light
calibrations|Available calibration names and their citations|calibration catalogue;published coefficient sets
combined_class|Gas excitation class from nitrogen, sulfur and oxygen line diagrams together|combined BPT classification;three diagram excitation class
demarcation_excess_dex|Height of a line ratio point above a chosen classification boundary|BPT boundary excess;emission line separation
demarcation_log_ratio|Line ratio on a chosen excitation classification boundary|BPT demarcation curve;excitation dividing line
double_power_law_mag_parameters|Magnitude model parameters converted from a logarithmic luminosity model|dex to magnitude parameters;luminosity function parameter conversion
double_power_law_per_dex|Number density model at a logarithmic luminosity with two power law slopes|double power law luminosity function;broken luminosity distribution
double_power_law_per_mag|Number density model at an absolute magnitude with two power law slopes|magnitude luminosity function;broken magnitude distribution
eddington_accretion_rate_msun_yr|Gas supply rate corresponding to the Eddington luminosity|Eddington mass feeding rate;critical accretion rate
eddington_luminosity_erg_s|Radiation balance luminosity for a black hole mass|Eddington limit;maximum steady luminosity
eddington_luminosity_opacity_erg_s|Radiation balance luminosity for a mass and specified gas opacity|opacity Eddington limit;radiation force balance
electron_density_cm3|Electron density from a sulfur or oxygen doublet line ratio|forbidden doublet density;sulfur oxygen gas density
electron_scattering_opacity_cm2_g|Gas opacity from electron scattering and hydrogen mass fraction|Thomson opacity;hydrogen scattering opacity
electron_temperature_oiii_k|Electron temperature from the oxygen auroral to nebular line ratio|O III gas temperature;oxygen temperature diagnostic
from_status|Python error record from a C status and error details|C error translation;status exception record
gaussian_sum_velocities|Line velocity percentiles and widths from Gaussian components|Gaussian mixture line widths;model line asymmetry
hbeta_log_radius_light_days|Logarithmic size of the H-beta emitting region from optical continuum light|H beta broad line radius;5100 Angstrom radius relation
host_log_mass_msun|Logarithmic black hole mass from a chosen host galaxy relation|host scaling mass;galaxy property mass estimate
ionised_gas_mass_balmer_msun|Ionised gas mass from hydrogen line luminosity and electron density|Balmer gas mass;H alpha H beta gas mass
ionised_gas_mass_oiii_msun|Ionised gas mass from oxygen line light, density and abundance|O III gas mass;oxygen outflow mass
irac_agn_selected|Infrared colour selection of active nuclei using four channel fluxes|Donley wedge;IRAC colour selection
load_env_file|Settings loaded from a caller named environment text file|dotenv settings;configuration file loader
log_cavity_power_erg_s|Logarithmic cavity power from radio luminosity using a chosen relation|radio jet mechanical power;cavity heating power
log_luminosity_2_10_kev_from_mir_erg_s|Logarithmic hard X-ray luminosity predicted from mid infrared light|mid infrared X ray relation;12 micron X ray prediction
log_luminosity_2_kev_erg_s_hz|Logarithmic X-ray spectral luminosity predicted from ultraviolet light|2 keV monochromatic luminosity;UV to X ray prediction
log_mass_msun_from_bulge_luminosity_k|Logarithmic black hole mass from near infrared bulge light|K band bulge mass predictor;black hole near infrared scaling
log_mass_msun_from_bulge_luminosity_v|Logarithmic black hole mass from visible bulge light|V band bulge mass predictor;black hole visible scaling
log_mass_msun_from_bulge_mass|Logarithmic black hole mass from the stellar mass of the bulge|bulge black hole mass relation;central galaxy mass predictor
log_mass_msun_from_fundamental_plane|Logarithmic black hole mass from radio and X-ray luminosities|fundamental plane mass;radio X ray black hole mass
log_mass_msun_from_stellar_mass|Logarithmic black hole mass from total galaxy stellar mass|stellar black hole mass relation;total host mass predictor
log_mass_msun_from_velocity_dispersion|Logarithmic black hole mass from stellar velocity dispersion|M sigma relation;stellar dispersion mass
log_radio_core_luminosity_erg_s|Logarithmic radio core luminosity from X-ray light and black hole mass|fundamental plane radio prediction;radio core power
mass_after_growth_msun|Black hole mass after steady growth at a fixed Eddington ratio|exponential mass growth;black hole growth history
mass_outflow_rate_msun_yr|Escaping gas mass per year from gas mass, speed and radius|mass loss rate;outflow gas rate
nii_class|Gas excitation class from nitrogen and oxygen to hydrogen line ratios|nitrogen BPT classification;N II excitation diagram
oi_class|Gas excitation class from neutral oxygen and ionised oxygen to hydrogen ratios|neutral oxygen BPT classification;O I excitation diagram
one_over_va_density|Number density and counting error from individual accessible survey volumes|inverse volume estimator;one over Va density
outflow_kinetic_power_erg_s|Kinetic power carried by escaping gas from its mass rate and velocities|wind kinetic luminosity;outflow energy rate
outflow_max_velocity_km_s|Maximum escaping gas speed from a line shift and dispersion|maximum wind speed;outflow terminal velocity
outflow_momentum_rate_dyn|Momentum carried away per second by escaping gas|wind thrust;outflow momentum flux
power_law_band_ratio|X-ray flux ratio between two energy bands for a photon slope|X ray band conversion;power law flux conversion
profile_velocities|Line velocity percentiles, widths and asymmetry from sampled flux|sampled line width;observed line asymmetry
radio_loudness|Radio brightness relative to ultraviolet brightness in the rest frame|radio to optical ratio;radio loud quasar ratio
radio_luminosity_w_hz|Radio spectral power from received flux, distance and redshift|radio flux to luminosity;rest frame radio power
radius_luminosity_log_radius_light_days|Logarithmic emitting region size from light and a chosen radius relation|broad line radius luminosity relation;calibrated light travel size
rest_frame_lag_days|Light delay in the source rest frame from observed delay and redshift|rest frame reverberation lag;time dilation correction
reverberation_log_mass_msun|Logarithmic black hole mass from light delay and gas line width|reverberation mapping mass;time lag black hole mass
salpeter_time_yr|Time for black hole mass to grow by a factor of e at a given Eddington ratio|Salpeter growth time;black hole e folding time
sii_class|Gas excitation class from sulfur and oxygen to hydrogen line ratios|sulfur BPT classification;S II excitation diagram
single_epoch_log_mass_msun|Logarithmic black hole mass from one broad line width and luminosity|single spectrum black hole mass;broad emission line mass
sphere_of_influence_angle_arcsec|Apparent angle of the black hole sphere of influence|angular black hole influence size;resolving sphere of influence
sphere_of_influence_radius_pc|Radius where black hole gravity dominates stellar motions|gravitational influence radius;black hole influence size
virial_log_mass_msun|Logarithmic black hole mass from a chosen broad line calibration|calibrated virial mass;broad line calibration mass
virial_product_msun|Mass scale from light travel delay and gas line width before a virial factor|reverberation virial product;unscaled time lag mass
xray_bolometric_correction|Factor converting hard X-ray light to total emitted light|X ray bolometric factor;Duras correction factor
xray_lf_per_dex_mpc3|Number density of nuclei at an X-ray luminosity and redshift|X ray luminosity function;Ueda LDDE population
xray_luminosity_erg_s|Hard X-ray emitted power from received flux, distance and redshift|X ray flux to luminosity;hard X ray power
"""


def rows(path: Path) -> list[dict[str, str]]:
    """Read existing generated oracle rows."""
    with path.open(encoding="utf-8") as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def example(name: str, function: object) -> dict:
    """Use an oracle input, or the documented Python call where one is available."""
    base = name.removesuffix("_budget")
    fn = getattr(PACKAGE, base)
    doc = inspect.getdoc(fn) or ""
    arguments = {}
    if "Example: pyrmathagn." in doc:
        call = ast.parse(doc.split("Example: ")[1], mode="eval").body
        arguments = {kw.arg: ast.literal_eval(kw.value) for kw in call.keywords}
    positional = [p for p in inspect.signature(fn).parameters.values()
                  if p.kind == p.POSITIONAL_OR_KEYWORD]
    for path in sorted((ROOT / "tests/data").glob("*.tsv")):
        for row in rows(path):
            if row.get("function") != base:
                continue
            raw = row.get("args", row.get("arguments", row.get("inputs", "")))
            try:
                values = [float(x) for x in raw.split(";")]
            except ValueError:
                continue
            key = row.get("set", "")
            prefix = [key] if positional and positional[0].name == "set_key" else []
            if len(values) + len(prefix) == len(positional):
                candidate = dict(zip((p.name for p in positional), prefix + values, strict=True))
                try:
                    fn(**candidate)
                except (ValueError, TypeError):
                    continue
                return candidate
    if base in {"accretion_rate_thin_disc_msun_yr", "dimensionless_accretion_rate_thin_disc"}:
        file = "thin_disc" if base.startswith("accretion") else "thin_disc_dimensionless"
        row = rows(ROOT / f"tests/data/{file}.tsv")[0]
        return dict(zip((p.name for p in positional), (float(row[k]) for k in ("L", "M", "cos")), strict=True))
    if base in {"profile_velocities", "gaussian_sum_velocities"}:
        kind = "profile" if base == "profile_velocities" else "gauss"
        row = next(r for r in rows(ROOT / "tests/data/outflow.tsv") if r["kind"] == kind)
        values = [float(x) for x in row["arguments"].split(";")]
        if kind == "profile":
            half = len(values) // 2
            return {"velocity_km_s": values[:half], "flux": values[half:]}
        return {"components": [values[i:i + 3] for i in range(0, len(values), 3)]}
    return arguments


def main() -> None:
    """Write the catalogue with generated examples; check_assistant writes the package copy."""
    raise NotImplementedError


if __name__ == "__main__":
    main()
