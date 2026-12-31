//! The worked example of the guide section on ratios: a ratio whose
//! denominator has a 10 % error, so the plus-or-minus error is not sufficient.
#![expect(
    clippy::print_stdout,
    reason = "an example prints its result to the user: the output is its purpose"
)]

use ricemath_agn::Settings;
use ricemath_agn::eddington::eddington_ratio_propagate;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let lum = [1.0e45, 1.0e8];
    let sd = [1.0e43, 1.0e7];
    let r = eddington_ratio_propagate(&Settings::DEFAULT, &lum, &sd, None)?;
    println!("ratio: {:.4e}", r.output.value);
    println!("relative error: {:.4}", r.output.std_dev / r.output.value);
    println!("std dev: {:.4e}", r.output.std_dev);
    Ok(())
}
