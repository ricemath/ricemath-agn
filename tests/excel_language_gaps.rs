//! Repository coverage of the Office.js budget, batch and settings forms.
use std::path::Path;
use std::process::Command;

#[test]
fn excel_budget_batch_and_settings_gaps_are_closed() {
    // Given the C header, when coverage is checked, then these Office.js forms have no gaps.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").exists() || !root.join("excel").exists() {
        eprintln!("repository tools or excel/ absent; skipping Office.js coverage");
        return;
    }
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            r#"
import runpy
from pathlib import Path
m = runpy.run_path('tools/check_language_functions.py')
root = Path('.')
lost = m['absent'](m['functions'](root), {'excel': m['names'](root, 'excel')})
rows = m['exceptions'](root)
target = {n for x, n in lost if n.endswith(('_budget', '_batch')) or n.startswith('settings_')}
errors = m['check']({('excel', n) for n in target},
    [r for r in rows if r[0] == 'excel' and r[1] in target], set())
assert not errors, '\n'.join(errors)
gaps = m['read_gaps'](root / m['GAPS'])
assert not {n for x, n in gaps if x == 'excel' and
    (n.endswith(('_budget', '_batch')) or n.startswith('settings_'))}
"#,
        ])
        .current_dir(root)
        .output()
        .expect("Python runs the repository coverage checker");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
