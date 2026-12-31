//! Reads `ricemath.yml` from the current directory (when it exists) and applies it.
#![expect(
    clippy::print_stdout,
    reason = "an example prints its result to the user: the output is its purpose"
)]

use ricemath_agn::Settings;

fn main() {
    let mut settings = Settings::DEFAULT;
    match std::fs::read_to_string("ricemath.yml") {
        Ok(text) => match settings.apply_yaml(&text) {
            Ok(n) => println!("applied {n} lines"),
            Err(e) => println!("ricemath.yml: {e} (bytes {}..{})", e.start, e.end),
        },
        Err(_) => println!("no ricemath.yml: the defaults stay"),
    }
    println!("fingerprint {:016x}", settings.fingerprint());
}
