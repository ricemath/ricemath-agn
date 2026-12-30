# Numbers with an uncertainty

Call a function with plain numbers and you get a plain number:

```rust
use ricemath_agn::eddington::eddington_luminosity_erg_s;

let l = eddington_luminosity_erg_s(1.0e8).unwrap(); // mass in solar masses
println!("{l:.4e} erg/s");
```

```text
1.2571e46 erg/s
```

## Without uncertainty nothing changes

You do not need any uncertainty type. The plain call uses the built-in default settings and returns an `f64`. It gives no warning. A bad argument gives an `Err`.

## When to use it

Use the uncertain form when your inputs are measured, for example a black hole mass from a broad line. You pass each input as a value and a standard deviation. You get the value of the result, its standard deviation and an optional warning.

## What std_dev means

`std_dev` is one standard deviation of the number, in the unit of the number. It is never negative, infinite or NaN. The result is a first order estimate: the library uses the exact derivative of the formula at your value. It does not run a simulation. For a large `std_dev` the true spread can differ from the result.

## Exact numbers

The `Measured` type is shared by the ricemath libraries (it comes from `ricemath-core`), so you can pass the same value to another ricemath library with no conversion.

A `std_dev` of 0 marks an exact number. `Measured::exact(x)` is the same as `Measured::new(x, 0.0)`.

When all inputs and all used settings are exact, the result has `std_dev` 0.

## Example: the Eddington luminosity

The mass is 1e8 solar masses with a standard deviation of 1e7. The plain call and the uncertain call are side by side. Rust:

```rust
use ricemath_agn::eddington::{eddington_luminosity_erg_s, eddington_luminosity_erg_s_u};
use ricemath_agn::{Measured, Settings};

let plain = eddington_luminosity_erg_s(1.0e8).unwrap();
let mass = Measured::new(1.0e8, 1.0e7).unwrap();
let r = eddington_luminosity_erg_s_u(&Settings::DEFAULT, mass).unwrap();
println!("plain: {plain:.4e} erg/s");
println!("uncertain: {:.4e} +/- {:.4e} erg/s", r.value, r.std_dev);
```

The gate runs `examples/guide_uncertainty.rs`. Its output is below. A test compares each line with this page.

```text
plain: 1.2571e46 erg/s
uncertain: 1.2571e46 +/- 1.2571e45 erg/s
exact input: 1.2571e46 +/- 1.2350e37 erg/s
G: 6.6743e-11 +/- 1.5e-15
c: 2.99792458e8 +/- 0e0
exact settings: true
wide: 1.257e46 +/- 7.542e45, near_limit: mass_msun
correlated ratio: 0.0796 +/- 0.0080
independent ratio: 0.0796 +/- 0.0113
```

Look at the line "exact input": the mass is exact, but the result still has a small `std_dev`. It comes from the settings: the constant G is measured.

Go, Python, R and JavaScript have the same call. Each takes the mass with its standard deviation and gives the same numbers.

```go
r, _ := agn.EddingtonLuminosityErgSU(agn.DefaultSettings(), agn.Measured{Value: 1e8, StdDev: 1e7})
fmt.Printf("uncertain: %.4e +/- %.4e erg/s\n", r.Value, r.StdDev)
```

```text
uncertain: 1.2571e+46 +/- 1.2571e+45 erg/s
```

```python
import pyrmathagn as agn
print(agn.eddington_luminosity_erg_s((1e8, 1e7)))
```

```r
eddington_luminosity_erg_s(1e8, std_dev = 1e7)
```

The JavaScript package takes `{ value, stdDev }` for an argument; see `wasm/js/README.md`. The Go example is run by `go test`.

## A warning and an unavailable output

A result can carry a warning. `near_limit: mass_msun` means the value plus or minus 2 standard deviations leaves the range of that input. The result is complete. In the output above, the line "wide" shows it. `outside_calibration` means an input is outside the range where a calibration set was fitted.

A function with several outputs can mark one output `Unavailable` with a reason. The other outputs stay. It prints as `unavailable: <reason>`.

## Linked inputs

Inputs that are not independent need a correlation matrix. Use the `_propagate` form: it takes the values, the standard deviations and `Some(&matrix)`. It also gives the gradient. The matrix is symmetric, has 1 on the diagonal, and must be a valid correlation matrix. Otherwise you get `BadCorrelation`. The two lines "ratio" above show the effect for a luminosity and a mass with a correlation of 0.5.

## Which constants and settings are exact

Each setting has a value and a `std_dev`. `Settings::info()` lists every setting. Its field `exact` is true when the default is exact. `Settings::get(key)` gives the `Measured` value of one key, so `get(key).std_dev()` tells it. The speed of light is exact. G is measured. The output above shows both ("c" and "G").

## What exact means here

A fraction in a formula stays two integers until one rounding to a 64-bit number. For example 4/405 is the `f64` nearest to the fraction, not a rounded decimal text. `ricemath_agn::exact::fraction(num, den)` does this. The result of a function is still a rounded 64-bit number; with exact inputs its standard deviation is 0. See `spec/exact.md`.

## When the plus-or-minus error is misleading

The `std_dev` of a result is a first order estimate. It is good when the relative error of each input is small. Use this rule of thumb:

1. **Below about 5 % relative error of the result, the usual `std_dev` is sufficient.** Use the `_u` or `_propagate` forms and read the value and its `std_dev`.
2. **Above about 5 %, use the ratio interval** of the ricemath-uncertain library, function `ratio_interval`. The ratio of two measured numbers, for example the Eddington ratio where the black hole mass is below the line, can have a large and asymmetric uncertainty. The method is described on the page `docs/guide/ratio-of-two-measured-numbers.md` of the repository https://github.com/ricemath/ricemath-uncertain. The interval is not symmetric around the value, so do not write it as value plus or minus one number.
3. **An error that is a factor is not a normal error.** A mass known to 0.3 dex is a factor of about 2 either way. For such an error use the logarithm of the quantity, or the Monte Carlo function of ricemath-uncertain. The ratio interval is not correct for a factor error.

The worked example below has a luminosity known to 1 % and a mass known to 10 %. The mass is above the 5 % limit, so rule 2 applies. The gate runs `examples/guide_ratio_section.rs`, and a test compares its output with this page. Its output is below.

```text
ratio: 7.9550e-2
relative error: 0.1005
std dev: 7.9947e-3
```

The relative error of the ratio is 0.1005, which is above 5 %. The `std_dev` printed here is the first order value of this library. For this ratio, report the interval from `ratio_interval` instead of `ratio +/- std dev`.
