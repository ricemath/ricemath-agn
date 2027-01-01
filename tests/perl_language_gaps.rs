//! The shared coverage table preserves the Perl package's documented FFI limits.
use std::{fs, path::Path};

#[test]
fn perl_budget_and_batch_reasons_close_only_documented_gaps() {
    // Given Perl's documented ABI limits, when coverage is recorded, then every
    // budget and batch omission has the same reason and no remaining gap.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("perl").is_dir() {
        eprintln!("perl/ is absent from the crate package; skipping repository check");
        return;
    }
    let readme = fs::read_to_string(root.join("perl/README.md")).unwrap();
    let table = fs::read_to_string(root.join("docs/language-coverage.md")).unwrap();
    let gaps = match fs::read_to_string(root.join("tools/language_gaps/perl.txt")) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => panic!("cannot read Perl gaps: {error}"),
    };
    let mut count = 0;
    for line in readme.lines() {
        let Some((name, reason)) = line.strip_prefix("- `").and_then(|s| s.split_once("`: "))
        else {
            continue;
        };
        if !name.ends_with("_budget") && !name.ends_with("_batch") {
            continue;
        }
        let row = format!("| perl | {name} | {reason} |");
        assert!(
            table.lines().any(|line| line == row),
            "no shared reason for {name}"
        );
        assert!(
            !gaps.lines().any(|line| line == name),
            "stale gap for {name}"
        );
        count += 1;
    }
    assert_eq!(count, 24, "all requested Perl budget and batch omissions");
}
