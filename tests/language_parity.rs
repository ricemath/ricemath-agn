//! Independent language gap files and merge regressions; API names are synthetic.
use std::process::Command;

#[test]
fn language_gap_files_are_independent_and_strict() {
    // Given two languages, when a binding is finished, then only its gap file changes.
    run_python(
        r"
from pathlib import Path
from tempfile import TemporaryDirectory
with TemporaryDirectory() as folder:
    path = Path(folder) / 'tools' / 'language_gaps'
    gap = {('go', 'sample'), ('java', 'sample'), ('go', 'remaining')}
    m['write_gaps'](path, gap, [])
    assert m['read_gaps'](path) == gap
    assert sorted(p.name for p in path.iterdir()) == ['go.txt', 'java.txt']
    assert (path / 'go.txt').read_text().splitlines() == [
        '# Functions of the C header that this language does not have yet. Write them; add no line.',
        'remaining', 'sample']
    other = path / 'java.txt'
    other.write_bytes(other.read_bytes() + b'# keep these bytes\n')
    before = other.read_bytes(), other.stat().st_mtime_ns
    lost = gap - {('go', 'sample')}
    assert m['check'](lost, [], gap) == ['go: sample is there: run --write']
    m['write_gaps'](path, lost | {('go', 'new_sample'), ('ada', 'sample')}, [])
    assert m['read_gaps'](path) == lost
    assert (other.read_bytes(), other.stat().st_mtime_ns) == before
    m['write_gaps'](path, {('java', 'sample')}, [])
    assert not (path / 'go.txt').exists()
    m['write_gaps'](path, gap, [])
    assert not (path / 'go.txt').exists(), 'a completed language must stay complete'
    for name in ['unknown.txt', 'go.md', 'go']:
        bad = path / name
        bad.write_text('sample\n')
        for operation in [lambda: m['read_gaps'](path), lambda: m['write_gaps'](path, gap, [])]:
            try:
                operation()
            except SystemExit as error:
                assert name in str(error)
            else:
                raise AssertionError('invalid gap filename accepted')
        bad.unlink()
    old = path.with_suffix('.txt')
    old.write_text('sample: go\n')
    for operation in [lambda: m['read_gaps'](path), lambda: m['write_gaps'](path, gap, [])]:
        try:
            operation()
        except SystemExit as error:
            assert 'language_gaps.txt' in str(error)
            assert 'git rm tools/language_gaps.txt' in str(error)
            assert 'python3 -I tools/check_language_functions.py --write' in str(error)
        else:
            raise AssertionError('legacy gap file accepted')
",
    );
}

#[test]
fn different_languages_finishing_same_function_merge_cleanly() {
    // Given two independent completions, when Git merges them, then both gap removals survive.
    run_python(
        r"
from pathlib import Path
from tempfile import TemporaryDirectory
import shutil
import subprocess
if shutil.which('git') is None:
    print('git absent; skipping merge regression')
else:
    with TemporaryDirectory() as folder:
        root = Path(folder)
        def git(*args):
            return subprocess.run(['git', '-c', 'user.name=Gap Test',
                '-c', 'user.email=gap@example.invalid', '-c', 'commit.gpgsign=false',
                '-c', 'core.hooksPath=/dev/null', *args], cwd=root,
                check=True, capture_output=True, text=True).stdout.strip()
        git('init', '-b', 'initial')
        path = root / 'tools' / 'language_gaps'
        gap = {(language, name) for language in ['go', 'java'] for name in ['sample', 'remaining']}
        m['write_gaps'](path, gap, [])
        git('add', '.')
        git('commit', '-m', 'Initial gaps')
        base = git('rev-parse', 'HEAD')
        git('checkout', '-b', 'first')
        m['write_gaps'](path, gap - {('go', 'sample')}, [])
        git('add', '.')
        git('commit', '-m', 'Complete Go binding')
        git('checkout', '-b', 'second', base)
        m['write_gaps'](path, gap - {('java', 'sample')}, [])
        git('add', '.')
        git('commit', '-m', 'Complete Java binding')
        git('merge', '--no-edit', 'first')
        assert m['read_gaps'](path) == gap - {('go', 'sample'), ('java', 'sample')}
        assert git('status', '--porcelain') == ''
",
    );
}

fn run_python(script: &str) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").exists() {
        eprintln!("tools/ absent; skipping repository regression");
        return;
    }
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            &format!(
                "import runpy\nm = runpy.run_path('tools/check_language_functions.py')\n{script}"
            ),
        ])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
