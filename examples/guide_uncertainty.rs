//! The example of docs/guide/numbers-with-an-uncertainty.md: plain and uncertain side by side.
#![expect(
    clippy::unwrap_used,
    clippy::print_stdout,
    reason = "test code: a failed unwrap, index or panic is a failed test"
)]

use ricemath_agn::eddington::{
    eddington_luminosity_erg_s, eddington_luminosity_erg_s_u, eddington_ratio_propagate,
};
use ricemath_agn::{Measured, Settings};

fn main() {
    let plain = eddington_luminosity_erg_s(1.0e8).unwrap();
    println!("plain: {plain:.4e} erg/s");
    let mass = Measured::new(1.0e8, 1.0e7).unwrap();
    let unc = eddington_luminosity_erg_s_u(&Settings::DEFAULT, mass).unwrap();
    println!("uncertain: {:.4e} +/- {:.4e} erg/s", unc.value, unc.std_dev);
    let exact = eddington_luminosity_erg_s_u(&Settings::DEFAULT, Measured::exact(1.0e8)).unwrap();
    println!(
        "exact input: {:.4e} +/- {:.4e} erg/s",
        exact.value, exact.std_dev
    );
    let big_g = Settings::DEFAULT
        .get("constants.gravitational_constant")
        .unwrap();
    println!("G: {:e} +/- {:e}", big_g.value(), big_g.std_dev());
    let light = Settings::DEFAULT.get("constants.speed_of_light").unwrap();
    println!("c: {:e} +/- {:e}", light.value(), light.std_dev());
    let exact_keys = Settings::info().iter().filter(|i| i.exact).count();
    println!("exact settings: {}", exact_keys > 0);
    let wide = Measured::new(1.0e8, 6.0e7).unwrap();
    let wide_r = eddington_luminosity_erg_s_u(&Settings::DEFAULT, wide).unwrap();
    println!(
        "wide: {:.3e} +/- {:.3e}, {}",
        wide_r.value,
        wide_r.std_dev,
        wide_r.warning.unwrap()
    );
    let lum = [1.0e45, 1.0e8];
    let sd = [1.0e44, 1.0e7];
    let rho = [[1.0, 0.5], [0.5, 1.0]];
    let corr = eddington_ratio_propagate(&Settings::DEFAULT, &lum, &sd, Some(&rho)).unwrap();
    println!(
        "correlated ratio: {:.4} +/- {:.4}",
        corr.output.value, corr.output.std_dev
    );
    let indep = eddington_ratio_propagate(&Settings::DEFAULT, &lum, &sd, None).unwrap();
    println!(
        "independent ratio: {:.4} +/- {:.4}",
        indep.output.value, indep.output.std_dev
    );
}
