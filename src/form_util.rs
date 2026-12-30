//! Shared helpers of the `_u`, `_propagate` and `_budget` forms of the modules `xray` and `radio`.

use crate::error::Error;
use crate::uncertain::{Budget, Measured, Propagated, Uncertain, UncertainError};
use crate::virial::{Core, Limit, NO_RANGE, budget as make_budget, parts, propagated, split};

/// The `_propagate` form: the value, the standard deviation and the gradient.
pub(crate) fn prop_of<const N: usize>(
    limits: &[Limit; N],
    values: &[f64; N],
    std_devs: &[f64; N],
    correlation: Option<&[[f64; N]; N]>,
    core: impl Fn(&[f64; N]) -> Core<N>,
    out: &'static str,
) -> Result<Propagated<f64, N>, UncertainError> {
    let p = parts(
        limits,
        &[NO_RANGE; N],
        values,
        std_devs,
        correlation,
        core,
        out,
    )?;
    propagated(&p, out)
}

/// The `_u` form.
pub(crate) fn u_of<const N: usize>(
    limits: &[Limit; N],
    inputs: [Measured<f64>; N],
    core: impl Fn(&[f64; N]) -> Core<N>,
    out: &'static str,
) -> Result<Uncertain<f64>, UncertainError> {
    let (v, u) = split(inputs);
    Ok(prop_of(limits, &v, &u, None, core, out)?.output)
}

/// The `_budget` form.
pub(crate) fn budget_of<const N: usize>(
    limits: &[Limit; N],
    inputs: [Measured<f64>; N],
    core: impl Fn(&[f64; N]) -> Core<N>,
    scatter: f64,
    out: &'static str,
) -> Result<Budget<f64>, UncertainError> {
    let (v, u) = split(inputs);
    let p = parts(limits, &[NO_RANGE; N], &v, &u, None, core, out)?;
    Ok(make_budget(&p, scatter))
}

/// `Ok` when `ok`, else the error of the argument `name`.
pub(crate) fn require(ok: bool, name: &'static str) -> Result<(), Error> {
    if ok {
        Ok(())
    } else {
        Err(Error::OutOfRange { argument: name })
    }
}
