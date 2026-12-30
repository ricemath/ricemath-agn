"""Writes the function table of python/README.md (between the marks `<!-- functions:start -->` and
`<!-- functions:end -->`) from python/pyrmathagn/functions.py and spec/functions/*.yaml.
`--check` fails when the file on disk differs. Run: python3 -I tools/gen_python_readme.py"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
README = ROOT / "python" / "README.md"
FUNCTIONS = ROOT / "python" / "pyrmathagn" / "functions.py"
START, END = "<!-- functions:start -->", "<!-- functions:end -->"
HAND = [
    ("profile_velocities(velocity_km_s, flux)", "km/s (`LineVelocities`; asymmetry has no unit)"),
    ("gaussian_sum_velocities(components)", "km/s (`LineVelocities`)"),
    ("double_power_law_mag_parameters(phi_star_per_dex, gamma_1, gamma_2)", "`MagParameters` (per mag)"),
    ("one_over_va_density(accessible_volumes_mpc3, bin_width)", "Mpc^-3 (with standard deviation)"),
    ("binned_density(count, nodes, accessible_volumes_mpc3)", "Mpc^-3 (with standard deviation)"),
]
BATCH = [
    ("virial_log_mass_msun_batch(set_key, line_width_km_s, luminosity_erg_s)", "log10 solar masses"),
    ("single_epoch_log_mass_msun_batch(line, line_width_km_s, luminosity_erg_s)", "log10 solar masses"),
    ("eddington_ratio_batch(luminosity_bol_erg_s, mass_msun)", "1"),
    ("bolometric_luminosity_continuum_erg_s_batch(band, luminosity_erg_s)", "erg/s"),
    ("nii_class_batch(log_nii_ha, log_oiii_hb)", "`Class` codes (`array('i')`)"),
    ("sii_class_batch(log_sii_ha, log_oiii_hb)", "`Class` codes (`array('i')`)"),
    ("oi_class_batch(log_oi_ha, log_oiii_hb)", "`Class` codes (`array('i')`)"),
    ("double_power_law_per_dex_batch(log_luminosity, log_luminosity_star, phi_star, gamma_1, gamma_2)",
     "unit of `phi_star`"),
    ("double_power_law_per_mag_batch(absolute_magnitude, magnitude_star, phi_star_per_mag, alpha, beta)",
     "unit of `phi_star_per_mag`"),
    ("bolometric_lf_per_dex_mpc3_batch(log_luminosity_bol_erg_s, redshift)", "Mpc^-3 dex^-1"),
]


def unit_of(name):
    path = ROOT / "spec" / "functions" / (name + ".yaml")
    if path.is_file():
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.startswith("unit:"):
                return line.split(":", 1)[1].strip() or "1"
    return "see the docstring"


def table():
    rows = ["| Call | Result unit |", "|---|---|"]
    text = FUNCTIONS.read_text(encoding="utf-8")
    for m in re.finditer(r"^def (\w+)\((.*?)\) ->", text, re.MULTILINE):
        name, params = m.group(1), m.group(2)
        if name == "calibrations" or name.endswith("_budget"):
            continue
        args = [p.split(":")[0].strip() for p in params.split(", *")[0].split(",") if p.strip() and p.strip() != "*"]
        rows.append(f"| `{name}({', '.join(args)})` | {unit_of(name)} |")
    rows += [f"| `{c}` | {u} |" for c, u in HAND + BATCH]
    return "\n".join(rows)


def build(text):
    i, j = text.index(START) + len(START), text.index(END)
    return text[:i] + "\n" + table() + "\n" + text[j:]


def main():
    old = README.read_text(encoding="utf-8")
    new = build(old)
    if "--check" in sys.argv:
        if old != new:
            sys.exit("python/README.md function table differs: run tools/gen_python_readme.py")
        return
    README.write_text(new, encoding="utf-8")


main()
