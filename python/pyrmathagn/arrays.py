"""Functions with array or struct arguments (the five that tools/gen_python.py leaves to hand)."""
import ctypes
from collections.abc import Iterable, Sequence
from typing import NamedTuple

from . import _ffi
from ._runtime import Uncertain, _caution, _raise

_c = ctypes
_dp = _c.POINTER(_c.c_double)


class LineVelocities(NamedTuple):
    """The velocities of a line profile, in km/s (asymmetry has no unit)."""
    v05_km_s: float
    v10_km_s: float
    v50_km_s: float
    v90_km_s: float
    v95_km_s: float
    w80_km_s: float
    w90_km_s: float
    offset_km_s: float
    asymmetry: float


class MagParameters(NamedTuple):
    """The parameters of the double power law per magnitude."""
    phi_star_per_mag: float
    alpha: float
    beta: float



class _Velocities(_c.Structure):
    _fields_ = [(n, _c.c_double) for n in LineVelocities._fields]  # noqa: RUF012


class _Component(_c.Structure):
    _fields_ = [("flux", _c.c_double), ("velocity_km_s", _c.c_double), ("sigma_km_s", _c.c_double)]  # noqa: RUF012


class _Mag(_c.Structure):
    _fields_ = [(n, _c.c_double) for n in MagParameters._fields]  # noqa: RUF012


def _fn(name, *types):
    fn = getattr(_ffi.lib, "rm_agn_" + name)
    fn.restype = _c.c_int32
    fn.argtypes = list(types) + [_c.POINTER(_ffi.Detail)]
    return fn


def _array(values):
    values = [float(v) for v in values]
    return (_c.c_double * len(values))(*values), len(values)


def _finish(status, detail, out):
    if status != 0:
        _raise(status, detail)
    return out


def profile_velocities(velocity_km_s: Sequence[float], flux: Sequence[float]) -> LineVelocities:
    """The velocities (v05 to v95, widths, offset, asymmetry) of a line profile; both arrays have equal length."""
    v, nv = _array(velocity_km_s)
    f, nf = _array(flux)
    out, detail = _Velocities(), _ffi.Detail()
    fn = _fn("profile_velocities", _dp, _c.c_size_t, _dp, _c.c_size_t, _c.POINTER(_Velocities))
    _finish(fn(v, nv, f, nf, _c.byref(out), _c.byref(detail)), detail, out)
    return LineVelocities(*(getattr(out, n) for n in LineVelocities._fields))


def gaussian_sum_velocities(components: Iterable[Sequence[float]]) -> LineVelocities:
    """The velocities of a sum of Gaussian components, each (flux, velocity_km_s, sigma_km_s)."""
    items = [_Component(*map(float, c)) for c in components]
    arr = (_Component * len(items))(*items)
    out, detail = _Velocities(), _ffi.Detail()
    fn = _fn("gaussian_sum_velocities", _c.POINTER(_Component), _c.c_size_t, _c.POINTER(_Velocities))
    _finish(fn(arr, len(items), _c.byref(out), _c.byref(detail)), detail, out)
    return LineVelocities(*(getattr(out, n) for n in LineVelocities._fields))


def double_power_law_mag_parameters(phi_star_per_dex: float, gamma_1: float, gamma_2: float) -> MagParameters:
    """The parameters of the magnitude form from those of the dex form."""
    out, detail = _Mag(), _ffi.Detail()
    fn = _fn("double_power_law_mag_parameters", _c.c_double, _c.c_double, _c.c_double, _c.POINTER(_Mag))
    _finish(fn(phi_star_per_dex, gamma_1, gamma_2, _c.byref(out), _c.byref(detail)),
            detail, out)
    return MagParameters(out.phi_star_per_mag, out.alpha, out.beta)


def one_over_va_density(accessible_volumes_mpc3: Sequence[float], bin_width: float) -> Uncertain:
    """The 1/Va density (per Mpc^3) of the sources of a bin, with its standard deviation."""
    a, n = _array(accessible_volumes_mpc3)
    out, detail = _ffi.Uncertain(), _ffi.Detail()
    fn = _fn("one_over_va_density", _dp, _c.c_size_t, _c.c_double, _c.POINTER(_ffi.Uncertain))
    _finish(fn(a, n, bin_width, _c.byref(out), _c.byref(detail)), detail, out)
    return Uncertain(out.value, out.std_dev, _caution(out))


def binned_density(count: int, nodes: Sequence[float], accessible_volumes_mpc3: Sequence[float]) -> Uncertain:
    """The density of `count` sources in a bin from the nodes and the accessible volumes (Mpc^3)."""
    nd, nn = _array(nodes)
    a, n = _array(accessible_volumes_mpc3)
    out, detail = _ffi.Uncertain(), _ffi.Detail()
    fn = _fn("binned_density", _c.c_uint64, _dp, _c.c_size_t, _dp, _c.c_size_t, _c.POINTER(_ffi.Uncertain))
    _finish(fn(count, nd, nn, a, n, _c.byref(out), _c.byref(detail)), detail, out)
    return Uncertain(out.value, out.std_dev, _caution(out))
