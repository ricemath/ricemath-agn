//! Reads `ricemath.yml` from the current directory (when it exists) and applies it.

use std::io::Write as _;

use ricemath_agn::Settings;

fn main() -> std::io::Result<()> {
    let mut output = std::io::stdout().lock();
    let mut settings = Settings::DEFAULT;
    match std::fs::read_to_string("ricemath.yml") {
        Ok(text) => match settings.apply_yaml(&text) {
            Ok(n) => writeln!(output, "applied {n} lines")?,
            Err(e) => writeln!(output, "ricemath.yml: {e} (bytes {}..{})", e.start, e.end)?,
        },
        Err(_) => writeln!(output, "no ricemath.yml: the defaults stay")?,
    }
    writeln!(output, "fingerprint {:016x}", settings.fingerprint())?;
    Ok(())
}
