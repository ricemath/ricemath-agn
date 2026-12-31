//! Language parity checker regressions; synthetic API names need no numerical fixtures.
#![cfg(test)]

use std::process::Command;

fn python(script: &str) {
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

const LOAD: &str = "import runpy\nm = runpy.run_path('tools/check_language_functions.py')\n";

#[test]
fn removed_function_names_language_and_function() {
    python(&format!(
        "{LOAD}\nfor language in m['LANGUAGES']:\n    lost = m['absent'](['sample'], {{language: set()}})\n    assert m['check'](lost, [], set()) == [f'{{language}}: sample is absent']\n    assert m['self_test'](['sample'], {{language: {{'sample'}}}}) == []\n    assert m['self_test'](['sample'], {{language: set()}}) == [f'self-test: {{language}}: no function was found']\n"
    ));
}

#[test]
fn completed_gap_fails_until_removed_and_write_never_adds_gaps() {
    python(&format!(
        "{LOAD}\nfrom pathlib import Path\nfrom tempfile import TemporaryDirectory\nwith TemporaryDirectory() as folder:\n    path = Path(folder) / 'gaps.txt'\n    gap = {{('go', 'sample')}}\n    m['write_gaps'](path, gap, [])\n    assert m['read_gaps'](path) == gap\n    assert m['check'](set(), [], gap) == ['go: sample is there: run --write']\n    m['write_gaps'](path, gap | {{('go', 'new_sample')}}, [])\n    assert m['read_gaps'](path) == gap\n    m['write_gaps'](path, set(), [])\n    assert m['check'](set(), [], m['read_gaps'](path)) == []\n"
    ));
}

#[test]
fn exports_detects_both_directions_and_accepts_exact_match() {
    python(&format!(
        "{LOAD}\nfrom pathlib import Path\nfrom tempfile import TemporaryDirectory\nimport subprocess\nwith TemporaryDirectory() as folder:\n    root = Path(folder)\n    headers = root / 'capi' / 'include'\n    headers.mkdir(parents=True)\n    header = headers / 'ricemath_agn.h'\n    source = root / 'sample.c'\n    library = root / 'sample.so'\n    source.write_text('void rm_agn_sample(void) {{}}\\n')\n    subprocess.run(['cc', '-shared', '-fPIC', str(source), '-o', str(library)], check=True)\n    header.write_text('void rm_agn_sample(void);\\n')\n    assert m['exports'](root, str(library)) == []\n    header.write_text('void rm_agn_other(void);\\n')\n    assert m['exports'](root, str(library)) == ['rm_agn_other is in the header and not in the library', 'rm_agn_sample is in the library and not in the header']\n"
    ));
}

#[test]
fn reasons_and_source_filtering_preserve_the_check() {
    python(&format!(
        "{LOAD}\nfrom pathlib import Path\nfrom tempfile import TemporaryDirectory\nlost = {{('go', 'sample_u')}}\nassert m['check'](lost, [('go', '*_u', 'the name is SampleUncertain')], set()) == []\nassert 'this is no reason' in m['check'](lost, [('go', '*_u', 'later')], set())[0]\nassert 'not necessary' in m['check'](set(), [('go', '*_u', 'the name is SampleUncertain')], set())[0]\nwith TemporaryDirectory() as folder:\n    root = Path(folder)\n    go = root / 'go'\n    (go / 'tests').mkdir(parents=True)\n    (go / 'tests' / 'sample.go').write_text('AbsentFunction')\n    (go / 'sample_test.go').write_text('AbsentFunction')\n    (go / 'sample.go').write_text('PresentFunction')\n    have = m['names'](root, 'go')\n    assert 'presentfunction' in have\n    assert 'absentfunction' not in have\n"
    ));
}
