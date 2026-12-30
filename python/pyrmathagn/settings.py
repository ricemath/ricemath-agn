"""The class Settings. Python opens files and reads the environment; the C library parses the text."""
import ctypes
import os
from collections.abc import Mapping
from fractions import Fraction
from pathlib import Path
from typing import Any, ClassVar, NamedTuple

from . import _ffi
from .errors import from_status


class Measured(NamedTuple):
    """A setting with a standard deviation that is not 0."""
    value: float
    std_dev: float


SettingValue = float | Fraction | str | tuple[float, float] | Measured
_byref = ctypes.byref
_PREFIX = "RICEMATH_AGN_"


def _check(status: int, detail: _ffi.Detail, text: str | None = None, file: str | None = None) -> None:
    if status != 0:
        raise from_status(status, detail, text, file)


def _layout():
    detail = _ffi.Detail()
    size, align = ctypes.c_size_t(), ctypes.c_size_t()
    _check(_ffi.settings_size(_byref(size), _byref(detail)), detail)
    _check(_ffi.settings_align(_byref(align), _byref(detail)), detail)
    return size.value, align.value


_SIZE, _ALIGN = _layout()


def _top(key):
    """The first part of a key: the name that `describe` lists (a `_sd` ending belongs to its value)."""
    return key.split(".")[0].removesuffix("_sd")


def _key_bytes(key):
    return key.encode("utf-8")


class Settings:
    """All settings of the library. A key is an attribute; `.` of a key is written `__` in the attribute name
    (`s.constants__speed_of_light`). `get`/`set` take the key with dots. A number gives a float, or a
    `Measured(value, std_dev)` when the standard deviation is not 0. A set field gives the name of the set."""

    __slots__ = ("_block", "_origin", "_raw")
    _block: ctypes.c_void_p
    _origin: dict[str, tuple[str, str]]
    _raw: ctypes.Array[ctypes.c_char]

    def __init__(self) -> None:
        object.__setattr__(self, "_origin", {})
        object.__setattr__(self, "_raw", ctypes.create_string_buffer(_SIZE + _ALIGN))
        offset = (-ctypes.addressof(self._raw)) % _ALIGN
        object.__setattr__(self, "_block", ctypes.c_void_p(ctypes.addressof(self._raw) + offset))
        detail = _ffi.Detail()
        _check(_ffi.settings_default(self._block, _byref(detail)), detail)

    # -- sources -------------------------------------------------------------------------------
    @classmethod
    def from_file(cls, path: str | os.PathLike[str]) -> "Settings":
        """Read a `ricemath.yml` file (section `agn`)."""
        text = Path(path).read_text(encoding="utf-8")
        result = cls()
        result.apply_yaml(text, file=str(path))
        return result

    @classmethod
    def from_env(cls, environ: Mapping[str, str] | None = None) -> "Settings":
        """Read the variables `RICEMATH_AGN_*` of the environment (or of the mapping `environ`)."""
        result = cls()
        result.apply_environ(os.environ if environ is None else environ)
        return result

    def apply_yaml(self, text: str, file: str | None = None) -> int:
        """Apply YAML text; returns the number of lines applied. Nothing changes on error."""
        data = text.encode("utf-8")
        applied, detail = ctypes.c_size_t(), _ffi.Detail()
        _check(_ffi.settings_apply_yaml(self._block, data, len(data), _byref(applied), _byref(detail)),
               detail, text, file)
        self._note_text(text, file, yaml=True)
        return applied.value

    def apply_env_text(self, text: str, file: str | None = None) -> int:
        """Apply the text of a `.env` file; returns the number of lines applied."""
        data = text.encode("utf-8")
        applied, detail = ctypes.c_size_t(), _ffi.Detail()
        _check(_ffi.settings_apply_env_text(self._block, data, len(data), _byref(applied), _byref(detail)),
               detail, text, file)
        self._note_text(text, file, yaml=False)
        return applied.value

    def apply_environ(self, environ: Mapping[str, str]) -> int:
        """Apply each variable `RICEMATH_AGN_*` of a mapping, in sorted order; returns the number applied."""
        count = 0
        for name in sorted(n for n in environ if n.startswith(_PREFIX)):
            name_b, value_b = name.encode("utf-8"), environ[name].encode("utf-8")
            applied, detail = ctypes.c_int32(), _ffi.Detail()
            status = _ffi.settings_apply_env_var(self._block, name_b, len(name_b), value_b, len(value_b),
                                                 _byref(applied), _byref(detail))
            _check(status, detail, f"{name}={environ[name]}")
            count += applied.value
            if applied.value:
                self._origin[_top(name[len(_PREFIX):].lower().replace("__", "."))] = ("environment variable", name)
        return count

    def _note_text(self, text, file, yaml):
        """Remember the place (file and line, or the text) of each key that the text names."""
        where = file or ("YAML text" if yaml else ".env text")
        kind = "file" if file else "text"
        top = None
        for number, raw in enumerate(text.splitlines(), 1):
            body = raw.split("#")[0].rstrip()
            if not body.strip():
                continue
            if yaml:
                indent = len(body) - len(body.lstrip())
                name = body.strip().split(":")[0].strip()
                if indent == 0 and name == "agn":
                    continue
                if indent <= 2:
                    top = _top(name)
                    self._origin[top] = (kind, f"{where}:{number}")
            else:
                name, _, _ = body.strip().partition("=")
                name = name.strip()
                if name.startswith(_PREFIX):
                    self._origin[_top(name[len(_PREFIX):].lower().replace("__", "."))] = (kind, f"{where}:{number}")

    # -- values --------------------------------------------------------------------------------
    def _measured(self, key):
        out, detail = _ffi.Measured(), _ffi.Detail()
        data = _key_bytes(key)
        _check(_ffi.settings_get(self._block, data, len(data), _byref(out), _byref(detail)), detail)
        return out.value, out.std_dev

    def get(self, key: str) -> float | Measured | str:
        """The value of a key: a float, a `Measured`, or the name of a set."""
        try:
            value, std_dev = self._measured(key)
        except ValueError:
            name = self._set_name(key)
            if name is None:
                raise
            return name
        return Measured(value, std_dev) if std_dev != 0 else value

    def set(self, key: str, value: SettingValue, std_dev: float | None = None) -> None:
        """Set a key: a number, a `Fraction` (exact), a pair (value, std_dev), a `Measured`, or a set name."""
        self._set(key, value, std_dev)
        self._origin[_top(key)] = ("program", "set()")

    def _set(self, key, value, std_dev=None):
        detail, data = _ffi.Detail(), _key_bytes(key)
        if isinstance(value, str):
            name = value.encode("utf-8")
            _check(_ffi.settings_set_named(self._block, data, len(data), name, len(name), _byref(detail)), detail)
            return
        if isinstance(value, tuple):
            value, std_dev = value
        if isinstance(value, Fraction):
            _check(_ffi.settings_set_fraction(self._block, data, len(data), value.numerator, value.denominator,
                                              _byref(detail)), detail)
            if std_dev is not None:
                self._set(key + "_sd", std_dev)
            return
        _check(_ffi.settings_set(self._block, data, len(data), float(value),
                                 0.0 if std_dev is None else float(std_dev), _byref(detail)),
               detail)

    def update(self, mapping: Mapping[str, SettingValue]) -> None:
        """Set each key of a mapping (keys with dots or `__`)."""
        for key, value in mapping.items():
            self.set(key.replace("__", "."), value)

    def _set_name(self, key):
        path = key.split(".")
        lines = self.yaml().splitlines()[1:]
        want = [path[0]] + ([path[1]] if len(path) > 1 else [])
        for i, line in enumerate(lines):
            body = line.split("#")[0].rstrip()
            if body.strip() == want[0] + ":" or body.startswith("  " + want[0] + ": "):
                if body.startswith("  " + want[0] + ": ") and len(path) == 1:
                    return body.split(": ", 1)[1].strip()
                if len(path) == 1 and i + 1 < len(lines):
                    nxt = lines[i + 1].split("#")[0].strip()
                    if nxt.startswith("set: "):
                        return nxt[5:].strip()
        return None

    def __getattr__(self, name: str) -> float | Measured | str:
        if name.startswith("_"):
            raise AttributeError(name)
        try:
            return self.get(name.replace("__", "."))
        except ValueError as error:
            raise AttributeError(f"no setting {name!r}") from error

    def __setattr__(self, name: str, value: SettingValue) -> None:
        if name.startswith("_"):
            raise AttributeError(name)
        self.set(name.replace("__", "."), value)

    # -- output ------------------------------------------------------------------------------
    def describe(self, as_dict: bool = False) -> "str | dict[str, dict[str, Any]]":
        """Each setting with value, standard deviation, unit, citation and source (default, file:line,
        environment variable or program). Text, or a dictionary keyed by the setting name with `as_dict=True`."""
        count, detail = ctypes.c_size_t(), _ffi.Detail()
        _check(_ffi.settings_info_count(_byref(count), _byref(detail)), detail)
        rows = {}
        for index in range(count.value):
            info = _ffi.SettingInfo()
            _check(_ffi.settings_info(index, _byref(info), _byref(detail)), detail)
            key = _ffi.text_of(info.key, info.key_len)
            value = self.get(key)
            std_dev = None
            if isinstance(value, Measured):
                value, std_dev = value
            elif not isinstance(value, str):
                try:
                    std_dev = self._measured(key)[1]
                except ValueError:
                    std_dev = None
            kind, where = self._origin.get(key, ("default", ""))
            unit = _ffi.text_of(info.unit, info.unit_len)
            rows[key] = {
                "value": value, "std_dev": std_dev, "unit": "" if unit == "-" else unit,
                "citation": _ffi.text_of(info.citation, info.citation_len),
                "locator": _ffi.text_of(info.locator, info.locator_len),
                "source": kind, "where": where,
            }
        if as_dict:
            return rows
        lines = []
        for key, row in rows.items():
            sd = "" if row["std_dev"] is None else f" +/- {row['std_dev']:g}"
            unit = f" {row['unit']}" if row["unit"] else ""
            cite = row["citation"] + (f" ({row['locator']})" if row["locator"] and row["locator"] != "-" else "")
            source = row["source"] + (f" {row['where']}" if row["where"] else "")
            lines.append(f"{key} = {row['value']}{sd}{unit}; {cite}; source: {source}")
        return "\n".join(lines) + "\n"
    def yaml(self) -> str:
        """The settings as config text."""
        capacity = 1 << 14
        while True:
            buf, need, detail = ctypes.create_string_buffer(capacity), ctypes.c_size_t(), _ffi.Detail()
            status = _ffi.settings_yaml(self._block, buf, capacity, _byref(need), _byref(detail))
            if status == 5:
                capacity = need.value
                continue
            _check(status, detail)
            return buf.value.decode("utf-8")

    def fingerprint(self) -> int:
        """The fingerprint (FNV-1a 64 bit of the config text)."""
        out, detail = ctypes.c_uint64(), _ffi.Detail()
        _check(_ffi.settings_fingerprint(self._block, _byref(out), _byref(detail)), detail)
        return out.value

    def copy(self) -> "Settings":
        """An independent copy."""
        other = Settings()
        ctypes.memmove(other._block, self._block, _SIZE)
        other._origin.update(self._origin)
        return other

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Settings) and self.fingerprint() == other.fingerprint()

    __hash__: ClassVar[None] = None  # type: ignore[assignment]  # pyright: ignore[reportIncompatibleMethodOverride]

    def __repr__(self) -> str:
        return f"Settings(fingerprint={self.fingerprint():#018x})"


def load_env_file(path: str | os.PathLike[str]) -> Settings:
    """Read a `.env` file and give a `Settings`. It does not change os.environ."""
    text = Path(path).read_text(encoding="utf-8")
    result = Settings()
    result.apply_env_text(text, file=str(path))
    return result
