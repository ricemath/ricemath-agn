# Line profiles and outflows (Rust): expansion note

## New signatures (module `outflow`)

All functions return `Result<_, Error>` (plain and `_with`), `Result<Uncertain<f64>, UncertainError>` (`_u`) or `Result<Propagated<f64, N>, UncertainError>` (`_propagate`).

- `profile_velocities(velocity_km_s: &[f64], flux: &[f64]) -> Result<LineVelocities, Error>`
- `profile_velocities_u(velocity_km_s: &[f64], flux: &[Measured<f64>]) -> Result<LineVelocitiesU, UncertainError>`
- `gaussian_sum_velocities(components: &[GaussianComponent]) -> Result<LineVelocities, Error>`
- `gaussian_sum_velocities_u(components: &[GaussianComponentU]) -> Result<LineVelocitiesU, UncertainError>`
- `outflow_max_velocity_km_s`, `_with`, `_u`, `_propagate` (shift, sigma)
- `ionised_gas_mass_balmer_msun`, `_with`, `_u`, `_propagate` (line, luminosity_erg_s, density_cm3)
- `ionised_gas_mass_oiii_msun`, `_with`, `_u`, `_propagate` (luminosity_erg_s, density_cm3, log_oxygen_to_solar)
- `mass_outflow_rate_msun_yr`, `_with`, `_u`, `_propagate` (mass_msun, velocity_km_s, radius_kpc)
- `outflow_kinetic_power_erg_s`, `_with`, `_u`, `_propagate` (mass_rate_msun_yr, velocity_km_s, sigma_km_s)
- `outflow_momentum_rate_dyn`, `_with`, `_u`, `_propagate` (mass_rate_msun_yr, velocity_km_s)

New types: `LineVelocities`, `LineVelocitiesU`, `GaussianComponent`, `GaussianComponentU`, `settings::LineGasMass`, `settings::GasMassLine`.
New settings: `outflow_geometry_factor`, `outflow_velocity_sigma_factor`, `density_condensation_factor`, `gas_mass_hbeta`, `gas_mass_halpha`, `gas_mass_oiii`.
The profile functions have no `_with` and no `_propagate` form (they use no setting; the number of inputs is not fixed).

## Sets

All seven sets of the task were read again in the fetched documents; each reading equals the planner record, so all are shipped:
`carniani15_mass_hbeta` (1.7e9, Eq. 7), `fiore17_mass_hbeta` (7.8e8, Eq. B.4), `nesvadba17_mass_hbeta` (9.5e8, Eq. 2), `nesvadba17_mass_halpha` (3.3e8, Eq. 1),
`carniani15_mass_oiii` (0.8e8, Eq. 5), `fiore17_mass_oiii` (4.0e7, Eq. B.3), `canodiaz12_mass_oiii` (5.33e7, Eq. B.5; the main text prints 5.3e7).
The reference luminosity and density of each set are the ones that the text of the equation gives. The `fiore17_vmax`, `fiore17_rate` and `carniani15_rate_thin` forms were read in the documents and equal the records.

## Method and accuracy

- The percentiles of `profile_velocities` are the roots of the quadratic cumulative flux in an interval, in a form without cancellation (`t = 2r / (g0 + sqrt(g0^2 + 4 a r))`). They agree with the mpmath generator (`tools/oracle/outflow.py`) to a relative 1e-11 in the tests, the derivatives to 1e-9.
- The percentiles of `gaussian_sum_velocities` come from a Newton iteration inside a bisection bracket (the bracket of the task text); `z_p` is found by bisection on `Phi`, so the code holds no decimal constant of it. Agreement with the generator: relative 1e-11; derivatives (implicit) 1e-8 (absolute floor 1e-4 km/s per unit).
- A finely sampled sum of two Gaussians (801 samples over 2000 km/s) agrees with the exact sum to better than 1e-2 km/s; the error falls with a finer grid.
- The Monte Carlo test (fixed seed, 20000 draws) of the rate agrees with the first-order standard deviation to 6 per cent.

## Left out

Nothing of the task text. Choices: a zero flux at a percentile velocity makes each output that uses it `Unavailable` (also in the outputs that are combinations of it). The `_u` form of `outflow_max_velocity_km_s` gives the warning `near_limit` within 2 standard deviations of a shift of 0; the step across the bend is 0, and the standard deviation is the same on both sides.
