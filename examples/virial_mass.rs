//! A single-epoch mass from H-beta and the Eddington ratio.
#![expect(
    clippy::print_stdout,
    reason = "an example prints its result to the user: the output is its purpose"
)]

use ricemath_agn::eddington::eddington_ratio;
use ricemath_agn::virial::{BroadLine, single_epoch_log_mass_msun};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let log_mass = single_epoch_log_mass_msun(BroadLine::HBeta, 4000.0, 1.0e44)?;
    let mass = 10f64.powf(log_mass);
    let ratio = eddington_ratio(4.0e45, mass)?;
    println!("log10(M/Msun) = {log_mass:.2}, L_bol/L_Edd = {ratio:.3}");
    Ok(())
}
