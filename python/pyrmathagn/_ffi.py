"""ctypes binding of the C library ricemath_agn_capi. Opens no file except the library."""
import ctypes
import sys
from pathlib import Path

_HERE = Path(__file__).resolve().parent


class Detail(ctypes.Structure):
    _fields_ = [("kind", ctypes.c_int32), ("argument", ctypes.c_void_p), ("argument_len", ctypes.c_size_t),
                ("reason", ctypes.c_void_p), ("reason_len", ctypes.c_size_t), ("line", ctypes.c_uint32),
                ("start", ctypes.c_uint32), ("end", ctypes.c_uint32)]


class Measured(ctypes.Structure):
    _fields_ = [("value", ctypes.c_double), ("std_dev", ctypes.c_double)]


class Ratio(ctypes.Structure):
    """The C struct rm_ratio: an exact ratio of two 64-bit integers."""
    _fields_ = [("num", ctypes.c_int64), ("den", ctypes.c_int64)]


class Uncertain(ctypes.Structure):
    _fields_ = [("value", ctypes.c_double), ("std_dev", ctypes.c_double), ("warning_kind", ctypes.c_int32),
                ("warning_input", ctypes.c_void_p), ("warning_input_len", ctypes.c_size_t)]


def _names():
    if sys.platform == "win32":
        return ["ricemath_agn_capi.dll"]
    if sys.platform == "darwin":
        return ["libricemath_agn_capi.dylib"]
    return ["libricemath_agn_capi.so"]


def _candidates():
    for name in _names():
        yield _HERE / "_lib" / name
    root = _HERE.parent.parent
    for profile in ("release", "debug"):
        for name in _names():
            yield root / "target" / profile / name


def _load():
    tried = []
    for path in _candidates():
        tried.append(str(path))
        if path.is_file():
            return ctypes.CDLL(str(path))
    raise ImportError("pyrmathagn: the C library was not found; looked in: " + ", ".join(tried))


lib = _load()
_c = ctypes
_p = _c.POINTER
_vp = _c.c_void_p
_cp = _c.c_char_p
_sz = _c.c_size_t
_d = _p(Detail)


def _sig(name, *args):
    fn = getattr(lib, name)
    fn.restype = _c.c_int32
    fn.argtypes = list(args)
    return fn


settings_size = _sig("rm_agn_settings_size", _p(_sz), _d)
settings_align = _sig("rm_agn_settings_align", _p(_sz), _d)
settings_default = _sig("rm_agn_settings_default", _vp, _d)
settings_get = _sig("rm_agn_settings_get", _vp, _cp, _sz, _p(Measured), _d)
settings_set = _sig("rm_agn_settings_set", _vp, _cp, _sz, _c.c_double, _c.c_double, _d)
settings_set_fraction = _sig("rm_agn_settings_set_fraction", _vp, _cp, _sz, _c.c_int64, _c.c_int64, _d)
settings_set_named = _sig("rm_agn_settings_set_named", _vp, _cp, _sz, _cp, _sz, _d)
settings_apply_yaml = _sig("rm_agn_settings_apply_yaml", _vp, _cp, _sz, _p(_sz), _d)
settings_apply_env_text = _sig("rm_agn_settings_apply_env_text", _vp, _cp, _sz, _p(_sz), _d)
settings_apply_env_var = _sig("rm_agn_settings_apply_env_var", _vp, _cp, _sz, _cp, _sz, _p(_c.c_int32), _d)
settings_yaml = _sig("rm_agn_settings_yaml", _vp, _c.c_char_p, _sz, _p(_sz), _d)
settings_fingerprint = _sig("rm_agn_settings_fingerprint", _vp, _p(_c.c_uint64), _d)
settings_validate = _sig("rm_agn_settings_validate", _vp, _d)
settings_info_count = _sig("rm_agn_settings_info_count", _p(_sz), _d)


def text_of(pointer, length):
    """The UTF-8 text of a static pointer and length, or ''."""
    if not pointer or not length:
        return ""
    return _c.string_at(pointer, length).decode("utf-8", "replace")


class SettingInfo(ctypes.Structure):
    _fields_ = [("key", _vp), ("key_len", _sz), ("unit", _vp), ("unit_len", _sz), ("citation", _vp),
                ("citation_len", _sz), ("locator", _vp), ("locator_len", _sz), ("text", _vp),
                ("text_len", _sz), ("exact", _c.c_int32)]


settings_info = _sig("rm_agn_settings_info", _sz, _p(SettingInfo), _d)
