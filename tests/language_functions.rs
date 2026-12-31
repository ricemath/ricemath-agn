//! Language parity checker regressions; synthetic API names need no numerical fixtures.
#![cfg(test)]

use std::path::Path;
use std::process::Command;

fn python(script: &str) {
    python_at(Path::new(env!("CARGO_MANIFEST_DIR")), script);
}

fn python_at(root: &Path, script: &str) -> bool {
    // Cargo packages omit repository tools; do not require Python in that archive.
    if !root.join("tools").exists() {
        eprintln!("tools/ is absent from the crate package; skipping repository check");
        return false;
    }
    assert!(
        root.join("tools/check_language_functions.py").is_file(),
        "the language checker must exist when repository tools are present"
    );
    let load = "import runpy\nm = runpy.run_path('tools/check_language_functions.py')\n";
    let output = Command::new("python3")
        .args(["-I", "-c", &format!("{load}{script}")])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    true
}

#[test]
fn packaged_crate_does_not_start_python_without_tools() {
    // Given a crate without tools/, when these checks run, then Python is not started.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    assert!(!root.join("tools").exists());
    assert!(!python_at(
        &root,
        "raise AssertionError('Python must not run')"
    ));
}

#[test]
fn removed_function_names_language_and_function() {
    // Given a removed function, when checked, then both names appear in the diagnostic.
    python(
        r"
for language in m['LANGUAGES']:
    lost = m['absent'](['sample'], {language: set()})
    assert m['check'](lost, [], set()) == [f'{language}: sample is absent']
    assert m['self_test'](['sample'], {language: {'sample'}}) == []
    assert m['self_test'](['sample'], {language: set()}) == [
        f'self-test: {language}: no function was found']
# A broken check must also make the self-test fail and name the removed function.
m['self_test'].__globals__['check'] = lambda *_: []
assert m['self_test'](['sample'], {'go': {'sample'}}) == [
    'self-test: go: the absent function sample was not found']
",
    );
}

#[test]
fn completed_gap_fails_until_removed_and_write_never_adds_gaps() {
    // Given a completed binding, when checked, then its stale gap fails until --write removes it.
    python(
        r"
from pathlib import Path
from tempfile import TemporaryDirectory
with TemporaryDirectory() as folder:
    root = Path(folder)
    path = root / 'tools' / 'language_gaps'
    path.parent.mkdir()
    gap = {('go', 'sample')}
    m['write_gaps'](path, gap, [])
    assert m['read_gaps'](path) == gap
    assert m['check'](set(), [], gap) == ['go: sample is there: run --write']
    m['write_gaps'](path, gap | {('go', 'new_sample')}, [])
    assert m['read_gaps'](path) == gap
    headers = root / 'capi' / 'include'
    headers.mkdir(parents=True)
    (headers / 'ricemath_agn.h').write_text('void rm_agn_sample(void);\n')
    go = root / 'go'
    go.mkdir()
    (go / 'sample.go').write_text('func Sample() {}\n')
    m['main'].__globals__['ROOT'] = root
    try:
        m['main']()
    except SystemExit as error:
        assert str(error) == 'go: sample is there: run --write'
    else:
        raise AssertionError('the command accepted a stale gap')
    import sys
    sys.argv = ['check_language_functions.py', '--write']
    m['main']()
    assert not (path / 'go.txt').exists()
    sys.argv = ['check_language_functions.py']
    assert m['check'](set(), [], m['read_gaps'](path)) == []
    m['main']()
",
    );
}

#[test]
fn exports_detects_both_directions_and_accepts_exact_match() {
    // Given a compiled library, when compared, then header-only and export-only names fail.
    python(
        r"
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess
with TemporaryDirectory() as folder:
    root = Path(folder)
    headers = root / 'capi' / 'include'
    headers.mkdir(parents=True)
    header = headers / 'ricemath_agn.h'
    source = root / 'sample.c'
    library = root / 'sample.so'
    source.write_text('void rm_agn_sample(void) {}\n')
    subprocess.run(['cc', '-shared', '-fPIC', str(source), '-o', str(library)], check=True)
    header.write_text('void rm_agn_sample(void);\n')
    assert m['exports'](root, str(library)) == []
    header.write_text('void rm_agn_other(void);\n')
    assert m['exports'](root, str(library)) == [
        'rm_agn_other is in the header and not in the library',
        'rm_agn_sample is in the library and not in the header']
",
    );
}

#[test]
fn reasons_and_source_filtering_preserve_the_check() {
    // Given exceptions and test-only names, when checked, then only justified source coverage counts.
    python(
        r"
from pathlib import Path
from tempfile import TemporaryDirectory
lost = {('go', 'sample_u')}
assert m['check'](lost, [('go', '*_u', 'the name is SampleUncertain')], set()) == []
assert 'this is no reason' in m['check'](lost, [('go', '*_u', 'later')], set())[0]
assert 'not necessary' in m['check'](set(), [('go', '*_u', 'the name is SampleUncertain')], set())[0]
with TemporaryDirectory() as folder:
    root = Path(folder)
    go = root / 'go'
    (go / 'tests').mkdir(parents=True)
    (go / 'tests' / 'sample.go').write_text('AbsentFunction')
    (go / 'sample_test.go').write_text('AbsentFunction')
    (go / 'sample.go').write_text('PresentFunction')
    have = m['names'](root, 'go')
    assert 'presentfunction' in have
    assert 'absentfunction' not in have
",
    );
}
