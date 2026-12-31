//! A black hole mass from the velocity dispersion and the size of its sphere of influence.
#![expect(
    clippy::print_stdout,
    reason = "an example prints its result to the user: the output is its purpose"
)]

use ricemath_agn::scaling::{
    log_mass_msun_from_velocity_dispersion_budget, sphere_of_influence_angle_arcsec,
};
use ricemath_agn::uncertain::linear_from_log10;
use ricemath_agn::{Measured, Settings};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let sigma = Measured::new(200.0, 10.0).map_err(|e| e.to_string())?;
    let b = log_mass_msun_from_velocity_dispersion_budget(&Settings::DEFAULT, sigma)?;
    let (mass, _, _) =
        linear_from_log10(Measured::new(b.value, b.total).map_err(|e| e.to_string())?);
    let angle = sphere_of_influence_angle_arcsec(mass, 200.0, 16.5)?;
    println!(
        "log10(M/Msun) = {:.2} +- {:.2}; sphere of influence {angle:.3} arcsec",
        b.value, b.total
    );
    Ok(())
}
