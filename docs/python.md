# Python package pyrmathagn

`python/` holds the package `pyrmathagn`. It calls the C library (`capi/`) with `ctypes`. It has no dependency and
needs Python 3.10 or later. Licence: MIT OR Apache-2.0.
The Fortran package in `fortran/` has the same function names, settings and errors (see `fortran/README.md`).

## The library file

The loader looks first in `python/pyrmathagn/_lib/`, then in `target/release/` and `target/debug/` of a build from
source (`cargo build -p ricemath-agn-capi`). No built library is a tracked file.

## Settings

```python
import pyrmathagn as agn
from fractions import Fraction

s = agn.Settings()                          # the defaults
s = agn.Settings.from_file("ricemath.yml")  # section `agn`
s = agn.Settings.from_env()                 # variables RICEMATH_AGN_*
s = agn.load_env_file(".env")               # a Settings; os.environ does not change
s.constants__speed_of_light = Fraction(1, 3)   # exact: goes through the fraction call
s.radiative_efficiency = (0.2, 0.03)        # value and standard deviation
s.continuum_corrections = "shen11_bc_dr7"   # a set field is chosen by its key
```

A `.` of a key is `__` in the attribute name; `get("a.b")` and `set("a.b", v)` take the key with dots. Other
methods: `yaml()`, `fingerprint()`, `copy()`, `validate()`, `keys()`.

## Order of the sources

The module object `agn.settings` is made at import: defaults, then the file that the variable `RICEMATH_CONFIG`
names, then the variables `RICEMATH_AGN_*`. After that, the values that the program sets. Last, the argument
`settings=` of one call (a `Settings`, or a mapping of changes to `agn.settings`). The package never searches a
folder for a file. A wrong file at import gives a `ConfigError` that names the file and the line.

## Errors

`AgnError` and `ConfigError` are also a `ValueError`. Fields: `kind`, `line`, `key`, `reason`.

## Functions

`eddington_luminosity_erg_s`, `eddington_ratio`, `accretion_rate_msun_yr`, `eddington_accretion_rate_msun_yr`,
`salpeter_time_yr`, `virial_product_msun`, `hbeta_log_radius_light_days`, `xray_bolometric_correction`, `alpha_ox`
and `eddington_luminosity_erg_s_u`. Open: the other functions of `docs/pages/functions.md`.

## Functions

Each public Rust function has a Python function of the same name and the same keyword names. `python/pyrmathagn/functions.py`
is written by `tools/gen_python.py` from the C header (`python3 -I tools/gen_python.py`); the gate fails when the file differs.
The five functions with array or struct arguments are in `pyrmathagn/arrays.py`.

```python
import pyrmathagn as agn

agn.eddington_ratio(1e45, 1e8)                          # a float; uses agn.settings
agn.eddington_ratio(1e45, 1e8, settings=agn.Settings()) # the last word
r = agn.eddington_ratio(1e45, (1e8, 1e7))               # (value, std_dev): an Uncertain
r.value, r.std_dev, r.warning                           # warning is None or Caution(kind, input)
agn.eddington_ratio((1e45, 1e44), (1e8, 1e7), correlation=[[1, 0.5], [0.5, 1]])
b = agn.virial_log_mass_msun("vp06_hbeta_fwhm_l5100", 3000.0, 1e44, budget=True)  # or virial_log_mass_msun_budget
b.from_inputs, b.from_settings, b.scatter, b.total
agn.single_epoch_log_mass_msun(agn.Line.HBETA, 3000.0, 1e44)
agn.calibrations()                                      # key -> citation
```

Enums are `Line`, `WidthKind`, `Band`, `Doublet` and `Class`. A function without a `_budget` form raises `TypeError` for
`budget=True`. Left out: `linear_from_log10`, `log10_from_linear` (plain Python arithmetic) and the internal batch kernels.

The Java package `com.ricemath.agn` (`java/`) has the same function names, settings and errors: see `java/README.md`.

## Excel

The Excel add-in in `excel-xll/` has the same function names (`RMAGN_` and capitals), the same settings calls and the same tests as this package. Its list of functions is written by `tools/gen_excel_xll.py` from the same C header as `functions.py`.

The Perl package `Math::RiceMath::Agn` (`perl/`) has the same function names, settings and errors; see `perl/README.md`.

The same library is available in C# (`csharp/`); see `csharp/README.md`.

Excel (Office.js): the folder `excel/` has the same names and settings as custom functions of `RICEMATH.AGN`; see `excel/README.md`.

The COBOL package (`cobol/`, GnuCOBOL) has the same functions, settings and errors as this package; see `cobol/README.md`.

The Ada library (`ada/`) has the same settings and error kinds; see `ada/README.md`.

The MATLAB and GNU Octave package `ricemath.agn` (`matlab/`) has the same function names, settings and errors (`ricemath:agn:<kind>`).

The Go package (`go/`) has the same functions, settings and errors as this package; see `go/README.md`.
