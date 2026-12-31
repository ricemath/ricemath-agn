# Estimate mass from a broad line

Use the width of broad H-beta and the continuum luminosity to estimate the black hole mass.
The result is log10 of the mass in solar masses.

<!-- checked-example -->

## Example

Use a project with `ricemath-agn` as a dependency.
This program uses the built-in defaults.

```rust
use ricemath_agn::virial::{single_epoch_log_mass_msun, BroadLine};

fn main() -> Result<(), ricemath_agn::Error> {
    let width_km_s = 4000.0; // full width at half maximum (FWHM)
    let luminosity_erg_s = 1.0e44; // lambda L_lambda at 5100 Angstrom
    let mass = single_epoch_log_mass_msun(BroadLine::HBeta, width_km_s, luminosity_erg_s)?;
    println!("log10(M/Msun) = {mass:.2}");
    Ok(())
}
```

The same call in Python uses `pyrmathagn` with fresh default settings:

```python
import pyrmathagn as agn

mass = agn.single_epoch_log_mass_msun(agn.Line.HBETA, 4000.0, 1.0e44,
                                      settings=agn.Settings())
print(f"log10(M/Msun) = {mass:.2f}")
```

Both programs print this rounded result:

```text
GENERATED
```

## Inputs

| Input | Unit | Range | Outside the range |
|---|---|---|---|
| line | none | `BroadLine` variant; H-beta here | Rust rejects an invalid variant |
| line_width_km_s | km/s | finite, > 0 | `OutOfRange` |
| luminosity_erg_s | erg/s | finite, > 0 | `OutOfRange` |

## Errors

Rust returns `Error::OutOfRange` for invalid inputs or settings.
Check the units and the named argument before retrying.
`Error::NotFinite` means a calculation produced a non-finite result; check its scale.
Python raises `agn.AgnError`; inspect its `argument` and `kind`.

## Pitfalls

Use `f64`, not `f32`; luminosities in erg/s can exceed the `f32` range.
Use the broad component, not a narrow component.
The H-beta default needs FWHM and the 5100 Angstrom continuum, not line luminosity.
The result is a logarithm, not a mass in solar masses.
Use the `_budget` form for input uncertainty, coefficient uncertainty and scatter.
Use `_u` or `_budget` to see warnings outside the calibration range.

See [the function list](../pages/functions.md#single_epoch_log_mass_msun),
[calibrations](../pages/calibrations.md), [settings](../pages/settings.md),
[numbers with an uncertainty](numbers-with-an-uncertainty.md) and [the related guide](estimate-the-eddington-ratio.md).
The [function specification](../../spec/functions/single_epoch_log_mass_msun.yaml) gives the input rules.
