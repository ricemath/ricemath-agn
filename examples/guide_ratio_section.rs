//! The worked example of the guide section on ratios: a ratio whose
//! denominator has a 10 % error, so the plus-or-minus error is not sufficient.

use std::io::Write as _;

use ricemath_agn::Settings;
use ricemath_agn::eddington::eddington_ratio_propagate;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut output = std::io::stdout().lock();
    let lum = [1.0e45, 1.0e8];
    let sd = [1.0e43, 1.0e7];
    let r = eddington_ratio_propagate(&Settings::DEFAULT, &lum, &sd, None)?;
    writeln!(output, "ratio: {:.4e}", r.output.value)?;
    writeln!(
        output,
        "relative error: {:.4}",
        r.output.std_dev / r.output.value
    )?;
    writeln!(output, "std dev: {:.4e}", r.output.std_dev)?;
    Ok(())
}
