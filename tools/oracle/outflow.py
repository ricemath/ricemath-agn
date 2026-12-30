"""Writes tests/data/outflow.tsv: reference values of the outflow functions and the line profile measures
(mpmath, 50 digits).

Usage: python3 -I tools/oracle/outflow.py > tests/data/outflow.tsv

Written from the equations of the task text; it shares no code with the crate. The coefficients of the named
sets come from spec/calibrations/shipped.tsv and the constants from spec/constants.tsv. Columns (tab): kind,
name, arguments (;), values (;), gradient (;). Gradients come from mpmath numerical differentiation at 50
digits (for a root, of the root search), not from the formulas of the crate.
Kinds: `scalar` (a function of numbers), `profile` (arguments: velocities | fluxes; values: the five percentile
velocities; gradient: the 5 x n derivatives for each flux sample, row by row), `gauss` (arguments: the
components as flux,velocity,sigma triples; values: the five percentile velocities; gradient: 5 x 3n),
`probit` (the z of each percentile).
"""
import os

from mpmath import diff, erfc, findroot, mp, mpf, sqrt, workdps

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "spec")
P = []


def fmt(x):
    return str(mp.nstr(x, 30))


def table(path, sep="\t"):
    with open(os.path.join(ROOT, path)) as fh:
        return [line.split(sep) for line in fh.read().splitlines()[1:]]


def shipped():
    sets = {}
    for f in table("calibrations/shipped.tsv"):
        if f[2] not in ("inf", "-inf"):
            sets.setdefault(f[0], {})[f[1]] = mpf(f[2])
    return sets


def constants():
    c = {f[1]: mpf(f[2]) for f in table("constants.tsv") if f[0] == "codata2022_iau2015"}
    return c["parsec"], c["julian_year"], c["solar_mass_parameter"] / c["gravitational_constant"]


def phi(z):
    return erfc(-z / sqrt(2)) / 2


def probit(p):
    return findroot(lambda z: phi(z) - p, mpf(0) if p == mpf(1) / 2 else (mpf("-1.3") if p < mpf(1) / 2 else mpf("1.3")), tol=mpf(10) ** -45)


def gauss_percentile(params, p):
    """params: flat list f1, mu1, s1, f2, ...; the root of sum f_i Phi((v - mu_i) / s_i) = p sum f_i."""
    comps = [params[i:i + 3] for i in range(0, len(params), 3)]
    total = sum(c[0] for c in comps)
    z = probit(p)
    lo = min(c[1] + z * c[2] for c in comps)
    hi = max(c[1] + z * c[2] for c in comps)
    g = lambda v: sum(c[0] * phi((v - c[1]) / c[2]) for c in comps) - p * total
    return findroot(g, (lo, hi), solver="anderson", tol=mpf(10) ** -42, maxsteps=200)


def profile_percentile(vel, flux, p):
    """The smallest v with F(v) = p F(end) for a piecewise linear flux: the quadratic in each interval."""
    n = len(vel)
    seg = [(vel[i + 1] - vel[i]) * (flux[i] + flux[i + 1]) / 2 for i in range(n - 1)]
    target = p * sum(seg)
    cum = mpf(0)
    for i in range(n - 1):
        if cum + seg[i] >= target:
            h = vel[i + 1] - vel[i]
            a, b, r = (flux[i + 1] - flux[i]) / (2 * h), flux[i], target - cum
            if r == 0:
                return vel[i]
            if a == 0:
                t = r / b
            else:
                t = (-b + sqrt(b * b + 4 * a * r)) / (2 * a)
                if t < 0 or t > h:
                    t = (-b - sqrt(b * b + 4 * a * r)) / (2 * a)
            return vel[i] + t
        cum += seg[i]
    return vel[-1]


def row(kind, name, args, values, grad):
    print("\t".join([kind, name, ";".join(fmt(a) for a in args), ";".join(fmt(v) for v in values),
                     ";".join(fmt(g) for g in grad)]))


def scalar(name, f, args):
    grad = [diff(lambda t, j=j: f(*(args[:j] + [t] + args[j + 1:])), args[j]) for j in range(len(args))]
    row("scalar", name, args, [f(*args)], grad)


def mass_fn(sets, key):
    def mass(lum, n, x=None):
        x = mpf(0) if x is None else x
        c = sets[key]
        return c["mass_msun"] * (lum / c["luminosity_ref_erg_s"]) / (n / c["density_ref_cm3"]) / mpf(10) ** x
    return mass


def scalars():
    sets = shipped()
    parsec, year, msun = constants()
    for key in ("carniani15_mass_hbeta", "fiore17_mass_hbeta", "nesvadba17_mass_hbeta", "nesvadba17_mass_halpha"):
        scalar("mass_balmer:" + key, mass_fn(sets, key), [mpf("3.2e43"), mpf(350)])
    for key in ("carniani15_mass_oiii", "fiore17_mass_oiii", "canodiaz12_mass_oiii"):
        scalar("mass_oiii:" + key, mass_fn(sets, key), [mpf("4.5e43"), mpf(800), mpf("-0.3")])
    for shift, sig in ((mpf(-640), mpf(210)), (mpf(120), mpf(75))):
        scalar("max_velocity", lambda s, g: abs(s) + 2 * g, [shift, sig])
    for b in (3, 1):
        scalar(f"rate:{b}", lambda m, v, r, b=b: b * m * v * 1000 * year / (r * 1000 * parsec),
               [mpf("2.5e9"), mpf(900), mpf("2.2")])
    scalar("kinetic_power", lambda md, v, s: md / 2 * msun / year * ((v * 1000) ** 2 + 3 * (s * 1000) ** 2) * 10 ** 7,
           [mpf(350), mpf(1100), mpf(300)])
    scalar("momentum_rate", lambda md, v: md * msun / year * v * 1000 * 10 ** 5, [mpf(350), mpf(1100)])


def profile_row():
    vel = [mpf(x) for x in (-1500, -1000, -600, -300, -100, 0, 150, 400, 900)]
    flux = [mpf(x) for x in ("0.0", "0.4", "1.5", "2.2", "3.1", "4.0", "2.4", "0.9", "0.2")]
    vals = [profile_percentile(vel, flux, p) for p in P]
    grad = []
    for p in P:
        for k in range(len(flux)):
            def pert(t, k=k, p=p):
                g = list(flux)
                g[k] = t
                return profile_percentile(vel, g, p)
            grad.append(diff(pert, flux[k]))
    row("profile", "skewed", vel + flux, vals, grad)


def gauss_rows():
    params = [mpf(x) for x in ("3.0", "-80", "150", "1.2", "-450", "300", "0.5", "700", "250")]
    vals = [gauss_percentile(params, p) for p in P]
    grad = []
    for p in P:
        for j in range(len(params)):
            def pert(t, j=j, p=p):
                q = list(params)
                q[j] = t
                return gauss_percentile(q, p)
            grad.append(diff(pert, params[j]))
    row("gauss", "three", params, vals, grad)
    two = [mpf(x) for x in ("2.0", "-200", "180", "1.0", "300", "120")]
    row("gauss", "two", two, [gauss_percentile(two, p) for p in P], [])


def main():
    P.extend([mpf(1) / 20, mpf(1) / 10, mpf(1) / 2, mpf(9) / 10, mpf(19) / 20])
    print("kind\tname\targuments\tvalues\tgradient")
    scalars()
    for p in P:
        row("probit", "z", [p], [probit(p)], [])
    profile_row()
    gauss_rows()


with workdps(50):
    main()
