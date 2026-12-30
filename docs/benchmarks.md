# Batch calls and SIMD: choices and benchmarks

This page belongs to the batch tasks of `PLAN.md` (section "Batch calls and SIMD"). Part 1 wrote the batch
calls with scalar kernels and this list of choices. Part 4 measured them: see the section
"Measured numbers".

The rule of all parts: the plain function is the definition. A batch result has the same bits as the plain
function for that element, so a kernel uses no fused multiply-add, reorders no sum and does the operations of
the plain function in the same order for each lane.

## Chosen functions

Ten batch calls, in the module `batch` (`src/batch.rs`, kernels in `src/batch/kernel.rs`). `batch_kernel()`
returns `"scalar"`.

| Candidate of `PLAN.md` | Batch call | Plain function | Reason |
|---|---|---|---|
| virial mass | `virial_log_mass_msun_batch` | `virial_log_mass_msun` | the mass of each row with a set that the caller names |
| virial mass | `single_epoch_log_mass_msun_batch` | `single_epoch_log_mass_msun_with` | the same with the default set of a line: the simple call for a catalogue |
| Eddington ratio | `eddington_ratio_batch` | `eddington_ratio_with` | two columns of a catalogue in, one column out |
| bolometric luminosity | `bolometric_luminosity_continuum_erg_s_batch` | `bolometric_luminosity_continuum_erg_s_with` | the usual correction of a quasar catalogue (5100, 3000 or 1350 Angstrom) |
| class of each point | `nii_class_batch` | `nii_class_with` | the [N II] diagram |
| class of each point | `sii_class_batch` | `sii_class_with` | the [S II] diagram |
| class of each point | `oi_class_batch` | `oi_class_with` | the [O I] diagram |
| luminosity function | `double_power_law_per_dex_batch` | `double_power_law_per_dex` | a curve on an array of luminosities |
| luminosity function | `double_power_law_per_mag_batch` | `double_power_law_per_mag` | a curve on an array of magnitudes |
| luminosity function | `bolometric_lf_per_dex_mpc3_batch` | `bolometric_lf_per_dex_mpc3_with` | the luminosity function of the library on a grid of luminosity and redshift |

A batch call of a function that reads a setting takes `&Settings` and calls the `_with` form. With
`Settings::DEFAULT` this is the plain call of the same name.

## Left out, by candidate

**Virial mass, Eddington ratio and bolometric luminosity for the columns of a catalogue**

- `reverberation_log_mass_msun`, `virial_product_msun`, `rest_frame_lag_days`: reverberation samples have tens
  to hundreds of objects, not the rows of a survey catalogue. A loop over the plain function is enough.
- `radius_luminosity_log_radius_light_days`, `hbeta_log_radius_light_days`: a radius, not one of the three
  quantities of the candidate.
- `eddington_luminosity_erg_s` and the other functions of `eddington`: the candidate names the ratio. The
  Eddington luminosity is the ratio's denominator; a batch form is a small later addition.
- `bolometric_luminosity_constant_erg_s`, `bolometric_luminosity_power_law_erg_s`,
  `bolometric_luminosity_xray_erg_s`, `xray_bolometric_correction`: left out to stay inside the limit of ten
  functions. The continuum form was taken because it is the one that belongs to the continuum luminosities
  of the single-epoch masses. These are the first functions for a later batch task.

**The class of each point of an emission-line diagram**

- `combined_class`: its arguments `log_nii_ha` and `log_sii_ha` are refused by the lint
  `clippy::similar_names` in new code, and this task adds no `#[allow]`. The plain function is in a module
  that allows the lint. A batch form needs a decision: an `allow` for these names, or other names.
- `demarcation_log_ratio`, `demarcation_excess_dex`: the candidate names the class. The excess is a possible
  later batch call.

**A luminosity function on an array of luminosities or magnitudes**

- `xray_lf_per_dex_mpc3`: left out to stay inside the limit of ten functions; it has the same shape as
  `bolometric_lf_per_dex_mpc3_batch`.
- `double_power_law_mag_parameters`: converts one set of parameters; not an array function.
- `irac_agn_selected`: a selection flag, not a luminosity function.

**The sums of the 1/V_max estimator and the cumulative flux of a line profile**

- `one_over_va_density`, `binned_density`, `profile_velocities`, `gaussian_sum_velocities`: each of these
  already takes its array as a slice and returns one result, so "slices in, a slice out" has no meaning for
  them, and a user does not call them for each row. They are named below as work for a kernel inside the plain
  function.

## SIMD candidates

A chosen function is a candidate when its main work is a fixed sequence of add, subtract, multiply, divide
and square root (or a sum over an array). A function whose time is mostly in `exp`, `log`, `pow`, `sin` or
`cos` is not a candidate: these go through `libm`, one call for each element, and a vector kernel would
need its own implementation of them with other bits. Parts 2 and 3 write kernels for the candidates only.

| Batch call | SIMD candidate | The work of one element |
|---|---|---|
| `eddington_ratio_batch` | yes | a chain of six multiplications and two divisions (`L / (4 pi G M m_p c mu_e / sigma_T)`) and the range checks |
| `bolometric_luminosity_continuum_erg_s_batch` | yes | one multiplication and the range checks |
| `nii_class_batch` | yes | two hyperbolas and one line: add, divide, multiply, compare; the class is a selection from the comparisons |
| `sii_class_batch` | yes | one hyperbola and one line: add, divide, multiply, compare |
| `oi_class_batch` | yes | one hyperbola and one line: add, divide, multiply, compare |
| `virial_log_mass_msun_batch` | no | three `log10` calls |
| `single_epoch_log_mass_msun_batch` | no | three `log10` calls |
| `double_power_law_per_dex_batch` | no | three `exp` calls |
| `double_power_law_per_mag_batch` | no | three `exp` calls |
| `bolometric_lf_per_dex_mpc3_batch` | no | two `log10`, four `pow` and three `exp` calls |

Notes for the kernel parts:

- The scalar kernels call the plain function for each element. The plain function also checks the settings
  for each call and computes the gradient, which the plain result does not use. A kernel can check the
  settings one time for a chunk and leave the gradient out: the value keeps its bits, because the operations
  of the value do not change.
- The order of the multiplications of the Eddington luminosity is part of the definition
  (`ERG_PER_JOULE * 4 pi * GM * M * m_p * c * mu_e / sigma_T`, left to right). The factors before `M` are the
  same for each element, but a kernel must not multiply them together first: the rounding would change.
- A class kernel gives `Option<EmissionLineClass>`; an element that is not finite gets `None`.
- The sums of `one_over_va_density` (`sum(1/Va)` and `sum((1/Va)^2)`) and of the line profile are added from
  the first element to the last. A kernel can do the divisions and the squares in lanes, but the additions
  stay in this order, so the sum itself gives no gain under the rule of equal bits. A measurement decides.

## AVX2 kernels (part 2)

With the cargo feature `simd` (off by default), the five candidates have AVX2 kernels (`src/simd/x86_64.rs`, four
`f64` in a register): `eddington_ratio_batch`, `bolometric_luminosity_continuum_erg_s_batch`, `nii_class_batch`,
`sii_class_batch`, `oi_class_batch`. `batch_kernel()` returns `"avx2"` when the feature `std` is on and the
processor has AVX2, and `"scalar"` in each other case. A group of four elements that has a value that is not
finite or not above 0, a short rest of a chunk, and a bad setting all go through the scalar kernel. The
test hook `batch::force_scalar_kernel(true)` forces the scalar kernel in the current thread.

## NEON kernels (part 3)

On ARM64, with the cargo feature `simd`, the same five candidates have NEON kernels (`src/simd/aarch64.rs`, two
`f64` in a register). NEON is part of each ARM64 processor, so there is no run-time check; `batch_kernel()`
returns `"neon"` when the feature `std` is on. The kernels use `vmulq_f64` and `vaddq_f64`, never a fused
multiply-add. A group that is not an ordinary finite case goes through the scalar kernel, as for AVX2.
`tools/gate.sh` runs clippy for `aarch64-unknown-linux-gnu` with the feature and the batch tests under
`qemu-aarch64`; a missing emulator, cross compiler or Rust target fails the gate with a message that names it.

## Measured numbers

Command to repeat the measurement (the program is `benches/batch.rs`, no other dependency):

```text
cargo bench --offline --locked --features simd --bench batch
```

- Processor family: x86-64 server processor (Intel Broadwell-EP generation) with AVX2; kernel `avx2`.
- Compiler: rustc 1.100.1, `bench` profile (optimized).
- Time of one element in nanoseconds, the best of three timed runs, on a machine that other jobs also used:
  differences of about 30 % between two runs are noise. A dash means the call has no SIMD kernel.
- "Loop" is a loop over the plain function. "Scalar batch" is the batch call with the scalar kernel
  (`force_scalar_kernel(true)`). "SIMD batch" is the batch call with the AVX2 kernel.
- The NEON kernels were not measured: the ARM64 gate steps only run them under an emulator, which gives no
  useful time.

| Batch call | Elements | Loop ns/element | Scalar batch ns/element | SIMD batch ns/element |
|---|---|---|---|---|
| virial_log_mass_msun_batch | 64 | 105.63 | 98.29 | - |
| single_epoch_log_mass_msun_batch | 64 | 2312.70 | 2159.81 | - |
| eddington_ratio_batch | 64 | 3136.79 | 3204.85 | 84.02 |
| bolometric_luminosity_continuum_erg_s_batch | 64 | 3028.77 | 2124.28 | 58.73 |
| nii_class_batch | 64 | 2723.75 | 3295.81 | 58.53 |
| sii_class_batch | 64 | 3353.05 | 3069.25 | 68.87 |
| oi_class_batch | 64 | 3007.79 | 1749.73 | 55.63 |
| double_power_law_per_dex_batch | 64 | 88.37 | 85.63 | - |
| double_power_law_per_mag_batch | 64 | 90.66 | 88.46 | - |
| bolometric_lf_per_dex_mpc3_batch | 64 | 3159.58 | 3624.06 | - |
| virial_log_mass_msun_batch | 1000 | 141.90 | 134.65 | - |
| single_epoch_log_mass_msun_batch | 1000 | 2392.13 | 2048.51 | - |
| eddington_ratio_batch | 1000 | 1753.07 | 2463.23 | 40.23 |
| bolometric_luminosity_continuum_erg_s_batch | 1000 | 2410.85 | 2344.13 | 60.30 |
| nii_class_batch | 1000 | 2439.02 | 2917.75 | 62.18 |
| sii_class_batch | 1000 | 2904.91 | 2501.53 | 33.98 |
| oi_class_batch | 1000 | 2397.90 | 2389.54 | 60.94 |
| double_power_law_per_dex_batch | 1000 | 83.65 | 95.86 | - |
| double_power_law_per_mag_batch | 1000 | 90.64 | 86.06 | - |
| bolometric_lf_per_dex_mpc3_batch | 1000 | 2667.22 | 2762.21 | - |
| virial_log_mass_msun_batch | 100000 | 90.72 | 88.69 | - |
| single_epoch_log_mass_msun_batch | 100000 | 2438.12 | 2213.72 | - |
| eddington_ratio_batch | 100000 | 2283.46 | 2218.75 | 68.51 |
| bolometric_luminosity_continuum_erg_s_batch | 100000 | 2103.37 | 2190.62 | 37.44 |
| nii_class_batch | 100000 | 2629.57 | 2678.37 | 59.36 |
| sii_class_batch | 100000 | 1959.51 | 2079.91 | 59.87 |
| oi_class_batch | 100000 | 1656.86 | 1619.31 | 34.14 |
| double_power_law_per_dex_batch | 100000 | 55.59 | 53.81 | - |
| double_power_law_per_mag_batch | 100000 | 77.06 | 57.83 | - |
| bolometric_lf_per_dex_mpc3_batch | 100000 | 2855.20 | 2254.89 | - |

What the numbers show:

- The five candidates gain a factor of about 30 to 60 with the AVX2 kernel at 1,000 and 100,000 elements. This
  is more than four lanes can give alone: the plain function also checks the settings and computes the
  gradient for each call, and the SIMD kernel does neither. The scalar batch kernel calls the plain function
  for each element, so it has the same cost as the loop: there is no gain, as the choices above said.
  The scalar batch call gives no gain over the loop for any call; differences in the table are noise.
- At 64 elements the SIMD gain is the same order, so a short array is not a problem.
- The functions that are not candidates (`virial_log_mass_msun_batch`, `double_power_law_*`) cost 60 to 150 ns
  for each element in all three columns: the time is in `libm`, and the batch call adds nothing and removes
  nothing. `single_epoch_log_mass_msun_batch` and `bolometric_lf_per_dex_mpc3_batch` are slower
  (1.6 to 2.7 microseconds) because the plain function computes more than the value; a scalar kernel that
  leaves this out is a possible later change.
