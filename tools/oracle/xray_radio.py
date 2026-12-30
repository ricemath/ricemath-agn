"""Writes tests/data/xray_radio.tsv: reference values of the X-ray and radio relations (mpmath, 50 digits).

Usage: python3 -I tools/oracle/xray_radio.py > tests/data/xray_radio.tsv

Written from the equations of the task text; it shares no code with the crate. Columns (tab): function, set,
arguments (;), value, gradient over the arguments (;), standard deviation that the coefficients of the set
give (one sigma, first order, independent coefficients). The derivatives come from mpmath numerical
differentiation at 50 digits, not from the formulas of the crate.
"""
from mpmath import diff, exp, expm1, log, mp, mpf, pi, sqrt

mp.dps = 50

PARSEC = mpf(648000) / pi * mpf(149597870700)  # IAU 2015 resolution B2, from the astronomical unit


def fmt(x):
    return str(mp.nstr(x, 30))


def sd_of(f, params, sds, args):
    total = mpf(0)
    for i, sd in enumerate(sds):
        if sd == 0:
            continue

        def g(p, i=i):
            q = list(params)
            q[i] = p
            return f(q, *args)

        total += (diff(g, params[i]) * sd) ** 2
    return sqrt(total)


def row(name, key, f, params, sds, args):
    value = f(params, *args)
    grad = []
    for i in range(len(args)):
        def g(x, i=i):
            a = list(args)
            a[i] = x
            return f(params, *a)

        grad.append(diff(lambda u, g=g, x0=args[i]: g(x0 * exp(u)), 0) / args[i] if args[i] != 0 else diff(g, 0))
    sd = sd_of(f, params, sds, args)
    print("\t".join([name, key, ";".join(fmt(a) for a in args), fmt(value),
                     ";".join(fmt(g) for g in grad), fmt(sd)]))


def band(g, e1, e2):
    s = 2 - g
    if s == 0:
        return log(e2 / e1)
    return e1 ** s * expm1(s * log(e2 / e1)) / s  # no cancellation near s = 0


def ratio(p, g, fl, fh, tl, th):
    return band(g, tl, th) / band(g, fl, fh)


def xlum(p, f, d, z, g):
    d_cm = d * mpf(10) ** 6 * PARSEC * 100
    return 4 * pi * d_cm ** 2 * f * (1 + z) ** (g - 2)


def rlum(p, f, d, z, a):
    d_m = d * mpf(10) ** 6 * PARSEC
    return 4 * pi * d_m ** 2 * f * mpf(10) ** -26 * (1 + z) ** (-(1 + a))


def loud(p, sr, nu, z, a, s25):
    return sr * (p[0] / ((1 + z) * nu)) ** a / s25


def loglin(p, x):
    intercept, slope, rx, ry = p
    return ry + intercept + slope * (x - rx)


def plane(p, x1, x2):
    intercept, s1, s2, r1, r2, ry = p
    return ry + intercept + s1 * (x1 - r1) + s2 * (x2 - r2)


print("function\tset\targs\tvalue\tgradient\tsettings_sd")
for g in ("1.8", "2", "2.3", "1.999999999", "2.000000001", "0.5", "3.4"):
    for bands in (("2", "10", "0.5", "2"), ("0.5", "2", "2", "10"), ("2", "10", "2", "10"), ("0.3", "8", "2", "10")):
        row("power_law_band_ratio", "-", ratio, [], [], [mpf(g)] + [mpf(b) for b in bands])
for a in (("1e-12", "100", "0", "1.8"), ("3e-13", "1500", "0.3", "2.2"), ("5e-14", "20", "0.01", "2")):
    row("xray_luminosity_erg_s", "-", xlum, [], [], [mpf(v) for v in a])
for a in (("1", "100", "0", "-0.7"), ("0.02", "1500", "0.5", "0.3"), ("3e-3", "4000", "2", "-1")):
    row("radio_luminosity_w_hz", "-", rlum, [], [], [mpf(v) for v in a])
for a in (("0.01", "1.4", "1", "-0.5", "0.001"), ("2e-3", "5", "0", "0", "5e-4"), ("0.5", "0.15", "2.2", "0.7", "3e-5")):
    row("radio_loudness", "5", loud, [mpf(5)], [0], [mpf(v) for v in a])
for x in ("41", "43", "44.5"):
    row("log_luminosity_2_10_kev_from_mir_erg_s", "asmus15_x_from_mir", loglin, [mpf("-0.32"), mpf("0.95"), mpf(43), mpf(43)],
        [mpf("0.03"), mpf("0.03"), 0, 0], [mpf(x)])
for key, q, sq, m, sm in (("cavagnolo10_14", "1.91", "0.18", "0.75", "0.14"), ("cavagnolo10_200_400", "1.54", "0.12", "0.64", "0.09")):
    for x in ("38", "40", "42.5"):
        row("log_cavity_power_erg_s", key, loglin, [mpf(q), mpf(m), mpf(40), mpf(42)], [mpf(sq), mpf(sm), 0, 0], [mpf(x)])
for a in (("43", "8"), ("40.5", "6.2"), ("44.1", "9.3")):
    row("log_radio_core_luminosity_erg_s", "merloni03_fundamental_plane", plane,
        [mpf("7.33"), mpf("0.60"), mpf("0.78"), mpf(0), mpf(0), mpf(0)],
        [mpf("4.07"), mpf("0.11"), mpf("0.11"), 0, 0, 0], [mpf(v) for v in a])
for a in (("38", "40"), ("37.2", "41.5"), ("39.5", "38.8")):
    row("log_mass_msun_from_fundamental_plane", "gultekin19_mass_predictor", plane,
        [mpf("0.55"), mpf("1.09"), mpf("-0.59"), mpf(38), mpf(40), mpf(8)],
        [mpf("0.22"), mpf("0.10"), mpf("0.16"), 0, 0, 0], [mpf(v) for v in a])
