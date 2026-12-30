"""Errors. Each one is also a ValueError and has the fields kind, line, key and reason."""
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from array import array

    from . import _ffi

_CONFIG: dict[int, str] = {30: "UnknownKey", 31: "UnknownSet", 32: "BadNumber", 33: "OutOfRange", 34: "NegativeStdDev",
           35: "BadSyntax", 36: "TooDeep", 37: "DuplicateKey", 38: "DuplicateSection", 39: "NotSupported"}
_OTHER: dict[int, str] = {1: "NullPointer", 2: "Internal", 3: "BadUtf8", 4: "Misaligned", 5: "BufferTooSmall", 6: "Length",
          10: "OutOfRange", 11: "NotFinite", 20: "BadStdDev", 21: "BadCorrelation", 22: "Unavailable"}


class AgnError(ValueError):
    """An error of a call. `kind` is the name of the kind, `line` is 0 when there is no line."""

    index: int | None = None  # set by an array call: the first failed element
    partial: "array[float] | array[int] | None" = None  # set by an array call: the result so far

    def __init__(self, kind: str, line: int = 0, key: str = "", reason: str = "", file: str | None = None) -> None:
        self.kind: str = kind
        self.line: int = line
        self.key: str = key
        self.reason: str = reason
        self.file: str | None = file
        where = ""
        if file:
            where = f"{file}: "
        if line:
            where += f"line {line}: "
        super().__init__(f"{where}{kind}" + (f" ({key})" if key else "") + (f": {reason}" if reason else ""))


class ConfigError(AgnError):
    """The config text is wrong."""


def _make(name: str, base: type[AgnError]) -> type[AgnError]:
    return type(name + "Error", (base,), {"__doc__": f"Kind {name}."})


CLASSES: dict[str, type[AgnError]] = {}
for _name in _CONFIG.values():
    CLASSES[_name] = _make("Config" + _name, ConfigError)
for _name in _OTHER.values():
    CLASSES.setdefault("call:" + _name, _make(_name, AgnError))


def from_status(status: int, detail: "_ffi.Detail", text: str | None = None, file: str | None = None) -> AgnError:
    """Build the error of a status code and a Detail record; `text` is the config text that was applied."""

    from . import _ffi
    key = _ffi.text_of(detail.argument, detail.argument_len)
    reason = _ffi.text_of(detail.reason, detail.reason_len)
    if status in _CONFIG:
        kind = _CONFIG[status]
        if not key and text is not None and detail.end > detail.start:
            key = text.encode("utf-8")[detail.start:detail.end].decode("utf-8", "replace")
        return CLASSES[kind](kind, detail.line, key, reason, file)
    kind = _OTHER.get(status, f"Status{status}")
    cls = CLASSES.get("call:" + kind, AgnError)
    return cls(kind, detail.line, key, reason, file)
