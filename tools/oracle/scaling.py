"""Writes tests/data/scaling.tsv: reference values of the host scaling relations (mpmath, 50 digits).

Usage: python3 -I tools/oracle/scaling.py > tests/data/scaling.tsv

Written from the equations of the task text; it shares no code with the crate. The coefficients of the named
sets are read from spec/calibrations/shipped.tsv (the lines whose key starts with one of the source prefixes).
Columns (tab): function, set, arguments (;), value, gradient over the arguments (;), standard deviation that the
coefficients of the set give (one sigma, first order, independent coefficients). The derivatives come from mpmath
numerical differentiation at 50 digits, not from the formulas of the crate.
"""
import os

from mpmath import diff, exp, log, mp, mpf, pi, sqrt, workdps

PREFIXES = ("kh13_", "mm13_", "gultekin09_", "gsh20_", "rv15_", "vdbosch16_")


def fmt(x):
    return str(mp.nstr(x, 30))


def load():
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "spec", "calibrations", "shipped.tsv")
    sets = {}
    with open(path) as fh:
        lines = fh.read().splitlines()[1:]
    for line in lines:
        f = line.split("\t")
        if f[0].startswith(PREFIXES):
            sets.setdefault(f[0], {})[f[1]] = (mpf(f[2]), mpf(f[3]))
    return sets


NAMES = ["zero_point", "coefficient", "mass_unit_msun", "exponent", "reference"]


def form(p, x):
    return p[0] + log(p[1] * p[2]) / log(10) + p[3] * log(x / p[4]) / log(10)


def d_log_x(f, x):
    return diff(lambda u: f(x * exp(u)), 0) / x


def main():
    gm_sun = mpf("1.3271244e20")  # nominal solar mass parameter, m^3 s^-2
    parsec = mpf(648000) / pi * mpf(149597870700)  # IAU 2015 resolution B2, from the astronomical unit
    print("function\tset\targuments\tvalue\tgradient\tstd_dev")
    for key, c in sorted(load().items()):
        p = [c[n][0] for n in NAMES]
        sds = [c[n][1] for n in NAMES]
        ref = p[4]
        for x in (ref / 2, ref, ref * mpf("3.7")):
            def f(t, p=p):
                return form(p, t)

            total = mpf(0)
            for i, sd in enumerate(sds):
                if sd == 0:
                    continue
                total += (diff(lambda v, i=i, p=p, x=x: form(p[:i] + [v] + p[i + 1:], x), p[i]) * sd) ** 2
            print("\t".join(["host_log_mass_msun", key, fmt(x), fmt(f(x)), fmt(d_log_x(f, x)), fmt(sqrt(total))]))

    def radius(m, s):
        return gm_sun * m / ((s * 1000) ** 2 * parsec)

    def angle(m, s, d):
        return radius(m, s) / (d * mpf(10) ** 6) * 648000 / pi

    for m, s, d in ((mpf("1e8"), mpf(200), mpf("16.5")), (mpf("4.3e6"), mpf(105), mpf("0.0083")), (mpf("2e9"), mpf(350), mpf(100))):
        g = [diff(lambda u, m=m, s=s: radius(m * exp(u), s), 0) / m, diff(lambda u, m=m, s=s: radius(m, s * exp(u)), 0) / s]
        print("\t".join(["sphere_of_influence_radius_pc", "-", ";".join(fmt(a) for a in (m, s)), fmt(radius(m, s)),
                         ";".join(fmt(a) for a in g), "0"]))
        g = [diff(lambda u, m=m, s=s, d=d: angle(m * exp(u), s, d), 0) / m, diff(lambda u, m=m, s=s, d=d: angle(m, s * exp(u), d), 0) / s,
             diff(lambda u, m=m, s=s, d=d: angle(m, s, d * exp(u)), 0) / d]
        print("\t".join(["sphere_of_influence_angle_arcsec", "-", ";".join(fmt(a) for a in (m, s, d)),
                         fmt(angle(m, s, d)), ";".join(fmt(a) for a in g), "0"]))


with workdps(50):
    main()
