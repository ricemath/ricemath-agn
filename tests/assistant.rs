//! Assistant checker regressions that run before the C library is built.
use std::path::Path;
use std::process::Command;

fn python(script: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").exists() {
        return;
    }
    let load = "import runpy, json\nfrom pathlib import Path\nm = runpy.run_path('tools/check_assistant.py')\n";
    let output = Command::new("python3")
        .args(["-I", "-c", &format!("{load}{script}")])
        .current_dir(root)
        .output()
        .expect("Python runs the assistant contract");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn missing_public_function_is_named() {
    // Given a public function without an entry, checking names the missing function.
    python(
        r"
data = {'groups': [], 'functions': []}
assert 'example_function: no entry' in m['check'](data, [], {'example_function': lambda: None})
",
    );
}

#[test]
fn each_question_finds_its_function_in_first_three() {
    // Given the catalogue questions, searching finds each target in the first three.
    python(
        r"
data = json.loads(Path(m['DATA']).read_text())
questions = [line.split('\t') for line in Path(m['QUESTIONS']).read_text().splitlines()]
assert len(questions) in m['QUESTION_COUNT']
for question, name in questions:
    assert name not in question
    assert name in m['search'](data['functions'], question)[:m['FIRST']], question
assert {e['group'] for e in data['functions']} == {g['id'] for g in data['groups']}
assert {e['group'] for e in data['functions'] if e['function'] in {q[1] for q in questions}} == {g['id'] for g in data['groups']}
",
    );
}

#[test]
fn changed_example_result_is_rejected() {
    // Given a stored result that differs from the call, checking names that example.
    python(
        r"
def example_function():
    return 'actual'
entry = {'function': 'example_function', 'summary': 'Sample value', 'other_names': ['sample', 'value'],
         'group': 'example', 'whole_task': True, 'inputs': [],
         'outputs': [{'name': 'value', 'unit': '1', 'meaning': 'Sample'}], 'forms': [],
         'example': {'arguments': {}, 'result': 'changed'}, 'source': 'definition'}
assert m['check_entry'](entry, {'example_function': example_function}, {'example'}) == [
    'example_function: the example gives actual']
assert not m['same']({'x': ['actual']}, {'x': ['changed']})
",
    );
}
