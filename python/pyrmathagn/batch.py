"""Array calls: `<name>_batch` does the plain function for each element and gives an `array.array`.
An input is a list, an `array.array`, or any object with the buffer protocol (a NumPy array works; NumPy is
no dependency). The result of a number is `array('d')`; the result of a class call is `array('i')` of `Class` codes
(-1 is no class). When an element gives an error, the call raises it; its `index` is the first such element and
`partial` holds the result array (NaN, or -1, at the element)."""
import ctypes
from array import array
from collections.abc import Mapping, Sequence
from typing import Any, Final, Literal, TypeAlias, cast, overload

from . import _ffi
from ._runtime import Band, Line, _block
from .errors import from_status
from .settings import Settings, SettingValue

_c = ctypes
_dp = _c.POINTER(_c.c_double)

Values: TypeAlias = "Sequence[float] | array[float] | memoryview"
SettingsArg: TypeAlias = "Settings | Mapping[str, SettingValue] | None"


def _input(values: Values) -> "array[float]":
    """(array('d'), length): a double buffer is used as is; anything else is copied to doubles."""
    if isinstance(values, array) and values.typecode == "d":
        return values
    try:
        view = memoryview(cast(Any, values))  # Any: the buffer protocol has no static type before Python 3.12
    except TypeError:
        return array("d", [float(v) for v in values])
    if view.ndim != 1:
        raise ValueError("a batch input must have one dimension")
    return array("d", view.tolist())


def _lengths(args: Sequence[Values]) -> "tuple[list[array[float]], int]":
    arrays = [_input(a) for a in args]
    n = len(arrays[0])
    for a in arrays:
        if len(a) != n:
            raise ValueError(f"the inputs have different lengths: {[len(x) for x in arrays]}")
    return arrays, n


def _ptr(a: "array[float]") -> "_c._Pointer[_c.c_double]":
    addr, _ = a.buffer_info()
    return _c.cast(addr, _dp)


@overload
def _run(name: str, head_types: "list[type]", head: "list[object]", args: Sequence[Values],
         tail: Sequence[float], ints: Literal[False]) -> "array[float]": ...
@overload
def _run(name: str, head_types: "list[type]", head: "list[object]", args: Sequence[Values],
         tail: Sequence[float], ints: Literal[True]) -> "array[int]": ...
def _run(name: str, head_types: "list[type]", head: "list[object]", args: Sequence[Values],
         tail: Sequence[float], ints: bool) -> "array[float] | array[int]":
    arrays, n = _lengths(args)
    out = array("i", [-1]) * n if ints else array("d", [float("nan")]) * n
    fn = getattr(_ffi.lib, "rm_agn_" + name + "_batch")
    fn.restype = _c.c_int32
    out_type = _c.POINTER(_c.c_int32) if ints else _dp
    fn.argtypes = (head_types.copy() + [_dp] * len(arrays) + [_c.c_double] * len(tail)
                   + [_c.c_size_t, out_type, _c.POINTER(_c.c_size_t), _c.POINTER(_ffi.Detail)])
    failed, detail = _c.c_size_t(), _ffi.Detail()
    out_addr, _ = out.buffer_info()
    status = fn(*head, *[_ptr(a) for a in arrays], *tail, n, _c.cast(out_addr, out_type),
                _c.byref(failed), _c.byref(detail))
    if status != 0:
        error = from_status(status, detail)
        error.index, error.partial = failed.value, out
        raise error
    return out


def virial_log_mass_msun_batch(set_key: str, line_width_km_s: Values, luminosity_erg_s: Values) -> "array[float]":
    """The log10 mass (solar masses) of a virial set for each (line width in km/s, luminosity in erg/s)."""
    key = set_key.encode("utf-8")
    return _run("virial_log_mass_msun", [_c.c_char_p, _c.c_size_t], [key, len(key)],
                [line_width_km_s, luminosity_erg_s], [], False)


def single_epoch_log_mass_msun_batch(line: int | Line, line_width_km_s: Values, luminosity_erg_s: Values, *, settings: SettingsArg = None) -> "array[float]":
    """The log10 mass (solar masses) of a single-epoch line for each (line width in km/s, luminosity in erg/s)."""
    return _run("single_epoch_log_mass_msun", [_c.c_void_p, _c.c_int32], [_block(settings), int(Line(line))],
                [line_width_km_s, luminosity_erg_s], [], False)


def eddington_ratio_batch(luminosity_bol_erg_s: Values, mass_msun: Values, *, settings: SettingsArg = None) -> "array[float]":
    """The Eddington ratio for each (bolometric luminosity in erg/s, mass in solar masses)."""
    return _run("eddington_ratio", [_c.c_void_p], [_block(settings)], [luminosity_bol_erg_s, mass_msun], [], False)


def bolometric_luminosity_continuum_erg_s_batch(band: int | Band, luminosity_erg_s: Values, *, settings: SettingsArg = None) -> "array[float]":
    """The bolometric luminosity (erg/s) for each continuum luminosity (erg/s) of a band."""
    return _run("bolometric_luminosity_continuum_erg_s", [_c.c_void_p, _c.c_int32],
                [_block(settings), int(Band(band))], [luminosity_erg_s], [], False)


def _class_batch(name: str, x: Values, log_oiii_hb: Values, settings: SettingsArg) -> "array[int]":
    return _run(name, [_c.c_void_p], [_block(settings)], [x, log_oiii_hb], [], True)


def nii_class_batch(log_nii_ha: Values, log_oiii_hb: Values, *, settings: SettingsArg = None) -> "array[int]":
    """The class of each point of the [NII] diagram, as `array('i')` of `Class` codes."""
    return _class_batch("nii_class", log_nii_ha, log_oiii_hb, settings)


def sii_class_batch(log_sii_ha: Values, log_oiii_hb: Values, *, settings: SettingsArg = None) -> "array[int]":
    """The class of each point of the [SII] diagram, as `array('i')` of `Class` codes."""
    return _class_batch("sii_class", log_sii_ha, log_oiii_hb, settings)


def oi_class_batch(log_oi_ha: Values, log_oiii_hb: Values, *, settings: SettingsArg = None) -> "array[int]":
    """The class of each point of the [OI] diagram, as `array('i')` of `Class` codes."""
    return _class_batch("oi_class", log_oi_ha, log_oiii_hb, settings)


def double_power_law_per_dex_batch(log_luminosity: Values, log_luminosity_star: float, phi_star: float, gamma_1: float, gamma_2: float) -> "array[float]":
    """The double power law per dex (unit of `phi_star`) for each log luminosity."""
    return _run("double_power_law_per_dex", [], [], [log_luminosity], [log_luminosity_star, phi_star, gamma_1,
                                                                       gamma_2], False)


def double_power_law_per_mag_batch(absolute_magnitude: Values, magnitude_star: float, phi_star_per_mag: float, alpha: float, beta: float) -> "array[float]":
    """The double power law per magnitude (unit of `phi_star_per_mag`) for each absolute magnitude."""
    return _run("double_power_law_per_mag", [], [], [absolute_magnitude],
                [magnitude_star, phi_star_per_mag, alpha, beta], False)


def bolometric_lf_per_dex_mpc3_batch(log_luminosity_bol_erg_s: Values, redshift: Values, *, settings: SettingsArg = None) -> "array[float]":
    """The bolometric luminosity function (Mpc^-3 dex^-1) for each (log bolometric luminosity, redshift)."""
    return _run("bolometric_lf_per_dex_mpc3", [_c.c_void_p], [_block(settings)],
                [log_luminosity_bol_erg_s, redshift], [], False)


BATCH: Final[tuple[str, ...]] = ("virial_log_mass_msun_batch", "single_epoch_log_mass_msun_batch", "eddington_ratio_batch",
         "bolometric_luminosity_continuum_erg_s_batch", "nii_class_batch", "sii_class_batch", "oi_class_batch",
         "double_power_law_per_dex_batch", "double_power_law_per_mag_batch", "bolometric_lf_per_dex_mpc3_batch")
