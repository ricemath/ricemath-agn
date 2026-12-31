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
import re
import runpy
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CHECK = runpy.run_path(str(ROOT / "tools/check_assistant.py"))
PACKAGE = importlib.import_module("pyrmathagn")
# Quantity-first descriptions and names used in observational questions.
DESCRIPTIONS = {
    "accretion_rate_msun_yr": [
        "Gas supply rate from total emitted light",
        "mass feeding rate;inflow rate;gas falling in each year to produce total light",
    ],
    "accretion_rate_thin_disc_msun_yr": [
        "Gas supply rate from optical disc light, mass and viewing angle",
        "optical accretion rate;thin disk feeding rate",
    ],
    "dimensionless_accretion_rate_thin_disc": [
        "Gas supply relative to the Eddington scale from optical disc light",
        "dimensionless feeding rate;super Eddington accretion",
    ],
    "alpha_ox": [
        "Optical to X-ray brightness slope from two monochromatic luminosities",
        "optical X ray spectral slope;UV X ray index",
    ],
    "alpha_ox_expected": [
        "Expected optical to X-ray brightness slope from ultraviolet light",
        "predicted UV X ray index;expected optical X ray slope",
    ],
    "binned_density": [
        "Number density from a source count and accessible volumes across a bin",
        "Page Carrera estimator;count volume integral",
    ],
    "bolometric_lf_per_dex_mpc3": [
        "Number density of nuclei at a total luminosity and redshift",
        "bolometric luminosity function;quasar population density",
    ],
    "bolometric_luminosity_constant_erg_s": [
        "Total emitted light from a band with a constant correction",
        "constant bolometric correction;O III total luminosity",
    ],
    "bolometric_luminosity_continuum_erg_s": [
        "Total emitted light from an optical or ultraviolet continuum band",
        "continuum bolometric luminosity;optical UV total light",
    ],
    "bolometric_luminosity_power_law_erg_s": [
        "Total emitted light from a band with a luminosity dependent power law",
        "Netzer bolometric correction;power law total luminosity",
    ],
    "bolometric_luminosity_xray_erg_s": [
        "Total emitted light from the hard X-ray luminosity",
        "X ray bolometric luminosity;hard X ray total light",
    ],
    "calibrations": [
        "Available calibration names and their citations",
        "calibration catalogue;published coefficient sets",
    ],
    "combined_class": [
        "Gas excitation class from nitrogen, sulfur and oxygen line diagrams together",
        "combined BPT classification;three diagram excitation class",
    ],
    "demarcation_excess_dex": [
        "Height of a line ratio point above a chosen classification boundary",
        "BPT boundary excess;emission line separation",
    ],
    "demarcation_log_ratio": [
        "Line ratio on a chosen excitation classification boundary",
        "BPT demarcation curve;excitation dividing line",
    ],
    "double_power_law_mag_parameters": [
        "Magnitude model parameters converted from a logarithmic luminosity model",
        "dex to magnitude parameters;luminosity function parameter conversion",
    ],
    "double_power_law_per_dex": [
        "Number density model at a logarithmic luminosity with two power law slopes",
        "double power law luminosity function;broken luminosity distribution",
    ],
    "double_power_law_per_mag": [
        "Number density model at an absolute magnitude with two power law slopes",
        "magnitude luminosity function;broken magnitude distribution",
    ],
    "eddington_ratio": [
        "Fraction of the radiation balance luminosity emitted by a black hole",
        "Eddington fraction;relative Eddington luminosity",
    ],
    "eddington_accretion_rate_msun_yr": [
        "Gas supply rate corresponding to the Eddington luminosity",
        "Eddington mass feeding rate;critical accretion rate",
    ],
    "eddington_luminosity_erg_s": [
        "Radiation balance luminosity for a black hole mass",
        "Eddington limit;maximum steady luminosity",
    ],
    "eddington_luminosity_opacity_erg_s": [
        "Radiation balance luminosity for a mass and specified gas opacity",
        "opacity Eddington limit;radiation force balance",
    ],
    "electron_density_cm3": [
        "Electron density from a sulfur or oxygen doublet line ratio",
        "forbidden doublet density;sulfur oxygen gas density",
    ],
    "electron_scattering_opacity_cm2_g": [
        "Gas opacity from electron scattering and hydrogen mass fraction",
        "Thomson opacity;hydrogen scattering opacity",
    ],
    "electron_temperature_oiii_k": [
        "Electron temperature from the oxygen auroral to nebular line ratio",
        "O III gas temperature;oxygen temperature diagnostic",
    ],
    "from_status": [
        "Python error record from a C status and error details",
        "C error translation;status exception record",
    ],
    "gaussian_sum_velocities": [
        "Line velocity percentiles and widths from Gaussian components",
        "Gaussian mixture line widths;model line asymmetry",
    ],
    "hbeta_log_radius_light_days": [
        "Logarithmic size of the H-beta emitting region from optical continuum light",
        "H beta broad line radius;5100 Angstrom radius relation",
    ],
    "host_log_mass_msun": [
        "Logarithmic black hole mass from a chosen host galaxy relation",
        "host scaling mass;galaxy property mass estimate",
    ],
    "ionised_gas_mass_balmer_msun": [
        "Ionised gas mass from hydrogen line luminosity and electron density",
        "Balmer gas mass;H alpha H beta gas mass",
    ],
    "ionised_gas_mass_oiii_msun": [
        "Ionised gas mass from oxygen line light, density and abundance",
        "O III gas mass;oxygen outflow mass",
    ],
    "irac_agn_selected": [
        "Infrared colour selection of active nuclei using four channel fluxes",
        "Donley wedge;IRAC colour selection",
    ],
    "load_env_file": [
        "Settings loaded from a caller named environment text file",
        "dotenv settings;configuration file loader",
    ],
    "log_cavity_power_erg_s": [
        "Logarithmic cavity power from radio luminosity using a chosen relation",
        "radio jet mechanical power;cavity heating power",
    ],
    "log_luminosity_2_10_kev_from_mir_erg_s": [
        "Logarithmic hard X-ray luminosity predicted from mid infrared light",
        "mid infrared X ray relation;12 micron X ray prediction",
    ],
    "log_luminosity_2_kev_erg_s_hz": [
        "Logarithmic X-ray spectral luminosity predicted from ultraviolet light",
        "2 keV monochromatic luminosity;UV to X ray prediction",
    ],
    "log_mass_msun_from_bulge_luminosity_k": [
        "Logarithmic black hole mass from near infrared bulge light",
        "K band bulge mass predictor;black hole near infrared scaling",
    ],
    "log_mass_msun_from_bulge_luminosity_v": [
        "Logarithmic black hole mass from visible bulge light",
        "V band bulge mass predictor;black hole visible scaling",
    ],
    "log_mass_msun_from_bulge_mass": [
        "Logarithmic black hole mass from the stellar mass of the bulge",
        "bulge black hole mass relation;central galaxy mass predictor",
    ],
    "log_mass_msun_from_fundamental_plane": [
        "Logarithmic black hole mass from radio and X-ray luminosities",
        "fundamental plane mass;radio X ray black hole mass",
    ],
    "log_mass_msun_from_stellar_mass": [
        "Logarithmic black hole mass from total galaxy stellar mass",
        "stellar black hole mass relation;total host mass predictor",
    ],
    "log_mass_msun_from_velocity_dispersion": [
        "Logarithmic black hole mass from stellar velocity dispersion",
        "M sigma relation;stellar dispersion mass",
    ],
    "log_radio_core_luminosity_erg_s": [
        "Logarithmic radio core luminosity from X-ray light and black hole mass",
        "fundamental plane radio prediction;radio core power",
    ],
    "mass_after_growth_msun": [
        "Black hole mass after steady growth at a fixed Eddington ratio",
        "exponential mass growth;black hole growth history",
    ],
    "mass_outflow_rate_msun_yr": [
        "Escaping gas mass per year from gas mass, speed and radius",
        "mass loss rate;outflow gas rate",
    ],
    "nii_class": [
        "Gas excitation class from nitrogen and oxygen to hydrogen line ratios",
        "nitrogen BPT classification;N II excitation diagram",
    ],
    "oi_class": [
        "Gas excitation class from neutral oxygen and ionised oxygen to hydrogen ratios",
        "neutral oxygen BPT classification;O I excitation diagram",
    ],
    "one_over_va_density": [
        "Number density and counting error from individual accessible survey volumes",
        "inverse volume estimator;one over Va density",
    ],
    "outflow_kinetic_power_erg_s": [
        "Kinetic power carried by escaping gas from its mass rate and velocities",
        "wind kinetic luminosity;outflow energy rate",
    ],
    "outflow_max_velocity_km_s": [
        "Maximum escaping gas speed from a line shift and dispersion",
        "maximum wind speed;outflow terminal velocity",
    ],
    "outflow_momentum_rate_dyn": [
        "Momentum carried away per second by escaping gas",
        "wind thrust;outflow momentum flux",
    ],
    "power_law_band_ratio": [
        "X-ray flux ratio between two energy bands for a photon slope",
        "X ray band conversion;power law flux conversion",
    ],
    "profile_velocities": [
        "Line velocity percentiles, widths and asymmetry from sampled flux",
        "sampled line width;observed line asymmetry",
    ],
    "radio_loudness": [
        "Radio brightness relative to ultraviolet brightness in the rest frame",
        "radio to optical ratio;radio loud quasar ratio",
    ],
    "radio_luminosity_w_hz": [
        "Radio spectral power from received flux, distance and redshift",
        "radio flux to luminosity;rest frame radio power",
    ],
    "radius_luminosity_log_radius_light_days": [
        "Logarithmic emitting region size from light and a chosen radius relation",
        "broad line radius luminosity relation;calibrated light travel size",
    ],
    "rest_frame_lag_days": [
        "Light delay in the source rest frame from observed delay and redshift",
        "rest frame reverberation lag;time dilation correction",
    ],
    "reverberation_log_mass_msun": [
        "Logarithmic black hole mass from light delay and gas line width",
        "reverberation mapping mass;time lag black hole mass",
    ],
    "salpeter_time_yr": [
        "Time for black hole mass to grow by a factor of e at a given Eddington ratio",
        "Salpeter growth time;black hole e folding time",
    ],
    "sii_class": [
        "Gas excitation class from sulfur and oxygen to hydrogen line ratios",
        "sulfur BPT classification;S II excitation diagram",
    ],
    "single_epoch_log_mass_msun": [
        "Logarithmic black hole mass from one broad line width and luminosity",
        "single spectrum black hole mass;broad emission line mass",
    ],
    "sphere_of_influence_angle_arcsec": [
        "Apparent angle of the black hole sphere of influence",
        "angular black hole influence size;resolving sphere of influence",
    ],
    "sphere_of_influence_radius_pc": [
        "Radius where black hole gravity dominates stellar motions",
        "gravitational influence radius;black hole influence size",
    ],
    "virial_log_mass_msun": [
        "Logarithmic black hole mass from a chosen broad line calibration",
        "calibrated virial mass;broad line calibration mass",
    ],
    "virial_product_msun": [
        "Mass scale from light travel delay and gas line width before a virial factor",
        "reverberation virial product;unscaled time lag mass",
    ],
    "xray_bolometric_correction": [
        "Factor converting hard X-ray light to total emitted light",
        "X ray bolometric factor;Duras correction factor",
    ],
    "xray_lf_per_dex_mpc3": [
        "Number density of nuclei at an X-ray luminosity and redshift",
        "X ray luminosity function;Ueda LDDE population",
    ],
    "xray_luminosity_erg_s": [
        "Hard X-ray emitted power from received flux, distance and redshift",
        "X ray flux to luminosity;hard X ray power",
    ],
}


def rows(path: Path) -> list[dict[str, str]]:
    """Read existing generated oracle rows."""
    with path.open(encoding="utf-8") as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def example(name: str) -> dict:
    """Use an oracle input, or the documented Python call where one is available."""
    base = name.removesuffix("_budget")
    fn = getattr(PACKAGE, base)
    doc = inspect.getdoc(fn) or ""
    arguments = {}
    if "Example: pyrmathagn." in doc:
        call = ast.parse(doc.split("Example: ")[1], mode="eval").body
        if not isinstance(call, ast.Call):
            message = f"{base}: the documented example must be a function call"
            raise ValueError(message)
        arguments = {
            kw.arg: ast.literal_eval(
                kw.value.args[0] if isinstance(kw.value, ast.Call) else kw.value
            )
            for kw in call.keywords
            if not isinstance(kw.value, ast.Name)
        }
    positional = [
        p for p in inspect.signature(fn).parameters.values() if p.kind == p.POSITIONAL_OR_KEYWORD
    ]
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
        return dict(
            zip(
                (p.name for p in positional),
                (float(row[k]) for k in ("L", "M", "cos")),
                strict=True,
            )
        )
    return documented_example(base) or composite_example(base, arguments)


def documented_example(base: str) -> dict:
    """Read literal Rust examples from the user function page as Python arguments."""
    page = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    fn = getattr(PACKAGE, base)
    parameters = [
        p.name
        for p in inspect.signature(fn).parameters.values()
        if p.kind == p.POSITIONAL_OR_KEYWORD
    ]
    for call in re.findall(r"\b" + re.escape(base) + r"\(([^()]*)\)", page):
        text = call.replace("&[", "[").replace("BroadLine::HBeta", "1")
        text = text.replace("GasMassLine::Hbeta", "0")
        try:
            values = ast.literal_eval("[" + text + "]")
            arguments = dict(zip(parameters, values, strict=True))
            fn(**arguments)
        except (ValueError, TypeError, SyntaxError):
            continue
        return arguments
    return {}


def composite_example(base: str, arguments: dict) -> dict:
    """Read profile inputs from the outflow oracle."""
    if base == "hbeta_log_radius_light_days":
        row = next(
            r
            for r in rows(ROOT / "tests/data/virial.tsv")
            if r["function"] == "radius_luminosity_log_radius_light_days"
        )
        return {"luminosity_5100_erg_s": float(row["args"])}
    if base in {"profile_velocities", "gaussian_sum_velocities"}:
        kind = "profile" if base == "profile_velocities" else "gauss"
        row = next(r for r in rows(ROOT / "tests/data/outflow.tsv") if r["kind"] == kind)
        values = [float(x) for x in row["arguments"].split(";")]
        if kind == "profile":
            half = len(values) // 2
            return {"velocity_km_s": values[:half], "flux": values[half:]}
        return {"components": [values[i : i + 3] for i in range(0, len(values), 3)]}
    return arguments


def related_example(base: str) -> dict:
    """Reuse scalar oracle inputs for wrappers and enum-selected relations."""
    aliases = {
        "ionised_gas_mass_balmer_msun": ("outflow", "mass_balmer:carniani15_mass_hbeta", [0]),
        "ionised_gas_mass_oiii_msun": ("outflow", "mass_oiii:carniani15_mass_oiii", []),
        "mass_outflow_rate_msun_yr": ("outflow", "rate:3", []),
        "outflow_kinetic_power_erg_s": ("outflow", "kinetic_power", []),
        "outflow_momentum_rate_dyn": ("outflow", "momentum_rate", []),
        "reverberation_log_mass_msun": ("virial", "fwhm", [0]),
        "bolometric_luminosity_continuum_erg_s": ("bolometric", "shen11_bc_dr7_5100", [0]),
        "log_mass_msun_from_velocity_dispersion": ("scaling", "kh13_msigma", []),
        "log_mass_msun_from_bulge_mass": ("scaling", "kh13_mbulge", []),
        "log_mass_msun_from_bulge_luminosity_k": ("scaling", "kh13_mlk", []),
        "log_mass_msun_from_bulge_luminosity_v": ("scaling", "gultekin09_ml_v", []),
        "log_mass_msun_from_stellar_mass": ("scaling", "gsh20_mstar_all_lim", []),
    }
    if base not in aliases:
        return {}
    file, key, prefix = aliases[base]
    row = next(
        r for r in rows(ROOT / f"tests/data/{file}.tsv") if r.get("name", r.get("set")) == key
    )
    values = [float(x) for x in row.get("args", row.get("arguments", "")).split(";")]
    names = [
        p.name
        for p in inspect.signature(getattr(PACKAGE, base)).parameters.values()
        if p.kind == p.POSITIONAL_OR_KEYWORD
    ]
    return dict(zip(names, prefix + values, strict=True))


def special_arguments(name: str) -> dict:
    """Supply documented composite examples (functions.md and Python settings docs)."""
    examples = {
        "calibrations": {},
        "from_status": {"status": 10, "detail": {}},
        "load_env_file": {"path": "python/pyrmathagn/py.typed"},
        "double_power_law_mag_parameters": {
            "phi_star_per_dex": 1e-6,
            "gamma_1": 0.5,
            "gamma_2": 2.5,
        },
        "one_over_va_density": {"accessible_volumes_mpc3": [1e6, 2e6, 4e6], "bin_width": 0.5},
        "binned_density": {"count": 25, "nodes": [43, 43.5], "accessible_volumes_mpc3": [1e8, 1e8]},
        "irac_agn_selected": dict(
            zip((f"flux_density_ch{i}" for i in range(1, 5)), [1, 1.5, 2.5, 4.5], strict=True)
        ),
    }
    return examples.get(name, {})


def input_unit(name: str) -> str:
    """Use argument suffix units and the dimensionless conventions of PLAN.md."""
    for suffix, unit in (
        ("erg_s_hz", "erg/s/Hz"),
        ("erg_s_cm2", "erg/s/cm^2"),
        ("erg_s", "erg/s"),
        ("cm2_g", "cm^2/g"),
        ("km_s", "km/s"),
        ("msun_yr", "Msun/yr"),
        ("msun", "Msun"),
        ("mpc3", "Mpc^3"),
        ("mpc", "Mpc"),
        ("kpc", "kpc"),
        ("lsun", "Lsun"),
        ("days", "day"),
        ("yr", "yr"),
        ("cm3", "cm^-3"),
        ("ghz", "GHz"),
        ("jy", "Jy"),
        ("kev", "keV"),
    ):
        if name.endswith(suffix):
            return f"dex (log10 {unit})" if name.startswith("log_") else unit
    special = {
        "log_luminosity": "dex (same luminosity unit)",
        "log_luminosity_star": "dex (same luminosity unit)",
        "absolute_magnitude": "mag",
        "magnitude_star": "mag",
        "phi_star": "Mpc^-3 dex^-1",
        "phi_star_per_dex": "Mpc^-3 dex^-1",
        "phi_star_per_mag": "Mpc^-3 mag^-1",
        "bin_width": "dex or mag",
        "nodes": "dex or mag",
        "host_property": "calibration reference unit (km/s, Msun or Lsun)",
        "flux": "common flux unit",
        "components": "(common integrated flux unit, km/s, km/s)",
    }
    if name.startswith("flux_density_ch"):
        return "common flux density unit"
    return special.get(name, "1")


def input_meaning(name: str) -> str:
    """Explain controls and logarithmic conventions from docs/python.md."""
    meanings = {
        "settings": "Optional settings override; null uses package settings",
        "correlation": "Optional input correlation matrix; null means independent inputs",
        "budget": "Return the uncertainty parts when true",
        "set_key": "Named calibration key from calibrations()",
        "line": "Emission line enum; see the Python Line values",
        "width_kind": "WidthKind: 0 FWHM, 1 line dispersion",
        "band": "Band: 0 at 5100, 1 at 3000, 2 at 1350 Angstrom",
        "doublet": "Doublet: 0 S II, 1 O II",
        "components": "Each component is integrated flux, centroid velocity, dispersion",
        "ratio": "Diagnostic line ratio as defined by the selected doublet or temperature relation",
        "nodes": "Increasing luminosity or magnitude coordinates of the volume integral",
        "flux": "Nonnegative sampled flux on the velocity grid; normalization cancels",
        "path": "Caller supplied path of an environment text file",
        "detail": "C error Detail fields; absent fields are zero",
        "text": "Optional configuration text used to locate the error",
        "file": "Optional source filename in the error",
        "status": "C interface status code",
    }
    if name in meanings:
        return meanings[name]
    meaning = name.replace("_", " ")
    return "Base ten logarithm of " + meaning[4:] if name.startswith("log_") else meaning


def output_unit(name: str, spec: dict[str, str]) -> str:
    """Normalize the documented result units without treating a class as a physical quantity."""
    if name in {
        "calibrations",
        "from_status",
        "load_env_file",
        "irac_agn_selected",
        "nii_class",
        "sii_class",
        "oi_class",
        "combined_class",
        "dimensionless_accretion_rate_thin_disc",
    }:
        return "1"
    if name in {"one_over_va_density", "binned_density"}:
        return "Mpc^-3 per dex or per mag"
    if name == "double_power_law_per_dex":
        return "Mpc^-3 dex^-1"
    if name == "double_power_law_per_mag":
        return "Mpc^-3 mag^-1"
    raw = spec.get("unit", spec.get("units", "1")).split(";")[0]
    return {
        "none": "1",
        "dimensionless": "1",
        "solar masses": "Msun",
        "parsec": "pc",
        "arcsecond": "arcsec",
    }.get(raw, raw)


def output_fields(name: str, base: str, units: str, outputs: list) -> list:
    """Describe fields of structured Python results."""
    if name.endswith("_budget"):
        outputs += [
            {"name": part, "unit": units, "meaning": meaning}
            for part, meaning in (
                ("from_inputs", "Standard deviation from the measured inputs"),
                ("from_settings", "Standard deviation from calibration and settings"),
                ("scatter", "Intrinsic scatter contribution"),
                ("total", "Combined standard deviation"),
            )
        ]
        outputs += [{"name": "warning", "unit": "1", "meaning": "Optional range warning"}]
    if base in {"profile_velocities", "gaussian_sum_velocities"}:
        outputs = [
            {
                "name": field,
                "unit": "1" if field == "asymmetry" else "km/s",
                "meaning": field.replace("_km_s", "").replace("_", " "),
            }
            for field in PACKAGE.LineVelocities._fields
        ]
    if base == "double_power_law_mag_parameters":
        outputs = [
            {
                "name": field,
                "unit": "Mpc^-3 mag^-1" if field.startswith("phi") else "1",
                "meaning": field.replace("_", " "),
            }
            for field in PACKAGE.MagParameters._fields
        ]
    if base in {"one_over_va_density", "binned_density"}:
        outputs += [
            {"name": "std_dev", "unit": units, "meaning": "Counting standard deviation"},
            {"name": "warning", "unit": "1", "meaning": "Optional range warning"},
        ]
    if base == "load_env_file":
        outputs = [{"name": "yaml", "unit": "1", "meaning": "Full settings as YAML text"}]
    if base == "from_status":
        outputs = [
            {"name": field, "unit": "1", "meaning": field.replace("_", " ")}
            for field in ("kind", "line", "key", "reason", "file")
        ]
    return outputs


def main() -> None:
    """Write the catalogue with generated examples; check_assistant writes the package copy."""
    descriptions = DESCRIPTIONS
    bibliography = tomllib.loads((ROOT / "docs/bibliography/functions.toml").read_text())
    functions = CHECK["public"](PACKAGE)
    entries = []
    for name, function in sorted(functions.items()):
        base = name.removesuffix("_budget")
        path = ROOT / f"spec/functions/{base}.yaml"
        spec = (
            dict(line.split(": ", 1) for line in path.read_text().splitlines() if ": " in line)
            if path.exists()
            else {}
        )
        summary, aliases = descriptions[base]
        if name.endswith("_budget"):
            summary = "Uncertainty parts for " + summary[0].lower() + summary[1:]
            summary = summary.replace("Logarithmic", "Log").replace("logarithmic", "log")
            if len(summary) > CHECK["SUMMARY"]:
                summary = "Uncertainty parts: " + descriptions[base][1].split(";")[0]
        args = example(name)
        args.update(related_example(base))
        args.update(special_arguments(base))
        group = spec.get("module", "eddington" if "thin_disc" in base else "package")
        units = output_unit(base, spec)
        outputs = [{"name": "value", "unit": units, "meaning": descriptions[base][0]}]
        outputs = output_fields(name, base, units, outputs)
        other = aliases.split(";")
        if base not in {"calibrations", "from_status", "load_env_file"}:
            other.append("RMAGN_" + name.upper())
        record = bibliography.get(base, {})
        while record.get("kind") == "same-as":
            record = bibliography[record["of"]]
        source = record.get("refs", [{}])[0].get("work")
        if not source:
            source = (
                "definition"
                if record.get("kind") == "definition" or group == "package"
                else "derivation"
            )
        entries.append(
            {
                "function": name,
                "summary": summary,
                "other_names": other,
                "group": group,
                "whole_task": base
                not in {
                    "double_power_law_mag_parameters",
                    "demarcation_log_ratio",
                    "virial_product_msun",
                    "calibrations",
                    "from_status",
                    "load_env_file",
                },
                "inputs": [
                    {
                        "name": n,
                        "unit": input_unit(n),
                        "meaning": (
                            "Balmer gas line: 0 H-beta, 1 H-alpha"
                            if n == "line" and base == "ionised_gas_mass_balmer_msun"
                            else input_meaning(n)
                        ),
                    }
                    for n in inspect.signature(function).parameters
                ],
                "outputs": outputs,
                "forms": [
                    base + suffix for suffix in CHECK["FORMS"] if hasattr(PACKAGE, base + suffix)
                ],
                "example": {"arguments": args},
                "source": source,
            }
        )
    groups = [
        {"id": key, "title": title}
        for key, title in (
            ("eddington", "Radiation limits and black hole growth"),
            ("virial", "Broad line masses and delays"),
            ("bolometric", "Total light and optical to X-ray relations"),
            ("xray", "X-ray flux and luminosity"),
            ("radio", "Radio emission and jets"),
            ("scaling", "Host galaxy mass relations"),
            ("diagnostics", "Gas excitation, density and temperature"),
            ("outflow", "Line profiles and escaping gas"),
            ("lf", "Population densities and selection"),
            ("package", "Package settings and errors"),
        )
    ]
    data = {"library": "pyrmathagn", "groups": groups, "functions": entries}
    (ROOT / CHECK["DATA"]).write_text(json.dumps(data) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
