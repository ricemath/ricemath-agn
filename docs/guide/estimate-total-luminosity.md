# Estimate total luminosity

Convert continuum luminosity into total (bolometric) luminosity with a band correction.
Use `bolometric_luminosity_continuum_erg_s` for the selected continuum band.

<!-- checked-example -->

## Example

Use a project with `ricemath-agn` as a dependency.
This program uses the built-in defaults.

```rust
use ricemath_agn::bolometric::{bolometric_luminosity_continuum_erg_s, ContinuumBand};

fn main() -> Result<(), ricemath_agn::Error> {
    let luminosity_erg_s = 1.0e44; // lambda L_lambda at 5100 Angstrom
    let total = bolometric_luminosity_continuum_erg_s(
        ContinuumBand::Angstrom5100, luminosity_erg_s,
    )?;
    println!("L_bol = {:.2} * 1e44 erg/s", total / 1.0e44);
    Ok(())
}
```

The same call in Python uses `pyrmathagn` with fresh default settings:

```python
import pyrmathagn as agn

total = agn.bolometric_luminosity_continuum_erg_s(
    agn.Band.B5100, 1.0e44, settings=agn.Settings())
print(f"L_bol = {total / 1.0e44:.2f} * 1e44 erg/s")
```

Both programs print this rounded result:

```text
L_bol = 9.26 * 1e44 erg/s
```

## Inputs

| Input | Unit | Range | Outside the range |
|---|---|---|---|
| band | Angstrom | 5100, 3000 or 1350; choose an enum variant | invalid Rust variants do not compile |
| luminosity_erg_s | erg/s | finite, > 0 | `OutOfRange` |

## Errors

Rust returns `Error::OutOfRange` for invalid inputs or settings.
Check the units and the named argument before retrying.
`Error::NotFinite` means a calculation produced a non-finite result; check its scale.
Python raises `agn.AgnError`; inspect its `key` and `kind`.

## Pitfalls

Use `f64`, not `f32`; luminosities in erg/s can exceed the `f32` range.
Use lambda L_lambda, not L_lambda or a flux measured at the telescope.
Match the luminosity wavelength to the band.
The default is `shen11_bc_dr7` in `Settings::continuum_corrections`.
Its source gives no coefficient uncertainty; this does not establish zero physical scatter.
A finite input can still overflow when multiplied by the correction.

See [the function list](../pages/functions.md#bolometric-corrections-module-bolometric),
[calibrations](../pages/calibrations.md), [settings](../pages/settings.md),
[numbers with an uncertainty](numbers-with-an-uncertainty.md) and [the related guide](estimate-the-eddington-ratio.md).
The [function specification](../../spec/functions/bolometric_luminosity_continuum_erg_s.yaml) gives the input rules.
