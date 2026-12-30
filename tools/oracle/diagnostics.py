"""Writes tests/data/diagnostics.tsv: reference values of the emission-line diagnostics (mpmath, 50 digits).

Usage: python3 -I tools/oracle/diagnostics.py > tests/data/diagnostics.tsv

Written from the equations of the task text; it shares no code with the crate. The coefficients of the named
sets are read from spec/calibrations/shipped.tsv. Columns (tab): function, set, arguments (;), value, gradient
over the arguments (;), standard deviation that the coefficients give when each coefficient has a standard
deviation of 1 per cent of its absolute value (one sigma, first order, independent coefficients). The
derivatives come from mpmath numerical differentiation at 50 digits, not from the formulas of the crate.
"""
import os

from mpmath import diff, log, mp, mpf, sqrt, workdps

HYPERBOLAS = ("k01_maxsb_nii", "k01_maxsb_sii", "k01_maxsb_oi", "ka03_sf_nii")
LINES = ("schawinski07_nii", "ke06_seyfert_liner_sii", "ke06_seyfert_liner_oi")
DENSITIES = ("sanders16_sii", "sanders16_oii")
TEMPERATURE = "proxauf14_oiii_temperature"
NAMES = {
    "hyperbola": ["a", "b", "c"],
    "line": ["slope", "intercept"],
    "density": ["a", "b", "c"],
    "temperature": ["a", "b", "c", "d", "e"],
}


def fmt(x):
    return str(mp.nstr(x, 30))


def load():
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "spec", "calibrations", "shipped.tsv")
    sets = {}
    with open(path) as fh:
        lines = fh.read().splitlines()[1:]
    for line in lines:
        f = line.split("\t")
        sets.setdefault(f[0], {})[f[1]] = mpf(f[2])
    return sets


def hyperbola(p, x):
    return p[0] / (x + p[1]) + p[2]


def line(p, x):
    return p[0] * x + p[1]


def density(p, r):
    return (p[2] * r - p[0] * p[1]) / (p[0] - r)


def temperature(p, ratio):
    r = log(ratio) / log(10)
    return p[0] / (r - p[1]) + p[2] - p[3] * r + p[4] * r * r


def coefficient_sd(f, p, args):
    total = mpf(0)
    for i, v in enumerate(p):
        total += (diff(lambda t, i=i: f(p[:i] + [t] + p[i + 1:], *args), v) * abs(v) / 100) ** 2
    return sqrt(total)


def emit(name, key, f, p, args):
    value = f(p, *args)
    grad = [diff(lambda t, j=j: f(p, *(args[:j] + [t] + args[j + 1:])), args[j]) for j in range(len(args))]
    print("\t".join([name, key, ";".join(fmt(a) for a in args), fmt(value), ";".join(fmt(g) for g in grad),
                     fmt(coefficient_sd(f, p, args))]))


def main():
    sets = load()
    print("function\tset\targuments\tvalue\tgradient\tstd_dev")
    for key in HYPERBOLAS:
        p = [sets[key][n] for n in NAMES["hyperbola"]]
        pole = -p[1]
        for dx in (mpf("-3"), mpf("-1.2"), mpf("-0.3"), mpf("-0.01")):
            x = pole + dx
            emit("demarcation_log_ratio", key, hyperbola, p, [x])
            emit("demarcation_excess_dex", key, lambda q, x, y: y - hyperbola(q, x), p, [x, mpf("0.35")])
    for key in LINES:
        p = [sets[key][n] for n in NAMES["line"]]
        for x in (mpf("-2"), mpf("-0.4"), mpf("0.7")):
            emit("demarcation_log_ratio", key, line, p, [x])
            emit("demarcation_excess_dex", key, lambda q, x, y: y - line(q, x), p, [x, mpf("0.35")])
    for key in DENSITIES:
        p = [sets[key][n] for n in NAMES["density"]]
        lo, hi = sets[key]["ratio_min"], sets[key]["ratio_max"]
        for t in (mpf("0.001"), mpf("0.2"), mpf("0.5"), mpf("0.9"), mpf("0.999")):
            emit("electron_density_cm3", key, density, p, [lo + (hi - lo) * t])
    p = [sets[TEMPERATURE][n] for n in NAMES["temperature"]]
    for ratio in (mpf(8), mpf(15), mpf(40), mpf(100), mpf(300), mpf(1000)):
        emit("electron_temperature_oiii_k", TEMPERATURE, temperature, p, [ratio])


with workdps(50):
    main()
