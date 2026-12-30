"""Writes tests/data/thin_disc.tsv: reference values of accretion_rate_thin_disc_msun_yr (mpmath, 50 digits).

Usage: python3 -I tools/oracle/thin_disc.py > tests/data/thin_disc.tsv

Written from the relation y = k (L / L0 / cos i)^a (M / M0)^b (Davis & Laor 2011, Eq. 7); it shares no code
with the crate. Columns (tab): case, L (erg/s), M (Msun), cos i, value, gradient (;) over L, M, cos i,
settings_sd for the set standard deviations SD below, in the order k, a, b, L0, M0.
"""
from functools import partial

from mpmath import diff, mp, mpf, sqrt, workdps

P = {"k": mpf("2.6"), "a": mpf("1.5"), "b": mpf(-1), "L0": mpf("1e45"), "M0": mpf("1e8")}
SD = {"k": mpf("0.2"), "a": mpf("0.05"), "b": mpf("0.03"), "L0": mpf("1e44"), "M0": mpf("1e7")}
CASES = [("1e45", "1e8", "1"), ("3.3e44", "2e7", "0.8"), ("2e46", "5e9", "0.25"), ("1e43", "1e6", "0.5")]


def f(p, v):
    return p["k"] * (v[0] / p["L0"] / v[2]) ** p["a"] * (v[1] / p["M0"]) ** p["b"]


def fmt(t):
    return str(mp.nstr(t, 30))


def at_arg(v, i, t):
    w = list(v)
    w[i] = t
    return f(P, w)


def at_par(v, key, t):
    return f(P | {key: t}, v)


def main():
    print("case\tL\tM\tcos\tvalue\tgradient\tsettings_sd")
    for n, c in enumerate(CASES, 1):
        v = [mpf(t) for t in c]
        grad = [diff(partial(at_arg, v, i), v[i]) for i in range(3)]
        var = sum((diff(partial(at_par, v, key), val) * SD[key]) ** 2 for key, val in P.items())
        print("\t".join([f"i{n}", *c, fmt(f(P, v)), ";".join(fmt(g) for g in grad), fmt(sqrt(var))]))


with workdps(50):
    main()
