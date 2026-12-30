"""Writes tests/data/eddington.tsv: reference values of the module `eddington` (mpmath, 50 digits).

Usage: python3 -I tools/oracle/eddington.py spec/constants.tsv > tests/data/eddington.tsv

Written from the equations of the task text; it shares no code with the crate. Constants come from
spec/constants.tsv. Columns (tab): case, function, settings (mu_e;eta;kE), inputs (;), value,
gradient over the inputs (;), settings_sd (square root of the sum of (d value / d x * sd)^2 over
the settings that the function reads, with the standard deviations of spec/constants.tsv and
SETTING_SD below). Derivatives are taken from the equations with mpmath `diff`.
"""
import sys

from mpmath import diff, exp, mp, mpf, pi, sqrt, workdps

SETTING_SD = {"mu": mpf("0.1"), "eta": mpf("0.02"), "kE": mpf("0.03")}
C = {}
SD = {}
with open(sys.argv[1], encoding="utf-8") as fh:
    LINES = fh.read().splitlines()[1:]
for line in LINES:
    f = line.split("\t")
    C[f[1]] = mpf(f[2])
    SD[f[1]] = mpf(f[3])
KEYS = list(C) + ["mu", "eta", "kE"]
ERG = mpf(10) ** 7


def a_lum(x, mass):
    return (ERG * 4 * pi * x["solar_mass_parameter"] * mass * x["proton_mass"]
            * x["speed_of_light"] * x["mu"] / x["thomson_cross_section"])


def msun(x):
    return x["solar_mass_parameter"] / x["gravitational_constant"]


def tau0(x):
    e = x["eta"]
    return e / (1 - e) * x["thomson_cross_section"] * x["speed_of_light"] / (
        4 * pi * x["gravitational_constant"] * x["proton_mass"] * x["mu"] * x["julian_year"])


FUNCTIONS = {
    "a": ("eddington_luminosity_erg_s", lambda x, v: a_lum(x, v[0])),
    "b": ("eddington_luminosity_opacity_erg_s",
          lambda x, v: ERG * 4 * pi * x["solar_mass_parameter"] * v[0] * x["speed_of_light"]
          / (v[1] * mpf("0.1"))),
    "c": ("electron_scattering_opacity_cm2_g",
          lambda x, v: x["thomson_cross_section"] * (1 + v[0]) / (2 * x["atomic_mass_constant"]) * 10),
    "d": ("eddington_ratio", lambda x, v: v[0] / a_lum(x, v[1])),
    "e": ("accretion_rate_msun_yr",
          lambda x, v: v[0] / ERG / (x["eta"] * x["speed_of_light"] ** 2) * x["julian_year"] / msun(x)),
    "f": ("eddington_accretion_rate_msun_yr",
          lambda x, v: a_lum(x, v[0]) / ERG / (x["kE"] * x["speed_of_light"] ** 2)
          * x["julian_year"] / msun(x)),
    "g": ("salpeter_time_yr", lambda x, v: tau0(x) / v[0]),
    "h": ("mass_after_growth_msun", lambda x, v: v[0] * exp(v[2] / (tau0(x) / v[1]))),
}
INPUTS = {
    "a": [["1"], ["1e8"], ["3.7e9"]],
    "b": [["1", "0.4"], ["1e8", "0.34"], ["2.5e6", "1.2"]],
    "c": [["0"], ["0.7"], ["1"]],
    "d": [["1e46", "1e8"], ["3e44", "5e7"], ["1e40", "1e3"]],
    "e": [["1e46"], ["2.5e44"], ["1e40"]],
    "f": [["1e8"], ["3e6"], ["1"]],
    "g": [["1"], ["0.3"], ["2.5"]],
    "h": [["1e6", "1", "4.5e7"], ["1e7", "0.3", "1e8"], ["1e5", "0.8", "0"]],
}
SETTINGS = [("1", "0.1", "0.1"), ("1.2", "0.15", "0.5"), ("2.5", "0.3", "1")]
SDS = SD.copy()
SDS.update(SETTING_SD)


def fmt(t) -> str:
    return str(mp.nstr(t, 30))


def main():
    case = 0
    print("case\tfunction\tsettings\tinputs\tvalue\tgradient\tsettings_sd")
    for k, (name, f) in FUNCTIONS.items():
        for si, st in enumerate(SETTINGS):
            for ii, ins in enumerate(INPUTS[k]):
                if si > 0 and ii != 1:
                    continue
                x = C.copy()
                x["mu"], x["eta"], x["kE"] = (mpf(t) for t in st)
                v = [mpf(t) for t in ins]
                value = f(x, v)
                grad = []
                for i in range(len(v)):
                    def one(t, i=i, f=f, x=x, v=v):
                        w = list(v)
                        w[i] = t
                        return f(x, w)
                    grad.append(diff(one, v[i]))
                var = mpf(0)
                for key in KEYS:
                    if SDS.get(key, 0) == 0:
                        continue

                    def vary(t, key=key, f=f, x=x, v=v):
                        y = x.copy()
                        y[key] = t
                        return f(y, v)
                    var += (diff(vary, x[key]) * SDS[key]) ** 2
                case += 1
                print("\t".join([f"{k}{case}", name, ";".join(st), ";".join(ins),
                                 fmt(value), ";".join(fmt(g) for g in grad),
                                 fmt(sqrt(var))]))


with workdps(50):
    main()
