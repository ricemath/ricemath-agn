"""Writes tests/data/lf.tsv: reference values of the luminosity functions (mpmath, 50 digits).

Usage: python3 -I tools/oracle/lf.py > tests/data/lf.tsv

Written from the equations of the task text; it shares no code with the crate. The coefficients of the named
sets are read from spec/calibrations/shipped.tsv. Columns (tab): function, arguments (;), value, gradient over the
arguments (;), standard deviation that the set coefficients give (one sigma, first order, independent
coefficients, with the standard deviations of shipped.tsv; 0 for a function with no set). The derivatives come
from mpmath numerical differentiation at 50 digits, not from the formulas of the crate.
"""
import os

from mpmath import diff, log, mp, mpf, sqrt, workdps

LN10 = log(10)


def fmt(x):
    return str(mp.nstr(x, 30))


def load():
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "spec", "calibrations", "shipped.tsv")
    sets = {}
    with open(path) as fh:
        for line in fh.read().splitlines()[1:]:
            f = line.split("\t")
            sets.setdefault(f[0], {})[f[1]] = (mpf(f[2]), mpf(f[3]))
    return sets


def dpl_dex(x, ls, phi, g1, g2):
    r = mpf(10) ** (x - ls)
    return phi / (r ** g1 + r ** g2)


def dpl_mag(m, ms, phi, al, be):
    d = m - ms
    return phi / (mpf(10) ** (mpf(2) / 5 * (al + 1) * d) + mpf(10) ** (mpf(2) / 5 * (be + 1) * d))


def bol(c, logl, z):
    xi = log((1 + z) / (1 + c["reference_redshift"])) / LN10
    ls = c["log_luminosity_star_0"] + c["k_l1"] * xi + c["k_l2"] * xi ** 2 + c["k_l3"] * xi ** 3
    g1 = c["gamma_1_0"] * mpf(10) ** (c["k_gamma_1"] * xi)
    g2 = 2 * c["gamma_2_0"] / (mpf(10) ** (c["k_gamma_2_1"] * xi) + mpf(10) ** (c["k_gamma_2_2"] * xi))
    phi = mpf(10) ** c["log_phi_star"]
    lrel = logl - log(c["luminosity_unit_erg_s"]) / LN10
    return dpl_dex(lrel, ls, phi, g1, g2)


def xray(c, logl, z):
    base = dpl_dex(logl, c["log_luminosity_star"], c["density"], c["gamma_1"], c["gamma_2"])
    p1 = c["p1"] + c["beta_1"] * (logl - c["log_luminosity_p"])
    zc1 = c["redshift_1"] * mpf(10) ** (c["alpha_1"] * (logl - c["log_luminosity_a1"])) if logl <= c["log_luminosity_a1"] else c["redshift_1"]
    zc2 = c["redshift_2"] * mpf(10) ** (c["alpha_2"] * (logl - c["log_luminosity_a2"])) if logl <= c["log_luminosity_a2"] else c["redshift_2"]
    p2, p3 = c["p2"], c["p3"]
    if z <= zc1:
        e = (1 + z) ** p1
    elif z <= zc2:
        e = (1 + zc1) ** p1 * ((1 + z) / (1 + zc1)) ** p2
    else:
        e = (1 + zc1) ** p1 * ((1 + zc2) / (1 + zc1)) ** p2 * ((1 + z) / (1 + zc2)) ** p3
    return base * e


def grad(f, args):
    out = []
    for i in range(len(args)):
        def g(t, i=i):
            a = list(args)
            a[i] = t
            return f(*a)
        out.append(diff(g, args[i]))
    return out


def set_sd(f, coefs, args):
    total = mpf(0)
    for k, (v, sd) in coefs.items():
        if sd == 0:
            continue
        def g(t, k=k):
            c = {n: x[0] for n, x in coefs.items()}
            c[k] = t
            return f(c, *args)
        total += (sd * diff(g, v)) ** 2
    return sqrt(total)


def row(name, args, value, gr, sd):
    print("\t".join([name, ";".join(fmt(a) for a in args), fmt(value), ";".join(fmt(g) for g in gr), fmt(sd)]))


def main():
    sets = load()
    print("function\targuments\tvalue\tgradient\tset_sd")
    for a in ((44, 44, "1e-6", "0.5", "2.5"), (45.2, 43.7, "3e-5", "0.9", "2.2"), (41, 43, "2e-4", "1.1", "3.0"),
              (46.5, 44.1, "1e-7", "-0.2", "1.7")):
        a = [mpf(x) for x in a]
        row("double_power_law_per_dex", a, dpl_dex(*a), grad(dpl_dex, a), 0)
    for a in ((-26, -26, "2e-6", "-1.5", "-3.5"), (-24.1, -26.3, "4e-6", "-1.2", "-3.1"), (-28, -25, "1e-5", "-1.9", "-2.7")):
        a = [mpf(x) for x in a]
        row("double_power_law_per_mag", a, dpl_mag(*a), grad(dpl_mag, a), 0)
    coefs = sets["hopkins2007_full_fit_parameters"]
    c0 = {n: v[0] for n, v in coefs.items()}
    for a in ((45, "0.5"), (46.5, 2), (44, 3), (47.5, 1), (45.5, 0), (43, 5)):
        a = [mpf(x) for x in a]
        f = lambda l, z: bol(c0, l, z)
        row("bolometric_lf_per_dex_mpc3", a, f(*a), grad(f, a), set_sd(bol, coefs, a))
    coefs = sets["ueda2014_parameters"]
    c0 = {n: v[0] for n, v in coefs.items()}
    for a in ((43, "0.3"), (43, 2), (43, "4.5"), (44.3, 1), (44.3, "2.5"), (44.3, "3.8"), (45.5, 1), (45.5, "2.5"), (45.5, 4), (42, 0)):
        a = [mpf(x) for x in a]
        f = lambda l, z: xray(c0, l, z)
        row("xray_lf_per_dex_mpc3", a, f(*a), grad(f, a), set_sd(xray, coefs, a))


with workdps(50):
    LN10 = log(10)
    main()
