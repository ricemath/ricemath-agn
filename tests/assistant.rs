//! Assistant catalogue contracts, checked through the Python package.
use std::path::Path;
use std::process::Command;

#[test]
fn assistant_catalogue_and_negative_cases() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").exists() {
        return;
    }
    assert!(root.join("docs/assistant/functions.json").is_file());
    for mode in ["--self-test", ""] {
        let mut command = Command::new("python3");
        command.current_dir(root).env("PYTHONPATH", "python");
        command.args(["tools/check_assistant.py", "pyrmathagn"]);
        if !mode.is_empty() {
            command.arg(mode);
        }
        let output = command.output().expect("Python runs the assistant contract");
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    }
}
