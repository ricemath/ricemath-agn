//! A single-epoch mass from H-beta and the Eddington ratio.
#![expect(
    clippy::unwrap_used,
    clippy::print_stdout,
    reason = "test code: a failed unwrap, index or panic is a failed test"
)]

use ricemath_agn::eddington::eddington_ratio;
use ricemath_agn::virial::{BroadLine, single_epoch_log_mass_msun};

fn main() {
    let log_mass = single_epoch_log_mass_msun(BroadLine::HBeta, 4000.0, 1.0e44).unwrap();
    let mass = 10f64.powf(log_mass);
    let ratio = eddington_ratio(4.0e45, mass).unwrap();
    println!("log10(M/Msun) = {log_mass:.2}, L_bol/L_Edd = {ratio:.3}");
}
