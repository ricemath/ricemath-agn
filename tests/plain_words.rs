//! Checks the plain-language sections and the checker used by the site gate.

use std::path::Path;
use std::process::Command;

#[test]
fn plain_words_checker_and_short_sections() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = Command::new("python3")
        .args(["-I", "tools/check_plain_words.py"])
        .current_dir(root)
        .output()
        .expect("the repository checks need python3");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let page = std::fs::read_to_string(root.join("docs/pages/plain-words/part-1.md"))
        .expect("the first plain-language page must exist");
    let mut count = 0;
    for text in page.lines().filter_map(|line| line.strip_prefix("**In plain words:** ")) {
        count += 1;
        assert!(text.split_whitespace().count() <= 45, "{text}");
        assert!(
            ["Tells ", "Gives ", "Finds ", "Counts ", "Answers "].iter().any(|verb| text.starts_with(verb)),
            "{text}"
        );
        assert!(!text.contains(['`', '=', '^', '_']), "{text}");
    }
    assert!(count >= 48, "each assigned name needs a section");
}
