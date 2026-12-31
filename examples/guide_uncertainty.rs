//! The example of docs/guide/numbers-with-an-uncertainty.md: plain and uncertain side by side.

use std::io::Write as _;

use ricemath_agn::eddington::{
    eddington_luminosity_erg_s, eddington_luminosity_erg_s_u, eddington_ratio_propagate,
};
use ricemath_agn::{Measured, Settings};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut output = std::io::stdout().lock();
    let plain = eddington_luminosity_erg_s(1.0e8)?;
    writeln!(output, "plain: {plain:.4e} erg/s")?;
    let mass = Measured::new(1.0e8, 1.0e7).map_err(|e| e.to_string())?;
    let unc = eddington_luminosity_erg_s_u(&Settings::DEFAULT, mass)?;
    writeln!(
        output,
        "uncertain: {:.4e} +/- {:.4e} erg/s",
        unc.value, unc.std_dev
    )?;
    let exact = eddington_luminosity_erg_s_u(&Settings::DEFAULT, Measured::exact(1.0e8))?;
    writeln!(
        output,
        "exact input: {:.4e} +/- {:.4e} erg/s",
        exact.value, exact.std_dev
    )?;
    let big_g = Settings::DEFAULT
        .get("constants.gravitational_constant")
        .ok_or("missing gravitational constant")?;
    writeln!(output, "G: {:e} +/- {:e}", big_g.value(), big_g.std_dev())?;
    let light = Settings::DEFAULT
        .get("constants.speed_of_light")
        .ok_or("missing speed of light")?;
    writeln!(output, "c: {:e} +/- {:e}", light.value(), light.std_dev())?;
    let exact_keys = Settings::info().iter().filter(|i| i.exact).count();
    writeln!(output, "exact settings: {}", exact_keys > 0)?;
    let wide = Measured::new(1.0e8, 6.0e7).map_err(|e| e.to_string())?;
    let wide_r = eddington_luminosity_erg_s_u(&Settings::DEFAULT, wide)?;
    writeln!(
        output,
        "wide: {:.3e} +/- {:.3e}, {}",
        wide_r.value,
        wide_r.std_dev,
        wide_r.warning.ok_or("missing near-limit warning")?
    )?;
    let lum = [1.0e45, 1.0e8];
    let sd = [1.0e44, 1.0e7];
    let rho = [[1.0, 0.5], [0.5, 1.0]];
    let corr = eddington_ratio_propagate(&Settings::DEFAULT, &lum, &sd, Some(&rho))?;
    writeln!(
        output,
        "correlated ratio: {:.4} +/- {:.4}",
        corr.output.value, corr.output.std_dev
    )?;
    let indep = eddington_ratio_propagate(&Settings::DEFAULT, &lum, &sd, None)?;
    writeln!(
        output,
        "independent ratio: {:.4} +/- {:.4}",
        indep.output.value, indep.output.std_dev
    )?;
    Ok(())
}
