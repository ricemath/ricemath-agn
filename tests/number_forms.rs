//! Number-form metadata and generated-code boundaries.
use std::{fs, path::Path, process::Command};

#[test]
fn assigned_number_form_lists_are_complete_and_generated_files_are_current() {
    // Given the assigned lists, when checked, then every form has an example or a reason.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() || !root.join("docs/number-forms").is_dir() {
        eprintln!("number-form repository checks skipped: tools/ or docs/number-forms/ absent");
        return;
    }
    for module in [
        "bolometric",
        "diagnostics",
        "eddington",
        "exact",
        "lf",
        "outflow",
        "radio",
        "scaling",
        "settings",
        "uncertain",
    ] {
        let text =
            fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv"))).unwrap();
        for line in text.lines().skip(1).filter(|line| !line.starts_with('#')) {
            let cells: Vec<_> = line.split('\t').collect();
            assert_eq!(cells.len(), 9, "{module}: {line}");
            assert!(!cells.contains(&"?"), "{module}: {line}");
            if cells[2] != "-" || cells[4] != "-" {
                assert!(!cells[7].is_empty(), "{module}: missing example: {line}");
            }
            if cells[2..6].contains(&"-") {
                assert!(!cells[8].is_empty(), "{module}: missing reason: {line}");
            }
        }
    }
    let output = Command::new("python3")
        .args(["-I", "tools/gen_number_forms.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
