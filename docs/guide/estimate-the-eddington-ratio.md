# Estimate the Eddington ratio

Divide the total luminosity by the Eddington luminosity with `eddington_ratio`.
The result is a ratio with no unit.

<!-- checked-example -->

## Example

Use a project with `ricemath-agn` as a dependency.
This program uses the built-in defaults.

```rust
use ricemath_agn::eddington::eddington_ratio;

fn main() -> Result<(), ricemath_agn::Error> {
    let luminosity_bol_erg_s = 1.0e45; // total (bolometric) luminosity
    let mass_msun = 1.0e8; // solar masses, not log10 mass
    let ratio = eddington_ratio(luminosity_bol_erg_s, mass_msun)?;
    println!("L_bol/L_Edd = {ratio:.4}");
    Ok(())
}
```

The same call in Python uses `pyrmathagn` with fresh default settings:

```python
import pyrmathagn as agn

ratio = agn.eddington_ratio(1.0e45, 1.0e8, settings=agn.Settings())
print(f"L_bol/L_Edd = {ratio:.4f}")
```

Both programs print this rounded result:

```text
L_bol/L_Edd = 0.0796
```

## Inputs

| Input | Unit | Range | Outside the range |
|---|---|---|---|
| luminosity_bol_erg_s | erg/s | finite, > 0 | `OutOfRange` |
| mass_msun | solar masses | finite, > 0 | `OutOfRange` |

## Errors

Rust returns `Error::OutOfRange` for invalid inputs or settings.
Check the units and the named argument before retrying.
`Error::NotFinite` means a calculation produced a non-finite result; check its scale.
Python raises `agn.AgnError`; inspect its `key` and `kind`.

## Pitfalls

Use `f64`, not `f32`; luminosities in erg/s can exceed the `f32` range.
Give total luminosity, not a single band luminosity.
Give mass in solar masses, not log10 mass or kilograms.
The allowed ratio has no upper cutoff at one.
A zero luminosity or zero mass is outside the input range.
Use `_propagate` for linked inputs and read the uncertainty guide before reporting an interval.

See [the function list](../pages/functions.md#module-eddington),
[calibrations](../pages/calibrations.md), [settings](../pages/settings.md),
[numbers with an uncertainty](numbers-with-an-uncertainty.md) and [the related guide](estimate-total-luminosity.md).
The [function specification](../../spec/functions/eddington_ratio.yaml) gives the input rules.
