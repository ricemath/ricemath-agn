"""Writes tests/data/virial.tsv: reference values of the virial mass and radius-luminosity functions (mpmath, 50 digits).

Usage: python3 -I tools/oracle/virial.py > tests/data/virial.tsv

Written from the equations of the task text (M = f c tau W^2 / (G Msun); the linear-in-log forms of the
calibration kinds). It shares no code with the crate. Columns (tab): function, set, arguments (;), value,
gradient over the arguments (;), standard deviation of the settings or coefficients (one sigma, first order).
The set "custom" has a standard deviation on every coefficient (it is built in the test from the same numbers).
"""
from functools import partial

from mpmath import diff, log10, mp, mpf, sqrt, workdps

C = mpf(299792458)
GM = mpf("1.3271244e20")
LOGF = {"fwhm": (mpf("0.05"), mpf("0.12")), "sigma": (mpf("0.65"), mpf("0.12"))}


def vp(t, w, c=C, gm=GM):
    return c * t * 86400 * (w * 1000) ** 2 / gm


def virial(zp, co, lf, a, b, l0, w0):
    """Each argument is a pair (value, standard deviation)."""
    return {"zp": zp, "co": co, "lf": lf, "a": a, "b": b, "l0": l0, "w0": w0}


def vset(zp, zpsd, a, l0, b, w0, lf="0", lfsd="0"):
    zero = mpf(0)
    return virial((mpf(zp), mpf(zpsd)), (mpf(1), zero), (mpf(lf), mpf(lfsd)), (mpf(a), zero), (mpf(b), zero),
                  (mpf(l0), zero), (mpf(w0), zero))


SETS = {
    "vp06_hbeta_fwhm_l5100": vset("6.91", "0.02", "0.5", "1e44", "2", "1000"),
    "vp06_hbeta_fwhm_lhbeta": vset("6.67", "0.03", "0.63", "1e42", "2", "1000"),
    "vp06_civ_fwhm_l1350": vset("6.66", "0.01", "0.53", "1e44", "2", "1000"),
    "vp06_civ_sigma_l1350": vset("6.73", "0.01", "0.53", "1e44", "2", "1000"),
    "vo09_mgii_fwhm_l3000": vset("6.86", "0", "0.5", "1e44", "2", "1000"),
    "shen11_mgii": vset("0.740", "0", "0.62", "1e44", "2", "1"),
    "shen11_eq10_halpha": vset("0.379", "0", "0.43", "1e42", "2.1", "1"),
    "woo15_halpha_fwhm": vset("6.544", "0", "0.46", "1e42", "2.06", "1000", "0.05", "0.12"),
    "woo15_halpha_sigma": vset("6.561", "0", "0.46", "1e42", "2.06", "1000", "0.65", "0.12"),
    "shen24_se_hbeta": vset("0.85", "0", "0.5", "1e44", "2", "1"),
    "shen24_se_mgii": vset("-2.05", "0", "0.6", "1e45", "3", "1"),
    "shen24_se_civ": vset("1.40", "0", "0.5", "1e45", "2", "1"),
    "custom": virial((mpf("1.5"), mpf("0.1")), (mpf(3), mpf("0.2")), (mpf("0.3"), mpf("0.05")),
                  (mpf("0.6"), mpf("0.03")), (mpf("1.7"), mpf("0.04")), (mpf("1e44"), mpf("1e43")),
                  (mpf(1000), mpf(100))),
}
ONE = (mpf(1), mpf(0))
RSETS = {
    "bentz13_rl_all": {"zp": (mpf("1.527"), mpf("0.031")), "co": ONE, "a": (mpf("0.533"), mpf("0.035")),
                       "l0": (mpf("1e44"), mpf(0)), "unit": ONE},
    "bentz13_rl_clean": {"zp": (mpf("1.555"), mpf("0.024")), "co": ONE, "a": (mpf("0.542"), mpf("0.027")),
                         "l0": (mpf("1e44"), mpf(0)), "unit": ONE},
    "shen24_rl_hbeta": {"zp": (mpf("1.458"), mpf("0.038")), "co": ONE, "a": (mpf("0.41"), mpf("0.07")),
                        "l0": (mpf("1e44"), mpf(0)), "unit": ONE},
    "shen24_rl_mgii": {"zp": (mpf("2.086"), mpf("0.031")), "co": ONE, "a": (mpf("0.31"), mpf("0.06")),
                       "l0": (mpf("1e45"), mpf(0)), "unit": ONE},
    "shen24_rl_civ": {"zp": (mpf("1.840"), mpf("0.075")), "co": ONE, "a": (mpf("0.32"), mpf("0.11")),
                      "l0": (mpf("1e45"), mpf(0)), "unit": ONE},
    "custom": {"zp": (mpf("0.8"), mpf("0.1")), "co": (mpf(2), mpf("0.1")), "a": (mpf("0.7"), mpf("0.02")),
               "l0": (mpf("1e43"), mpf("1e42")), "unit": (mpf("1.5"), mpf("0.1"))},
}


def mass(p, w, lum):
    return p["zp"] + log10(p["co"]) + p["lf"] + p["a"] * log10(lum / p["l0"]) + p["b"] * log10(w / p["w0"])


def radius(p, lum):
    return p["zp"] + log10(p["co"] * p["unit"]) + p["a"] * log10(lum / p["l0"])


def fmt(t):
    return str(mp.nstr(t, 30))


def grad_and_sd(fun, args, params):
    """Gradient over the arguments and the one-sigma effect of the parameters; fun(args, values)."""
    values = {k: v[0] for k, v in params.items()}

    def at_arg(i, t):
        a = list(args)
        a[i] = t
        return fun(a, values)

    def at_par(k, t):
        return fun(args, values | {k: t})

    grad = [diff(partial(at_arg, i), args[i]) for i in range(len(args))]
    var = sum((diff(partial(at_par, k), values[k]) * params[k][1]) ** 2 for k in params)
    return grad, sqrt(var)


def emit(name, key, args, value, grad, sd):
    print("\t".join([name, key, ";".join(fmt(a) for a in args), fmt(value), ";".join(fmt(g) for g in grad), fmt(sd)]))


def main():
    print("function\tset\targs\tvalue\tgradient\tsettings_sd")
    for t, w in (("1", "1000"), ("12.5", "2300"), ("80", "6000")):
        a = [mpf(t), mpf(w)]
        grad = [diff(partial(vp, w=a[1]), a[0]), diff(partial(vp, a[0]), a[1])]
        emit("virial_product_msun", "-", a, vp(a[0], a[1]), grad, 0)
        for kind, (lf, sd) in LOGF.items():
            par = {"c": (C, mpf(0)), "gm": (GM, mpf(0)), "lf": (lf, sd)}

            def f(x, v):
                return log10(vp(x[0], x[1], v["c"], v["gm"])) + v["lf"]

            g, s = grad_and_sd(f, a, par)
            emit("reverberation_log_mass_msun", kind, a, f(a, {k: v[0] for k, v in par.items()}), g, s)
    for key, p in SETS.items():
        for w, lum in (("4000", "1e44"), ("1500", "3.3e45"), ("9000", "2e42")):
            a = [mpf(w), mpf(lum)]

            def f(x, v):
                return mass(v, x[0], x[1])

            g, s = grad_and_sd(f, a, p)
            emit("virial_log_mass_msun", key, a, f(a, {k: v[0] for k, v in p.items()}), g, s)
    for key, p in RSETS.items():
        for lum in ("1e44", "5e42", "2e46"):
            a = [mpf(lum)]

            def f(x, v):
                return radius(v, x[0])

            g, s = grad_and_sd(f, a, p)
            emit("radius_luminosity_log_radius_light_days", key, a, f(a, {k: v[0] for k, v in p.items()}), g, s)


with workdps(50):
    main()
