//! Emission-line classification and density and temperature diagnostics.
//!
//! Notation: `x` is log10 of [N II] 6584, [S II] 6716+6731 or [O I] 6300 over H-alpha (`log_nii_ha`, `log_sii_ha`,
//! `log_oi_ha`). `y` is log10 of [O III] 5007 over H-beta (`log_oiii_hb`). Each is any finite number.
//!
//! A *curve* is a hyperbola `y = a / (x + b) + c` (it exists only on the left of its pole, `x < -b`) or a line
//! `y = slope x + intercept`. The sets of the default curves are fields of [`Settings`]; the calibration is in
//! `docs/pages/calibrations.md`.
//!
//! **Rule for "above".** A point is above a curve when `y` is equal to or larger than the curve, or when `x` is at
//! or on the right of the pole of a hyperbola. Else it is below. The papers do not assign a point that is exactly
//! on a curve; this choice is the choice of the library.
//!
//! A class has no standard deviation, so the class functions have only the forms `name` and `name_with`. For how
//! sure a class is, use [`demarcation_excess_dex_u`]: its value divided by its standard deviation says how many
//! standard deviations the point is from the curve.
//!
//! | function | forms | settings |
//! |---|---|---|
//! | `demarcation_log_ratio` | plain, `_u`, `_propagate` | none (the curve is an argument) |
//! | `demarcation_excess_dex` | plain, `_u`, `_propagate` | none (the curve is an argument) |
//! | `nii_class`, `sii_class`, `oi_class`, `combined_class` | plain, `_with` | the curves |
//! | `electron_density_cm3` | plain, `_with`, `_u`, `_propagate` | `density_sii`, `density_oii` |
//! | `electron_temperature_oiii_k` | plain, `_with`, `_u`, `_propagate` | `temperature_oiii` |

#![expect(
    clippy::trivially_copy_pass_by_ref,
    clippy::similar_names,
    reason = "numeric code: the form of the formula"
)]

use crate::error::Error;
use crate::settings::{
    DemarcationHyperbola, DemarcationLine, DensityDoublet, DoubletDensity, OiiiTemperature,
    Settings,
};
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError, Warning, WarningKind};
use crate::virial::{
    Core, Limit, NO_RANGE, NO_SET, above0, any_finite, check_limits, check_settings, finite, parts,
    propagated, split,
};

/// The class of a point of an emission-line diagram.
///
/// ```
/// use ricemath_agn::diagnostics::EmissionLineClass;
/// assert_ne!(EmissionLineClass::Seyfert, EmissionLineClass::Liner);
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmissionLineClass {
    /// Below the star-forming limit.
    StarForming,
    /// Between the star-forming limit and the maximum starburst curve (the [N II] diagram only).
    Composite,
    /// Above the maximum starburst curve and above the Seyfert / LINER line.
    Seyfert,
    /// Above the maximum starburst curve and below the Seyfert / LINER line.
    Liner,
    /// The diagrams of `combined_class` do not agree.
    Ambiguous,
}

/// A curve of a diagram: a hyperbola or a line.
///
/// ```
/// use ricemath_agn::diagnostics::Demarcation;
/// use ricemath_agn::settings::DemarcationLine;
/// let _ = Demarcation::Line(DemarcationLine::SCHAWINSKI07_NII);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Demarcation {
    /// `y = a / (x + b) + c`, on the left of the pole `x = -b`.
    Hyperbola(DemarcationHyperbola),
    /// `y = slope x + intercept`.
    Line(DemarcationLine),
}

type Sets = [(f64, f64); 3];

impl Demarcation {
    fn is_valid(&self) -> bool {
        match self {
            Self::Hyperbola(h) => h.is_valid(),
            Self::Line(l) => l.is_valid(),
        }
    }

    /// The pole of a hyperbola.
    fn pole(&self) -> Option<f64> {
        match self {
            Self::Hyperbola(h) => Some(-h.b.value()),
            Self::Line(_) => None,
        }
    }

    /// The curve at `x` (on the left of the pole), its derivative with respect to `x` and the
    /// `(standard deviation, derivative)` of each coefficient.
    fn eval(&self, x: f64) -> (f64, f64, Sets) {
        match self {
            Self::Hyperbola(h) => {
                let (a, b, c) = (h.a.value(), h.b.value(), h.c.value());
                let d = x + b;
                let q = a / (d * d);
                (
                    a / d + c,
                    -q,
                    [
                        (h.a.std_dev(), 1.0 / d),
                        (h.b.std_dev(), -q),
                        (h.c.std_dev(), 1.0),
                    ],
                )
            }
            Self::Line(l) => (
                l.slope.value() * x + l.intercept.value(),
                l.slope.value(),
                [(l.slope.std_dev(), x), (l.intercept.std_dev(), 1.0), NO_SET],
            ),
        }
    }

    fn check_x(&self, x: f64) -> Result<(), Error> {
        if !self.is_valid() {
            return Err(Error::OutOfRange { argument: "curve" });
        }
        match self.pole() {
            Some(p) if x >= p => Err(Error::OutOfRange { argument: "log_x" }),
            _ => Ok(()),
        }
    }

    /// `near_limit` when the pole is within 2 standard deviations of `x`.
    fn near_pole(&self, x: f64, u: f64) -> Option<Warning> {
        match self.pole() {
            Some(p) if u > 0.0 && x + 2.0 * u >= p => Some(Warning {
                kind: WarningKind::NearLimit,
                input: "log_x",
            }),
            _ => None,
        }
    }
}

impl From<DemarcationHyperbola> for Demarcation {
    fn from(h: DemarcationHyperbola) -> Self {
        Self::Hyperbola(h)
    }
}

impl From<DemarcationLine> for Demarcation {
    fn from(l: DemarcationLine) -> Self {
        Self::Line(l)
    }
}

fn pad(s: Sets) -> [(f64, f64); 8] {
    let mut o = [NO_SET; 8];
    o[..3].copy_from_slice(&s);
    o
}

type Check<'a, const N: usize> = &'a dyn Fn(&[f64; N]) -> Result<(), Error>;
type Warn<'a, const N: usize> = &'a dyn Fn(&[f64; N], &[f64; N], f64) -> Option<Warning>;

fn plain_value<const N: usize>(
    limits: &[Limit; N],
    v: &[f64; N],
    check: Check<'_, N>,
    core: &dyn Fn(&[f64; N]) -> Core<N>,
    out: &'static str,
) -> Result<f64, Error> {
    check_limits(limits, v)?;
    check(v)?;
    finite(core(v).value, out)
}

fn run<const N: usize>(
    limits: &[Limit; N],
    (v, u): (&[f64; N], &[f64; N]),
    correlation: Option<&[[f64; N]; N]>,
    check: Check<'_, N>,
    core: &dyn Fn(&[f64; N]) -> Core<N>,
    warn: Warn<'_, N>,
    out: &'static str,
) -> Result<Propagated<f64, N>, UncertainError> {
    check_limits(limits, v)?;
    check(v)?;
    let mut p = parts(limits, &[NO_RANGE; N], v, u, correlation, core, out)?;
    if p.warning.is_none() {
        p.warning = warn(v, u, p.value);
    }
    propagated(&p, out)
}

// ---------------------------------------------------------------- a: the curve

const LIM_A: [Limit; 1] = [any_finite("log_x")];

fn core_a(c: &Demarcation, v: &[f64; 1]) -> Core<1> {
    let (y, dydx, sets) = c.eval(v[0]);
    Core {
        value: y,
        grad: [dydx],
        sets: pad(sets),
    }
}

/// The value `y` of a curve at `log_x`.
///
/// Units: log10 of a line flux ratio (dex); `log_x` is any finite number. No setting. A hyperbola exists only on
/// the left of its pole: `log_x` at or on the right of `-b` is an error. The plain call gives no warning: use
/// `demarcation_log_ratio_u`; the standard deviations of the coefficients of the curve count there.
///
/// # Errors
/// `Error::OutOfRange` for a `log_x` that is not finite or is at or on the right of the pole, or for a curve with
/// a coefficient that is not finite.
///
/// ```
/// use ricemath_agn::diagnostics::{demarcation_log_ratio, Demarcation};
/// use ricemath_agn::settings::DemarcationHyperbola;
/// let c = Demarcation::Hyperbola(DemarcationHyperbola::KA03_SF_NII);
/// let y = demarcation_log_ratio(&c, -1.0).unwrap();
/// assert!((y - (0.61 / (-1.0 - 0.05) + 1.3)).abs() < 1e-12);
/// assert!(demarcation_log_ratio(&c, 0.05).is_err());
/// ```
///
/// # References
///
/// Method: `docs/methods/diagnostics.md#demarcation_log_ratio`.
/// - Kewley et al. 2001, Eq. 5, 6, 7 (read directly).
/// - Kauffmann 2003, Eq. 1 (read directly).
/// - Schawinski 2007, Eq. 1 (read directly).
/// - Kewley et al. 2006, Eq. 8-11 (read directly).
pub fn demarcation_log_ratio(curve: &Demarcation, log_x: f64) -> Result<f64, Error> {
    plain_value(
        &LIM_A,
        &[log_x],
        &|v| curve.check_x(v[0]),
        &|v| core_a(curve, v),
        "demarcation_log_ratio",
    )
}

/// `demarcation_log_ratio` with a standard deviation of `log_x` and of the coefficients of the curve.
///
/// A pole within 2 standard deviations of `log_x` gives the warning `near_limit`.
///
/// # Errors
/// `UncertainError::Plain` as in `demarcation_log_ratio`; `BadStdDev` for a standard deviation that is not
/// finite or is negative.
///
/// ```
/// use ricemath_agn::{diagnostics::{demarcation_log_ratio_u, Demarcation}, Measured};
/// use ricemath_agn::settings::DemarcationLine;
/// let c = Demarcation::Line(DemarcationLine::SCHAWINSKI07_NII);
/// let r = demarcation_log_ratio_u(&c, Measured::new(0.0, 0.1).unwrap()).unwrap();
/// assert!((r.value - 0.45).abs() < 1e-12 && (r.std_dev - 0.105).abs() < 1e-12);
/// ```
///
/// # References
///
/// Same method and sources as `demarcation_log_ratio`.
pub fn demarcation_log_ratio_u(
    curve: &Demarcation,
    log_x: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let (v, u) = split([log_x]);
    Ok(demarcation_log_ratio_propagate(curve, &v, &u, None)?.output)
}

/// The low-level form of `demarcation_log_ratio`: the value, the standard deviation and the derivative with
/// respect to `log_x`.
///
/// # Errors
/// As `demarcation_log_ratio_u`; `BadCorrelation` for a bad matrix.
///
/// ```
/// use ricemath_agn::diagnostics::{demarcation_log_ratio_propagate, Demarcation};
/// use ricemath_agn::settings::DemarcationLine;
/// let c = Demarcation::Line(DemarcationLine::SCHAWINSKI07_NII);
/// let p = demarcation_log_ratio_propagate(&c, &[0.0], &[0.0], None).unwrap();
/// assert_eq!(p.gradient[0], 1.05);
/// ```
///
/// # References
///
/// Same method and sources as `demarcation_log_ratio`.
pub fn demarcation_log_ratio_propagate(
    curve: &Demarcation,
    values: &[f64; 1],
    std_devs: &[f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    run(
        &LIM_A,
        (values, std_devs),
        correlation,
        &|v| curve.check_x(v[0]),
        &|v| core_a(curve, v),
        &|v, u, _| curve.near_pole(v[0], u[0]),
        "demarcation_log_ratio",
    )
}

// ---------------------------------------------------------------- b: the excess (derived)

const LIM_B: [Limit; 2] = [any_finite("log_x"), any_finite("log_y")];

fn core_b(c: &Demarcation, v: &[f64; 2]) -> Core<2> {
    let (y, dydx, sets) = c.eval(v[0]);
    let mut s = sets;
    for e in &mut s {
        e.1 = -e.1;
    }
    Core {
        value: v[1] - y,
        grad: [-dydx, 1.0],
        sets: pad(s),
    }
}

/// The vertical distance of a point from a curve in dex: `log_y` minus the curve at `log_x` (form `b`, derived
/// from the definition). It is positive above the curve. It is not the shortest distance to the curve.
///
/// Units: dex. No setting. The error is the one of `demarcation_log_ratio`. The plain call gives no warning: use
/// `demarcation_excess_dex_u`.
///
/// # Errors
/// `Error::OutOfRange` for an argument that is not finite, a `log_x` at or on the right of the pole, or a bad
/// curve.
///
/// ```
/// use ricemath_agn::diagnostics::{demarcation_excess_dex, Demarcation};
/// use ricemath_agn::settings::DemarcationLine;
/// let c = Demarcation::Line(DemarcationLine::SCHAWINSKI07_NII);
/// let e = demarcation_excess_dex(&c, 0.0, 0.75).unwrap();
/// assert!((e - 0.3).abs() < 1e-12);
/// ```
///
/// # References
///
/// Method: `docs/methods/diagnostics.md#demarcation_excess_dex`.
/// - No published source: derived.
pub fn demarcation_excess_dex(curve: &Demarcation, log_x: f64, log_y: f64) -> Result<f64, Error> {
    plain_value(
        &LIM_B,
        &[log_x, log_y],
        &|v| curve.check_x(v[0]),
        &|v| core_b(curve, v),
        "demarcation_excess_dex",
    )
}

/// `demarcation_excess_dex` with standard deviations of the inputs and of the coefficients of the curve.
///
/// This is the uncertainty form of a class: the value divided by the standard deviation says how many standard
/// deviations the point is from the curve. A pole within 2 standard deviations of `log_x` gives `near_limit`.
///
/// # Errors
/// As `demarcation_excess_dex`; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_agn::{diagnostics::{demarcation_excess_dex_u, Demarcation}, Measured};
/// use ricemath_agn::settings::DemarcationLine;
/// let c = Demarcation::Line(DemarcationLine::SCHAWINSKI07_NII);
/// let r = demarcation_excess_dex_u(&c, Measured::exact(0.0), Measured::new(0.75, 0.1).unwrap()).unwrap();
/// assert!((r.value / r.std_dev - 3.0).abs() < 1e-9);
/// ```
///
/// # References
///
/// Same method and sources as `demarcation_excess_dex`.
pub fn demarcation_excess_dex_u(
    curve: &Demarcation,
    log_x: Measured<f64>,
    log_y: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let (v, u) = split([log_x, log_y]);
    Ok(demarcation_excess_dex_propagate(curve, &v, &u, None)?.output)
}

/// The low-level form of `demarcation_excess_dex`: the value, the standard deviation and the gradient over
/// `[log_x, log_y]`.
///
/// # Errors
/// As `demarcation_excess_dex_u`; `BadCorrelation` for a bad matrix.
///
/// ```
/// use ricemath_agn::diagnostics::{demarcation_excess_dex_propagate, Demarcation};
/// use ricemath_agn::settings::DemarcationLine;
/// let c = Demarcation::Line(DemarcationLine::SCHAWINSKI07_NII);
/// let p = demarcation_excess_dex_propagate(&c, &[0.0, 0.75], &[0.0, 0.0], None).unwrap();
/// assert_eq!(p.gradient[1], 1.0);
/// ```
///
/// # References
///
/// Same method and sources as `demarcation_excess_dex`.
pub fn demarcation_excess_dex_propagate(
    curve: &Demarcation,
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    run(
        &LIM_B,
        (values, std_devs),
        correlation,
        &|v| curve.check_x(v[0]),
        &|v| core_b(curve, v),
        &|v, u, _| curve.near_pole(v[0], u[0]),
        "demarcation_excess_dex",
    )
}

// ---------------------------------------------------------------- c to f: the classes

fn above_h(h: &DemarcationHyperbola, x: f64, y: f64) -> bool {
    let pole = -h.b.value();
    x >= pole || y >= h.a.value() / (x + h.b.value()) + h.c.value()
}

fn above_l(l: &DemarcationLine, x: f64, y: f64) -> bool {
    y >= l.slope.value() * x + l.intercept.value()
}

fn finite_args(args: &[(f64, &'static str)]) -> Result<(), Error> {
    for &(x, name) in args {
        if !x.is_finite() {
            return Err(Error::OutOfRange { argument: name });
        }
    }
    Ok(())
}

fn curves_valid(s: &Settings) -> Result<(), Error> {
    check_settings(s)?;
    let ok = s.nii_star_forming_limit.is_valid()
        && s.nii_maximum_starburst.is_valid()
        && s.nii_seyfert_liner.is_valid()
        && s.sii_maximum_starburst.is_valid()
        && s.sii_seyfert_liner.is_valid()
        && s.oi_maximum_starburst.is_valid()
        && s.oi_seyfert_liner.is_valid();
    if ok {
        Ok(())
    } else {
        Err(Error::OutOfRange {
            argument: "settings",
        })
    }
}

/// The class of a point on the [N II] diagram, with the default settings (`nii_class_with`).
///
/// Test in this order: below `nii_star_forming_limit` is `StarForming`; below `nii_maximum_starburst` is
/// `Composite`; above `nii_seyfert_liner` is `Seyfert`; else `Liner`. The order matters, because the two
/// hyperbolas cross at a low `x`. The rule for "above" is in the module documentation. A class has no standard
/// deviation: see `demarcation_excess_dex_u`.
///
/// # Errors
/// `Error::OutOfRange` for an argument that is not finite (a finite point never fails).
///
/// ```
/// use ricemath_agn::diagnostics::{nii_class, EmissionLineClass};
/// assert_eq!(nii_class(-1.0, 0.0).unwrap(), EmissionLineClass::StarForming);
/// assert_eq!(nii_class(0.5, 1.0).unwrap(), EmissionLineClass::Seyfert);
/// ```
///
/// # References
///
/// Method: `docs/methods/diagnostics.md#nii_class`.
/// - Kauffmann 2003, Eq. 1 (read directly).
/// - Kewley et al. 2001, Eq. 5 (read directly).
/// - Schawinski 2007, Eq. 1 (read directly).
pub fn nii_class(log_nii_ha: f64, log_oiii_hb: f64) -> Result<EmissionLineClass, Error> {
    nii_class_with(&Settings::DEFAULT, log_nii_ha, log_oiii_hb)
}

/// `nii_class` with the curves of `settings`.
///
/// # Errors
/// `Error::OutOfRange` for an argument that is not finite, or a setting that is out of its range.
///
/// ```
/// use ricemath_agn::{diagnostics::nii_class_with, settings::Settings};
/// assert!(nii_class_with(&Settings::DEFAULT, 0.5, 0.5).is_ok());
/// ```
///
/// # References
///
/// Same method and sources as `nii_class`.
pub fn nii_class_with(
    s: &Settings,
    log_nii_ha: f64,
    log_oiii_hb: f64,
) -> Result<EmissionLineClass, Error> {
    finite_args(&[(log_nii_ha, "log_nii_ha"), (log_oiii_hb, "log_oiii_hb")])?;
    curves_valid(s)?;
    let (x, y) = (log_nii_ha, log_oiii_hb);
    Ok(if !above_h(&s.nii_star_forming_limit, x, y) {
        EmissionLineClass::StarForming
    } else if !above_h(&s.nii_maximum_starburst, x, y) {
        EmissionLineClass::Composite
    } else if above_l(&s.nii_seyfert_liner, x, y) {
        EmissionLineClass::Seyfert
    } else {
        EmissionLineClass::Liner
    })
}

fn two_branch(
    hyperbola: &DemarcationHyperbola,
    line: &DemarcationLine,
    x: f64,
    y: f64,
) -> EmissionLineClass {
    if !above_h(hyperbola, x, y) {
        EmissionLineClass::StarForming
    } else if above_l(line, x, y) {
        EmissionLineClass::Seyfert
    } else {
        EmissionLineClass::Liner
    }
}

/// The class of a point on the [S II] diagram, with the default settings (`sii_class_with`).
///
/// Below `sii_maximum_starburst` is `StarForming`; above `sii_seyfert_liner` is `Seyfert`; else `Liner`. The
/// diagram has no `Composite` class. A class has no standard deviation: see `demarcation_excess_dex_u`.
///
/// # Errors
/// `Error::OutOfRange` for an argument that is not finite.
///
/// ```
/// use ricemath_agn::diagnostics::{sii_class, EmissionLineClass};
/// assert_eq!(sii_class(-1.0, 0.0).unwrap(), EmissionLineClass::StarForming);
/// ```
///
/// # References
///
/// Method: `docs/methods/diagnostics.md#sii_class`.
/// - Kewley et al. 2001, Eq. 6 (read directly).
/// - Kewley et al. 2006, Eq. 10 (scheme) (read directly).
pub fn sii_class(log_sii_ha: f64, log_oiii_hb: f64) -> Result<EmissionLineClass, Error> {
    sii_class_with(&Settings::DEFAULT, log_sii_ha, log_oiii_hb)
}

/// `sii_class` with the curves of `settings`.
///
/// # Errors
/// `Error::OutOfRange` for an argument that is not finite, or a setting that is out of its range.
///
/// ```
/// use ricemath_agn::{diagnostics::sii_class_with, settings::Settings};
/// assert!(sii_class_with(&Settings::DEFAULT, 0.5, 0.5).is_ok());
/// ```
///
/// # References
///
/// Same method and sources as `sii_class`.
pub fn sii_class_with(
    s: &Settings,
    log_sii_ha: f64,
    log_oiii_hb: f64,
) -> Result<EmissionLineClass, Error> {
    finite_args(&[(log_sii_ha, "log_sii_ha"), (log_oiii_hb, "log_oiii_hb")])?;
    curves_valid(s)?;
    Ok(two_branch(
        &s.sii_maximum_starburst,
        &s.sii_seyfert_liner,
        log_sii_ha,
        log_oiii_hb,
    ))
}

/// The class of a point on the [O I] diagram, with the default settings (`oi_class_with`). The rule of
/// `sii_class` with the two `oi_` sets.
///
/// # Errors
/// `Error::OutOfRange` for an argument that is not finite.
///
/// ```
/// use ricemath_agn::diagnostics::{oi_class, EmissionLineClass};
/// assert_eq!(oi_class(-2.0, 0.0).unwrap(), EmissionLineClass::StarForming);
/// ```
///
/// # References
///
/// Method: `docs/methods/diagnostics.md#oi_class`.
/// - Kewley et al. 2001, Eq. 7 (read directly).
/// - Kewley et al. 2006, Eq. 8-11 (read directly).
pub fn oi_class(log_oi_ha: f64, log_oiii_hb: f64) -> Result<EmissionLineClass, Error> {
    oi_class_with(&Settings::DEFAULT, log_oi_ha, log_oiii_hb)
}

/// `oi_class` with the curves of `settings`.
///
/// # Errors
/// `Error::OutOfRange` for an argument that is not finite, or a setting that is out of its range.
///
/// ```
/// use ricemath_agn::{diagnostics::oi_class_with, settings::Settings};
/// assert!(oi_class_with(&Settings::DEFAULT, 0.5, 0.5).is_ok());
/// ```
///
/// # References
///
/// Same method and sources as `oi_class`.
pub fn oi_class_with(
    s: &Settings,
    log_oi_ha: f64,
    log_oiii_hb: f64,
) -> Result<EmissionLineClass, Error> {
    finite_args(&[(log_oi_ha, "log_oi_ha"), (log_oiii_hb, "log_oiii_hb")])?;
    curves_valid(s)?;
    Ok(two_branch(
        &s.oi_maximum_starburst,
        &s.oi_seyfert_liner,
        log_oi_ha,
        log_oiii_hb,
    ))
}

/// The class of a point by the scheme with three diagrams, with the default settings (`combined_class_with`).
///
/// Test in this order: below `nii_star_forming_limit`, `sii_maximum_starburst` and `oi_maximum_starburst` is
/// `StarForming`; above `nii_star_forming_limit` and below `nii_maximum_starburst` is `Composite`; above the
/// three maximum starburst curves and above both `sii_seyfert_liner` and `oi_seyfert_liner` is `Seyfert`; above
/// the three and below both lines is `Liner`; every other point is `Ambiguous`. A class has no standard
/// deviation: see `demarcation_excess_dex_u`.
///
/// # Errors
/// `Error::OutOfRange` for an argument that is not finite.
///
/// ```
/// use ricemath_agn::diagnostics::{combined_class, EmissionLineClass};
/// let c = combined_class(0.5, 0.0, 0.0, 1.5).unwrap();
/// assert_eq!(c, EmissionLineClass::Seyfert);
/// ```
///
/// # References
///
/// Method: `docs/methods/diagnostics.md#combined_class`.
/// - Kewley et al. 2006, Section 3.1, Eq. 1-5 (read directly).
pub fn combined_class(
    log_nii_ha: f64,
    log_sii_ha: f64,
    log_oi_ha: f64,
    log_oiii_hb: f64,
) -> Result<EmissionLineClass, Error> {
    combined_class_with(
        &Settings::DEFAULT,
        log_nii_ha,
        log_sii_ha,
        log_oi_ha,
        log_oiii_hb,
    )
}

/// `combined_class` with the curves of `settings`.
///
/// # Errors
/// `Error::OutOfRange` for an argument that is not finite, or a setting that is out of its range.
///
/// ```
/// use ricemath_agn::{diagnostics::combined_class_with, settings::Settings};
/// assert!(combined_class_with(&Settings::DEFAULT, -1.0, -1.0, -2.0, 0.0).is_ok());
/// ```
///
/// # References
///
/// Same method and sources as `combined_class`.
pub fn combined_class_with(
    s: &Settings,
    log_nii_ha: f64,
    log_sii_ha: f64,
    log_oi_ha: f64,
    log_oiii_hb: f64,
) -> Result<EmissionLineClass, Error> {
    finite_args(&[
        (log_nii_ha, "log_nii_ha"),
        (log_sii_ha, "log_sii_ha"),
        (log_oi_ha, "log_oi_ha"),
        (log_oiii_hb, "log_oiii_hb"),
    ])?;
    curves_valid(s)?;
    let y = log_oiii_hb;
    let above_sf = above_h(&s.nii_star_forming_limit, log_nii_ha, y);
    let above_nii = above_h(&s.nii_maximum_starburst, log_nii_ha, y);
    let above_sii = above_h(&s.sii_maximum_starburst, log_sii_ha, y);
    let above_oi = above_h(&s.oi_maximum_starburst, log_oi_ha, y);
    Ok(if !above_sf && !above_sii && !above_oi {
        EmissionLineClass::StarForming
    } else if above_sf && !above_nii {
        EmissionLineClass::Composite
    } else if above_nii && above_sii && above_oi {
        let sii_line = above_l(&s.sii_seyfert_liner, log_sii_ha, y);
        let oi_line = above_l(&s.oi_seyfert_liner, log_oi_ha, y);
        if sii_line && oi_line {
            EmissionLineClass::Seyfert
        } else if !sii_line && !oi_line {
            EmissionLineClass::Liner
        } else {
            EmissionLineClass::Ambiguous
        }
    } else {
        EmissionLineClass::Ambiguous
    })
}

// ---------------------------------------------------------------- g: the electron density

const LIM_G: [Limit; 1] = [any_finite("ratio")];

fn density_set(s: &Settings, d: DensityDoublet) -> &DoubletDensity {
    match d {
        DensityDoublet::Sii => &s.density_sii,
        DensityDoublet::Oii => &s.density_oii,
    }
}

fn check_g(set: &DoubletDensity, r: f64) -> Result<(), Error> {
    if !set.is_valid() {
        return Err(Error::OutOfRange {
            argument: "settings",
        });
    }
    if r > set.ratio_min.value() && r < set.ratio_max.value() {
        Ok(())
    } else {
        Err(Error::OutOfRange { argument: "ratio" })
    }
}

fn core_g(set: &DoubletDensity, v: &[f64; 1]) -> Core<1> {
    let (a, b, c) = (set.a.value(), set.b.value(), set.c.value());
    let r = v[0];
    let d = a - r;
    let mut sets = [NO_SET; 8];
    sets[0] = (set.a.std_dev(), r * (b - c) / (d * d));
    sets[1] = (set.b.std_dev(), -a / d);
    sets[2] = (set.c.std_dev(), r / d);
    Core {
        value: (c * r - a * b) / d,
        grad: [a * (c - b) / (d * d)],
        sets,
    }
}

fn warn_g(set: &DoubletDensity, v: &[f64; 1], u: &[f64; 1]) -> Option<Warning> {
    let (r, s) = (v[0], u[0]);
    if s > 0.0 && (r - 2.0 * s <= set.ratio_min.value() || r + 2.0 * s >= set.ratio_max.value()) {
        Some(Warning {
            kind: WarningKind::NearLimit,
            input: "ratio",
        })
    } else {
        None
    }
}

/// The electron density in cm^-3 from a doublet ratio, with the default settings (`electron_density_cm3_with`).
///
/// `n = (c ratio - a b) / (a - ratio)` with the set of `density_sii` or `density_oii`. The ratio is linear:
/// 6716/6731 for `Sii`, 3729/3726 for `Oii`. A ratio that is not above `ratio_min` and below `ratio_max` is an
/// error: there the ratio does not measure a density. A larger ratio gives a smaller density. The fit of the
/// default sets is for an electron temperature of 10^4 K; at 7000 K the densities are 15 to 20 per cent lower at a
/// fixed ratio (the text of the paper). The plain call gives no warning: use `electron_density_cm3_u`.
///
/// # Errors
/// `Error::OutOfRange` for a `ratio` that is not finite or is outside `(ratio_min, ratio_max)`.
///
/// ```
/// use ricemath_agn::{diagnostics::electron_density_cm3, settings::DensityDoublet};
/// let n = electron_density_cm3(DensityDoublet::Sii, 1.0).unwrap();
/// assert!(n > 100.0 && n < 1000.0);
/// ```
///
/// # References
///
/// Method: `docs/methods/diagnostics.md#electron_density_cm3`.
/// - Sanders 2016, Eq. 6, Table 1 (read directly).
pub fn electron_density_cm3(doublet: DensityDoublet, ratio: f64) -> Result<f64, Error> {
    electron_density_cm3_with(&Settings::DEFAULT, doublet, ratio)
}

/// `electron_density_cm3` with the sets of `settings`.
///
/// # Errors
/// As `electron_density_cm3`, and a set out of its range.
///
/// ```
/// use ricemath_agn::{diagnostics::electron_density_cm3_with, settings::{DensityDoublet, Settings}};
/// let n = electron_density_cm3_with(&Settings::DEFAULT, DensityDoublet::Oii, 1.0).unwrap();
/// assert!(n > 100.0 && n < 2000.0);
/// ```
///
/// # References
///
/// Same method and sources as `electron_density_cm3`.
pub fn electron_density_cm3_with(
    s: &Settings,
    doublet: DensityDoublet,
    ratio: f64,
) -> Result<f64, Error> {
    check_settings(s)?;
    let set = density_set(s, doublet);
    plain_value(
        &LIM_G,
        &[ratio],
        &|v| check_g(set, v[0]),
        &|v| core_g(set, v),
        "electron_density_cm3",
    )
}

/// `electron_density_cm3` with a standard deviation of the ratio and of the coefficients of the set.
///
/// The standard deviation becomes larger near `ratio_min`. A ratio within 2 standard deviations of `ratio_min` or
/// `ratio_max` gives `near_limit`.
///
/// # Errors
/// As `electron_density_cm3_with`; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_agn::{diagnostics::electron_density_cm3_u, settings::{DensityDoublet, Settings}, Measured};
/// let r = electron_density_cm3_u(&Settings::DEFAULT, DensityDoublet::Sii, Measured::new(1.0, 0.05).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `electron_density_cm3`.
pub fn electron_density_cm3_u(
    s: &Settings,
    doublet: DensityDoublet,
    ratio: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let (v, u) = split([ratio]);
    Ok(electron_density_cm3_propagate(s, doublet, &v, &u, None)?.output)
}

/// The low-level form of `electron_density_cm3`: the value, the standard deviation and the derivative.
///
/// # Errors
/// As `electron_density_cm3_u`; `BadCorrelation` for a bad matrix.
///
/// ```
/// use ricemath_agn::{diagnostics::electron_density_cm3_propagate, settings::{DensityDoublet, Settings}};
/// let p = electron_density_cm3_propagate(&Settings::DEFAULT, DensityDoublet::Sii, &[1.0], &[0.0], None).unwrap();
/// assert!(p.gradient[0] < 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `electron_density_cm3`.
pub fn electron_density_cm3_propagate(
    s: &Settings,
    doublet: DensityDoublet,
    values: &[f64; 1],
    std_devs: &[f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    check_settings(s)?;
    let set = density_set(s, doublet);
    run(
        &LIM_G,
        (values, std_devs),
        correlation,
        &|v| check_g(set, v[0]),
        &|v| core_g(set, v),
        &|v, u, _| warn_g(set, v, u),
        "electron_density_cm3",
    )
}

// ---------------------------------------------------------------- h: the [O III] temperature

const LIM_H: [Limit; 1] = [above0("ratio")];

fn dt_dr(set: &OiiiTemperature, r: f64) -> f64 {
    let d = r - set.b.value();
    -set.a.value() / (d * d) - set.d.value() + 2.0 * set.e.value() * r
}

fn check_h(set: &OiiiTemperature, ratio: f64) -> Result<(), Error> {
    if !set.is_valid() {
        return Err(Error::OutOfRange {
            argument: "settings",
        });
    }
    let r = libm::log10(ratio);
    if r <= set.b.value() || dt_dr(set, r) >= 0.0 || dt_dr(set, r).is_nan() {
        Err(Error::OutOfRange { argument: "ratio" })
    } else {
        Ok(())
    }
}

fn core_h(set: &OiiiTemperature, v: &[f64; 1]) -> Core<1> {
    let (a, b, c, dd, e) = (
        set.a.value(),
        set.b.value(),
        set.c.value(),
        set.d.value(),
        set.e.value(),
    );
    let r = libm::log10(v[0]);
    let d = r - b;
    let mut sets = [NO_SET; 8];
    sets[0] = (set.a.std_dev(), 1.0 / d);
    sets[1] = (set.b.std_dev(), a / (d * d));
    sets[2] = (set.c.std_dev(), 1.0);
    sets[3] = (set.d.std_dev(), -r);
    sets[4] = (set.e.std_dev(), r * r);
    Core {
        value: a / d + c - dd * r + e * r * r,
        grad: [dt_dr(set, r) / (v[0] * core::f64::consts::LN_10)],
        sets,
    }
}

/// The electron temperature in kelvin from the [O III] ratio (4959+5007)/4363, with the default settings
/// (`electron_temperature_oiii_k_with`).
///
/// The ratio is linear. With `r = log10(ratio)` the form is `T = a / (r - b) + c - d r + e r^2` (the set of
/// `temperature_oiii`). A ratio whose log10 is at or below the pole `b` is an error. The form has a minimum at a
/// large ratio and rises again after it; a ratio where the derivative of the form is not negative is an error
/// also, because a larger ratio must mean a lower temperature. The record holds for densities up to a few 10^4
/// cm^-3 and for results of 5000 to 24000 K. The plain call gives no warning: use `electron_temperature_oiii_k_u`.
///
/// # Errors
/// `Error::OutOfRange` for a `ratio` that is not finite, is 0 or less, is at or below the pole, or is where
/// the form does not fall.
///
/// ```
/// let t = ricemath_agn::diagnostics::electron_temperature_oiii_k(100.0).unwrap();
/// assert!(t > 5000.0 && t < 24000.0);
/// ```
///
/// # References
///
/// Method: `docs/methods/diagnostics.md#electron_temperature_oiii_k`.
/// - Proxauf et al. 2014, Eq. 1 (read directly).
pub fn electron_temperature_oiii_k(ratio: f64) -> Result<f64, Error> {
    electron_temperature_oiii_k_with(&Settings::DEFAULT, ratio)
}

/// `electron_temperature_oiii_k` with the set of `settings`.
///
/// # Errors
/// As `electron_temperature_oiii_k`, and a set out of its range.
///
/// ```
/// use ricemath_agn::{diagnostics::electron_temperature_oiii_k_with, settings::Settings};
/// assert!(electron_temperature_oiii_k_with(&Settings::DEFAULT, 100.0).is_ok());
/// ```
///
/// # References
///
/// Same method and sources as `electron_temperature_oiii_k`.
pub fn electron_temperature_oiii_k_with(s: &Settings, ratio: f64) -> Result<f64, Error> {
    check_settings(s)?;
    let set = &s.temperature_oiii;
    plain_value(
        &LIM_H,
        &[ratio],
        &|v| check_h(set, v[0]),
        &|v| core_h(set, v),
        "electron_temperature_oiii_k",
    )
}

/// `electron_temperature_oiii_k` with a standard deviation of the ratio and of the coefficients of the set.
///
/// A result outside the valid range of the set (5000 to 24000 K) gives the warning `outside_calibration`.
///
/// # Errors
/// As `electron_temperature_oiii_k_with`; `BadStdDev` for a bad standard deviation.
///
/// ```
/// use ricemath_agn::{diagnostics::electron_temperature_oiii_k_u, settings::Settings, Measured};
/// let r = electron_temperature_oiii_k_u(&Settings::DEFAULT, Measured::new(100.0, 5.0).unwrap()).unwrap();
/// assert!(r.std_dev > 0.0 && r.warning.is_none());
/// ```
///
/// # References
///
/// Same method and sources as `electron_temperature_oiii_k`.
pub fn electron_temperature_oiii_k_u(
    s: &Settings,
    ratio: Measured<f64>,
) -> Result<Uncertain<f64>, UncertainError> {
    let (v, u) = split([ratio]);
    Ok(electron_temperature_oiii_k_propagate(s, &v, &u, None)?.output)
}

/// The low-level form of `electron_temperature_oiii_k`: the value, the standard deviation and the derivative.
///
/// # Errors
/// As `electron_temperature_oiii_k_u`; `BadCorrelation` for a bad matrix.
///
/// ```
/// use ricemath_agn::{diagnostics::electron_temperature_oiii_k_propagate, settings::Settings};
/// let p = electron_temperature_oiii_k_propagate(&Settings::DEFAULT, &[100.0], &[0.0], None).unwrap();
/// assert!(p.gradient[0] < 0.0);
/// ```
///
/// # References
///
/// Same method and sources as `electron_temperature_oiii_k`.
pub fn electron_temperature_oiii_k_propagate(
    s: &Settings,
    values: &[f64; 1],
    std_devs: &[f64; 1],
    correlation: Option<&[[f64; 1]; 1]>,
) -> Result<Propagated<f64, 1>, UncertainError> {
    check_settings(s)?;
    let set = &s.temperature_oiii;
    run(
        &LIM_H,
        (values, std_devs),
        correlation,
        &|v| check_h(set, v[0]),
        &|v| core_h(set, v),
        &|_, _, t| {
            if t < set.valid_min_temperature_k || t > set.valid_max_temperature_k {
                Some(Warning {
                    kind: WarningKind::OutsideCalibration,
                    input: "ratio",
                })
            } else {
                None
            }
        },
        "electron_temperature_oiii_k",
    )
}

#[rustfmt::skip]
#[path = "generated/diagnostics.rs"]
mod forms;
pub use forms::*;
