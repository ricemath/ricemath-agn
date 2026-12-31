//! Repository checks for source archives and runnable daily-work examples.

use core::error::Error;
use std::{fs, path::PathBuf, process::Command};

#[test]
fn source_pdfs_are_absent_and_retired_sources_keep_their_records() -> Result<(), Box<dyn Error>> {
    // Given source records, when the checkout is read, then PDFs are absent and hashes remain.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut folders = vec![root.join("docs/sources")];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder)? {
            let path = entry?.path();
            if path.is_dir() {
                folders.push(path);
            } else {
                assert!(
                    !path
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf")),
                    "source PDFs must stay outside the repository: {}",
                    path.display()
                );
            }
        }
    }
    let register = fs::read_to_string(root.join("PROVENANCE.d/library-rules.md"))?;
    let earlier = fs::read_to_string(root.join("PROVENANCE.d/_frame.md"))?;
    for id in ["2305.01014", "2409.03787"] {
        let record = register
            .lines()
            .find(|line| line.contains(&format!("https://arxiv.org/pdf/{id}")));
        assert!(
            record.is_some(),
            "retired source needs a register row: {id}"
        );
        if let Some(record) = record {
            assert!(
                record.split('|').map(str::trim).any(|field| {
                    field.len() == 64 && field.bytes().all(|byte| byte.is_ascii_hexdigit())
                }),
                "retired source needs its SHA-256: {id}"
            );
            assert!(record.contains("not in this repository"));
            let original = earlier
                .lines()
                .find(|line| line.contains(&format!("https://arxiv.org/pdf/{id}")));
            assert!(
                original.is_some(),
                "earlier source record must remain: {id}"
            );
            if let Some(original) = original {
                for hash in record
                    .split('|')
                    .map(str::trim)
                    .filter(|field| field.len() == 64)
                {
                    assert!(original.contains(hash), "source hash changed: {id}");
                }
            }
        }
    }
    Ok(())
}

#[test]
fn daily_work_examples_run_and_match_the_page() -> Result<(), Box<dyn Error>> {
    // Given the daily-work page, when its three programs run, then their output matches.
    let root = env!("CARGO_MANIFEST_DIR");
    let mut check = Command::new("python3");
    check.args(["-I", "tools/oracle/daily_examples.py", "--check"]);
    for name in ["virial_mass", "host_scaling", "guide_ratio_section"] {
        let run = Command::new("nice")
            .args([
                "-n",
                "10",
                "cargo",
                "run",
                "--quiet",
                "--offline",
                "--locked",
                "-j",
                "2",
                "--example",
                name,
            ])
            .current_dir(root)
            .output()?;
        assert!(
            run.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        check.arg(String::from_utf8(run.stdout)?);
    }
    let run = check.current_dir(root).output()?;
    assert!(
        run.status.success(),
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    Ok(())
}
