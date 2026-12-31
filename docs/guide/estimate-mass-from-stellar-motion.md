# Estimate mass from stellar motion

Use the spread of stellar velocities (velocity dispersion) to estimate black hole mass.
The host relation returns log10 of the mass in solar masses.

<!-- checked-example -->

## Example

Use a project with `ricemath-agn` as a dependency.
This program uses the built-in defaults.

```rust
use ricemath_agn::scaling::log_mass_msun_from_velocity_dispersion;

fn main() -> Result<(), ricemath_agn::Error> {
    let velocity_dispersion_km_s = 200.0; // stellar velocity dispersion
    let mass = log_mass_msun_from_velocity_dispersion(velocity_dispersion_km_s)?;
    println!("log10(M/Msun) = {mass:.2}");
    Ok(())
}
```

The same call in Python uses `pyrmathagn` with fresh default settings:

```python
import pyrmathagn as agn

# velocity dispersion in km/s; output is log10 mass in solar masses
mass = agn.log_mass_msun_from_velocity_dispersion(200.0, settings=agn.Settings())
print(f"log10(M/Msun) = {mass:.2f}")
```

Both programs print this rounded result:

```text
GENERATED
```

## Inputs

| Input | Unit | Range | Outside the range |
|---|---|---|---|
| velocity_dispersion_km_s | km/s | finite, > 0 | `OutOfRange` |

## Errors

Rust returns `Error::OutOfRange` for invalid inputs or settings.
Check the units and the named argument before retrying.
`Error::NotFinite` means a calculation produced a non-finite result; check its scale.
Python raises `agn.AgnError`; inspect its `argument` and `kind`.

## Pitfalls

Use `f64`, not `f32`; luminosities in erg/s can exceed the `f32` range.
Give stellar velocity dispersion, not the FWHM of a broad emission line.
The result is a logarithm, not a linear mass.
The default set is `kh13_msigma` in `Settings::scaling_velocity_dispersion`.
Use `_budget` to include the intrinsic scatter in a reported uncertainty.
An unbounded stored calibration range does not promise accuracy for every galaxy.

See [the function list](../pages/functions.md#log_mass_msun_from_velocity_dispersion),
[calibrations](../pages/calibrations.md), [settings](../pages/settings.md),
[numbers with an uncertainty](numbers-with-an-uncertainty.md) and [the related guide](estimate-mass-from-a-broad-line.md).
The [function specification](../../spec/functions/log_mass_msun_from_velocity_dispersion.yaml) gives the input rules.
