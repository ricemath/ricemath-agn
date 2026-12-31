//! The worked example of the guide section on ratios: a ratio whose
//! denominator has a 10 % error, so the plus-or-minus error is not sufficient.
#![expect(
    clippy::unwrap_used,
    clippy::print_stdout,
    reason = "test code: a failed unwrap, index or panic is a failed test"
)]

use ricemath_agn::Settings;
use ricemath_agn::eddington::eddington_ratio_propagate;

fn main() {
    let lum = [1.0e45, 1.0e8];
    let sd = [1.0e43, 1.0e7];
    let r = eddington_ratio_propagate(&Settings::DEFAULT, &lum, &sd, None).unwrap();
    println!("ratio: {:.4e}", r.output.value);
    println!("relative error: {:.4}", r.output.std_dev / r.output.value);
    println!("std dev: {:.4e}", r.output.std_dev);
}
