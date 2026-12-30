"""Writes tests/data/bolometric.tsv: reference values of the bolometric corrections (mpmath, 50 digits).

Usage: python3 -I tools/oracle/bolometric.py > tests/data/bolometric.tsv

Written from the equations of the task text; it shares no code with the crate. Columns (tab): function, set,
arguments (;), value, gradient over the arguments (;), standard deviation that the coefficients of the set
give (one sigma, first order, independent coefficients). The derivatives come from mpmath numerical
differentiation at 50 digits, not from the formulas of the crate.
"""
from mpmath import diff, exp, log10, mp, mpf, sqrt

mp.dps = 50

C = mpf(299792458)
E = mpf("1.602176634e-19")
H = mpf("6.62607015e-34")
LSUN = mpf("3.828e26")

KX = {
    "duras20_kx_lbol_type1": ((mpf("12.76"), mpf("0.13")), (mpf("12.15"), mpf("0.01")), (mpf("18.78"), mpf("0.14"))),
    "duras20_kx_lbol_type2": ((mpf("10.85"), mpf("0.08")), (mpf("11.90"), mpf("0.01")), (mpf("19.93"), mpf("0.29"))),
    "duras20_kx_lbol_general": ((mpf("10.96"), mpf("0.06")), (mpf("11.93"), mpf("0.01")), (mpf("17.79"), mpf("0.10"))),
    "duras20_kx_lx_general": ((mpf("15.33"), mpf("0.06")), (mpf("11.48"), mpf("0.01")), (mpf("16.20"), mpf("0.16"))),
}
POWER = {
    "netzer19_5100": (mpf(40), mpf("-0.2")),
    "netzer19_1400": (mpf(7), mpf("-0.1")),
    "netzer19_xray": (mpf(7), mpf("0.3")),
    "netzer19_hbeta": (mpf(4580), mpf("0.18")),
}
REF = mpf("1e42")


def fmt(x):
    return str(mp.nstr(x, 30))


def sd_of(f, params, sds, args):
    """First-order standard deviation: params is a list of values, sds their deviations."""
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

        # scale-free step: differentiate in u with x = x0 exp(u), then divide by x0
        grad.append(diff(lambda u, g=g, x0=args[i]: g(x0 * exp(u)), 0) / args[i])
    sd = sd_of(f, params, sds, args)
    print("\t".join([name, key, ";".join(fmt(a) for a in args), fmt(value),
                     ";".join(fmt(g) for g in grad), fmt(sd)]))


def const(p, lum):
    return p[0] * lum


def power(p, lum):
    return p[0] * (lum / p[2]) ** p[1] * lum


def kfun(p, lum):
    a, b, c, lsun = p
    x = log10(lum / (lsun * 10**7))
    return a * (1 + (x / b) ** c)


def lxfun(p, lum):
    return kfun(p, lum) * lum


def alpha(p, l2500, l2kev):
    c, e, h = p
    nu_x = 2000 * e / h
    nu_o = c / (mpf(2500) / mpf(10) ** 10)
    return log10(l2kev / l2500) / log10(nu_x / nu_o)


print("function\tset\targs\tvalue\tgradient\tsettings_sd")
for lum in ("1e40", "3.3e41", "2.5e43"):
    row("bolometric_luminosity_constant_erg_s", "heckman04_oiii", const, [mpf(3500)], [0], [mpf(lum)])
for key, (c, d) in POWER.items():
    for lum in ("1e42", "7.5e43", "2e45"):
        row("bolometric_luminosity_power_law_erg_s", key, power, [c, d, REF], [0, 0, 0], [mpf(lum)])
for key, ((a, sa), (b, sb), (c, sc)) in KX.items():
    name = "bolometric_luminosity_xray_erg_s" if key.endswith("_lx_general") else "xray_bolometric_correction"
    fun = lxfun if key.endswith("_lx_general") else kfun
    for lum in ("2e44", "1e45", "3e46", "5e34"):
        row(name, key, fun, [a, b, c, LSUN], [sa, sb, sc, 0], [mpf(lum)])
for pair in (("1e31", "1e26"), ("2.5e30", "4e25"), ("1e29", "1e30"), ("5e30", "5e30")):
    row("alpha_ox", "-", alpha, [C, E, H], [0, 0, 0], [mpf(pair[0]), mpf(pair[1])])

for band, f in (("5100", "9.26"), ("3000", "5.15"), ("1350", "3.81")):
    for lum in ("1e44", "6e45"):
        row("bolometric_luminosity_continuum_erg_s", "shen11_bc_dr7_" + band, const, [mpf(f)], [0], [mpf(lum)])
for lum in ("1e43", "4e44", "9e45"):
    row("bolometric_luminosity_constant_erg_s", "duras20_ko_lbol", const, [mpf("5.13")], [mpf("0.10")], [mpf(lum)])


def loglin(p, x):
    intercept, slope, rx, ry = p
    return ry + intercept + slope * (x - rx)


LOGLIN = {
    "lusso16_odr_g19": ("log_luminosity_2_kev_erg_s_hz", (mpf("6.246"), mpf("0.378")), (mpf("0.667"), mpf("0.013"))),
    "lusso16_odr_g16": ("log_luminosity_2_kev_erg_s_hz", (mpf("7.332"), mpf("0.365")), (mpf("0.634"), mpf("0.012"))),
    "just07_alphaox_luv": ("alpha_ox_expected", (mpf("2.705"), mpf("0.212")), (mpf("-0.140"), mpf("0.007"))),
}
for key, (name, (q, sq), (m, sm)) in LOGLIN.items():
    for x in ("27.5", "30.5", "32.25"):
        row(name, key, loglin, [q, m, mpf(0), mpf(0)], [sq, sm, 0, 0], [mpf(x)])
