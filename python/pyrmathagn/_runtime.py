"""Call engine of the generated module `functions`. It holds no formula: it passes numbers to the C library."""
import ctypes
import itertools
import sys
from enum import IntEnum
from fractions import Fraction
from typing import Any, NamedTuple

from . import _ffi
from .errors import AgnError, from_status

_c = ctypes


class WarningKind(IntEnum):
    """The kind of a warning of an uncertain result."""
    NONE = 0
    NEAR_LIMIT = 1
    OUTSIDE_CALIBRATION = 2


class Line(IntEnum):
    """An emission line."""
    HALPHA = 0
    HBETA = 1
    MGII = 2
    CIV = 3


class WidthKind(IntEnum):
    """The measure of a line width."""
    FWHM = 0
    LINE_DISPERSION = 1


class Band(IntEnum):
    """A continuum band of the bolometric correction."""
    B5100 = 0
    B3000 = 1
    B1350 = 2


class Class(IntEnum):
    """The class of an object in an emission-line diagram."""
    NONE = -1
    STAR_FORMING = 0
    COMPOSITE = 1
    SEYFERT = 2
    LINER = 3
    AMBIGUOUS = 4


class Doublet(IntEnum):
    """A line doublet for the electron density."""
    SII = 0
    OII = 1


class Caution(NamedTuple):
    """A warning of a result: its kind and the name of the input that caused it, or None."""
    kind: WarningKind
    input: str | None


class Budget(NamedTuple):
    """The parts of an uncertainty: from the inputs, from the settings, the scatter, and their total."""
    value: float
    from_inputs: float
    from_settings: float
    scatter: float
    total: float
    warning: Caution | None


class Uncertain(NamedTuple):
    """A result with value, standard deviation and `warning` (a `Caution` or None)."""
    value: float
    std_dev: float
    warning: Caution | None


class _Budget(_c.Structure):
    _fields_ = [("value", _c.c_double), ("from_inputs", _c.c_double), ("from_settings", _c.c_double),  # noqa: RUF012
                ("scatter", _c.c_double), ("total", _c.c_double), ("warning_kind", _c.c_int32),
                ("warning_input", _c.c_void_p), ("warning_input_len", _c.c_size_t)]


ENUMS = {"Line": Line, "WidthKind": WidthKind, "Band": Band, "Doublet": Doublet}
_CALIBRATIONS = {}


def _caution(record):
    kind = WarningKind(record.warning_kind)
    if kind == WarningKind.NONE:
        return None
    return Caution(kind, _ffi.text_of(record.warning_input, record.warning_input_len) or None)


def _is_uncertain(x):
    return hasattr(x, "std_dev") or isinstance(x, (tuple, list))


def _pair(x):
    if hasattr(x, "std_dev"):
        return float(x.value), float(x.std_dev)
    if isinstance(x, (tuple, list)):
        if len(x) != 2:
            raise TypeError("an uncertain number is (value, std_dev)")
        return float(x[0]), float(x[1])
    return float(x), 0.0


def _block(settings):
    pkg = sys.modules[__package__ or "pyrmathagn"]
    return pkg._resolve(settings)._block


def _raise(status, detail):
    raise from_status(status, detail)


_EXACT_INT = 2**53
_I64 = 2**63


def _is_f32(x):
    """True for a numpy.float32 value. numpy is never imported here: the value shows its own type."""
    t = type(x)
    return t.__name__ == "float32" and t.__module__ == "numpy"


def _check_int(v):
    """The float of a whole number, or an error when a float cannot hold it."""
    try:
        f = float(v)
    except OverflowError:
        f = None
    if f is None or int(f) != v:
        raise AgnError("OutOfRange", 0, "", f"the integer {v} is not exact as a float")
    return f


def _as_ratio(v):
    """The C ratio of an int or a Fraction; an error when a part does not fit in 64 bits."""
    q = Fraction(v)
    if not (-_I64 <= q.numerator < _I64 and q.denominator < _I64):
        raise AgnError("OutOfRange", 0, "", f"{v} does not fit in a ratio of 64-bit integers")
    return _ffi.Ratio(q.numerator, q.denominator)


class Func:
    """The forms of one function, read from the C header by tools/gen_python.py."""

    def __init__(self, name, kinds, set_key, forms, out):
        self.name, self.kinds, self.set_key, self.forms, self.out = name, kinds, set_key, forms, out
        self._fns = {}

    def _fn(self, suffix, tail):
        fn = self._fns.get(suffix)
        if fn is None:
            fn = getattr(_ffi.lib, "rm_agn_" + self.name + suffix)
            fn.restype = _c.c_int32
            head = []
            if suffix in ("_with", "_u", "_propagate", "_budget") and "settings" in self.forms:
                head.append(_c.c_void_p)
            if self.set_key:
                head += [_c.c_char_p, _c.c_size_t]
            fn.argtypes = head + tail
            self._fns[suffix] = fn
        return fn

    def _head(self, suffix, set_key, settings):
        head = []
        if "settings" in self.forms and True:
            head.append(_block(settings))
        if self.set_key:
            data = set_key.encode("utf-8")
            head += [data, len(data)]
        return head

    def _tail_types(self, measured):
        out = []
        for kind in self.kinds:
            if kind == "d":
                out.append(_ffi.Measured if measured else _c.c_double)
            else:
                out.append(_c.c_int32)
        return out

    def _form_fn(self, form, out):
        """The C function of a form, with its types set once."""
        arg_t = {"f32": _c.c_float, "ratio": _ffi.Ratio, "i64": _c.c_int64}[form]
        name = "rm_agn_" + self.name + ("_with" if "settings" in self.forms else "") + "_" + form
        fn = self._fns.get(name)
        if fn is None:
            fn = getattr(_ffi.lib, name)
            fn.restype = _c.c_int32
            head = [_c.c_void_p] if "settings" in self.forms else []
            if self.set_key:
                head += [_c.c_char_p, _c.c_size_t]
            fn.argtypes = head + [arg_t if k == "d" else _c.c_int32 for k in self.kinds] + [
                _c.POINTER(type(out)), _c.POINTER(_ffi.Detail)]
            self._fns[name] = fn
        return fn

    @staticmethod
    def _form_arg(form, v):
        """One real argument converted for its form."""
        if form == "f32":
            return float(v)
        if form == "i64":
            if not -_I64 <= v < _I64:
                raise AgnError("OutOfRange", 0, "", f"{v} does not fit in 64 bits")
            return int(v)
        return _as_ratio(v)

    def _form_out(self, form, exact):
        """A fresh C output cell for the form."""
        if exact:
            return _ffi.Ratio()
        if self.out.split(":")[0] == "d":
            return {"f32": _c.c_float, "ratio": _c.c_double, "i64": _c.c_double}[form]()
        return _c.c_int32()

    def _form_result(self, form, out):
        """The Python value of the C output cell."""
        if isinstance(out, _ffi.Ratio):
            return Fraction(out.num, out.den)
        if self.out.split(":")[0] != "d":
            return bool(out.value) if self.out == "bool" else Class(out.value)
        if form == "f32":
            np = sys.modules.get("numpy")
            return np.float32(out.value) if np is not None else out.value
        return out.value

    def _form_call(self, form, values, set_key, settings):
        """One call of a number form: form is f32, ratio or i64."""
        detail = _ffi.Detail()
        out = self._form_out(form, form != "f32" and "exact" in self.forms)
        fn = self._form_fn(form, out)
        args = self._head("", set_key, settings)
        for kind, v in zip(self.kinds, values):
            args.append(int(v) if kind != "d" else self._form_arg(form, v))
        status = fn(*args, _c.byref(out), _c.byref(detail))
        if status != 0:
            _raise(status, detail)
        return self._form_result(form, out)

    def _pick(self, values):
        """Looks at the types of the real arguments: (form or None, values for the plain form)."""
        real = [v for k, v in zip(self.kinds, values) if k == "d"]
        if any(isinstance(v, bool) for v in real):
            raise TypeError("a bool is not a number here")
        if any(_is_uncertain(v) for v in real):
            return None, values
        if real and all(_is_f32(v) for v in real):
            return ("f32" if "f32" in self.forms else None), values
        if real and all(isinstance(v, (int, Fraction)) and not _is_f32(v) for v in real):
            if all(isinstance(v, int) for v in real) and "i64" in self.forms:
                return "i64", values
            if "ratio" in self.forms:
                return "ratio", values
        checked = tuple(_check_int(v) if k == "d" and isinstance(v, int) else v
                        for k, v in zip(self.kinds, values))
        return None, checked

    def call(self, values, set_key=None, settings=None, correlation=None, budget=False) -> Any:
        if not budget and correlation is None:
            form, values = self._pick(values)
            if form is not None:
                return self._form_call(form, values, set_key, settings)
        detail = _ffi.Detail()
        uncertain = any(_is_uncertain(v) for k, v in zip(self.kinds, values) if k == "d")
        if budget:
            return self._budget(values, set_key, settings, detail)
        if correlation is not None:
            return self._propagate(values, set_key, settings, correlation, detail)
        if uncertain:
            return self._u(values, set_key, settings, detail)
        suffix = "_with" if "settings" in self.forms else ""
        out = {"d": _c.c_double, "enum": _c.c_int32, "bool": _c.c_int32}[self.out.split(":")[0]]()
        fn = self._fn(suffix, self._tail_types(False) + [_c.POINTER(type(out)), _c.POINTER(_ffi.Detail)])
        args = self._head(suffix, set_key, settings)
        for kind, v in zip(self.kinds, values):
            args.append(float(v) if kind == "d" else int(v))
        status = fn(*args, _c.byref(out), _c.byref(detail))
        if status != 0:
            _raise(status, detail)
        if self.out == "d":
            return out.value
        if self.out == "bool":
            return bool(out.value)
        return Class(out.value)

    def _need(self, form):
        if form not in self.forms:
            raise TypeError(f"{self.name}() has no form with {form}")

    def _split(self, values):
        ds = [_pair(v) for k, v in zip(self.kinds, values) if k == "d"]
        return ds

    def _u(self, values, set_key, settings, detail):
        self._need("u")
        fn = self._fn("_u", self._tail_types(True) + [_c.POINTER(_ffi.Uncertain), _c.POINTER(_ffi.Detail)])
        args = self._head("_u", set_key, settings)
        for kind, v in zip(self.kinds, values):
            args.append(_ffi.Measured(*_pair(v)) if kind == "d" else int(v))
        out = _ffi.Uncertain()
        status = fn(*args, _c.byref(out), _c.byref(detail))
        if status != 0:
            _raise(status, detail)
        return Uncertain(out.value, out.std_dev, _caution(out))

    def _budget(self, values, set_key, settings, detail):
        self._need("budget")
        fn = self._fn("_budget", self._tail_types(True) + [_c.POINTER(_Budget), _c.POINTER(_ffi.Detail)])
        args = self._head("_budget", set_key, settings)
        for kind, v in zip(self.kinds, values):
            args.append(_ffi.Measured(*_pair(v)) if kind == "d" else int(v))
        out = _Budget()
        status = fn(*args, _c.byref(out), _c.byref(detail))
        if status != 0:
            _raise(status, detail)
        return Budget(out.value, out.from_inputs, out.from_settings, out.scatter, out.total, _caution(out))

    def _propagate(self, values, set_key, settings, correlation, detail):
        self._need("propagate")
        pairs = self._split(values)
        n = len(pairs)
        rows = [list(map(float, r)) for r in correlation]
        if len(rows) != n or any(len(r) != n for r in rows):
            raise ValueError(f"correlation must be a {n} x {n} matrix")
        arr = _c.c_double * n
        tail = [_c.POINTER(_c.c_double)] * 3 + [_c.POINTER(_ffi.Uncertain), _c.POINTER(_c.c_double),
                                                _c.POINTER(_ffi.Detail)]
        enums = [_c.c_int32 for k in self.kinds if k != "d"]
        fn = self._fn("_propagate", enums + tail)
        args = self._head("_propagate", set_key, settings)
        args += [int(v) for k, v in zip(self.kinds, values) if k != "d"]
        vals, sds = arr(*[p[0] for p in pairs]), arr(*[p[1] for p in pairs])
        flat = (_c.c_double * (n * n))(*list(itertools.chain.from_iterable(rows)))
        out, grad = _ffi.Uncertain(), arr()
        status = fn(*args, vals, sds, flat, _c.byref(out), grad, _c.byref(detail))
        if status != 0:
            _raise(status, detail)
        return Uncertain(out.value, out.std_dev, _caution(out))
