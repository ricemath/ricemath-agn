//! Task guides contain runnable examples and reject changed results.

use std::path::Path;
use std::process::Command;

#[test]
fn guides_have_complete_examples_and_an_index() {
    // Given the guide index, when followed, then at least four task guides have examples.
    let manifest = std::env::var_os("CARGO_MANIFEST_DIR").unwrap();
    let root = Path::new(&manifest);
    if !root.join("docs/guide").is_dir() {
        eprintln!("Guide folder is absent from the unpacked crate; skipping repository check");
        return;
    }
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    assert!(index.contains("## Which function do I need?"));
    assert!(index.contains("numbers-with-an-uncertainty.md"));
    let guides: Vec<_> = std::fs::read_dir(root.join("docs/guide"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            std::fs::read_to_string(path)
                .unwrap()
                .contains("<!-- checked-example -->")
        })
        .collect();
    assert!((4..=8).contains(&guides.len()));
    for path in guides {
        let name = path.file_name().unwrap().to_str().unwrap();
        assert!(
            index.contains(&format!("]({name})")),
            "{name}: missing link"
        );
        let page = std::fs::read_to_string(&path).unwrap();
        for required in [
            "```rust\n",
            "fn main()",
            "```python\n",
            "```text\n",
            "| Input | Unit | Range | Outside the range |",
            "## Errors",
            "## Pitfalls",
        ] {
            assert!(page.contains(required), "{name}: missing {required}");
        }
        assert!(page.lines().count() <= 70, "{name}: too long");
    }
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    let install = readme.find("## Install").unwrap();
    let link = readme.find("](docs/guide/index.md)").unwrap();
    assert!(link > install);
}

#[test]
fn examples_run_and_wrong_results_fail() {
    // Given a wrong guide result, when the example check runs, then it rejects the result.
    let manifest = std::env::var_os("CARGO_MANIFEST_DIR").unwrap();
    let root = Path::new(&manifest);
    if !root.join("tools").is_dir() {
        eprintln!("Tools folder is absent from the unpacked crate; skipping repository check");
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/document_examples.py", "--self-test"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("wrong results rejected"));
}
