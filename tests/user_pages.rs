//! The page check of `tools/check_pages.py`: it passes for the repository and fails for a page with no footer.

use std::path::Path;
use std::process::Command;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn check_passes_for_the_repository() {
    let out = Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .current_dir(root())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("user pages: ok"));
}

#[test]
fn check_fails_for_a_page_without_the_footer() {
    let code = "src = open('tools/check_pages.py').read().rsplit('\\nmain()', 1)[0]\n\
                ns = {'__file__': 'tools/check_pages.py'}\n\
                exec(src, ns)\n\
                page = open('README.md').read().split('\\n---\\n**[justanyone')[0]\n\
                print('\\n'.join(ns['faults']('README.md', page)))";
    let out = Command::new("python3")
        .args(["-I", "-c", code])
        .current_dir(root())
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        text.contains("README.md: missing: justanyone.com"),
        "{text}"
    );
    assert!(
        text.contains("README.md: missing: <!-- user-page -->"),
        "{text}"
    );
}

#[test]
fn language_pages_keep_build_details_in_technical_notes() {
    for name in [
        "cobol/README.md",
        "csharp/README.md",
        "docs/c-api.md",
        "python/README.md",
    ] {
        // Given a language page, when read, then build details follow user instructions.
        let text = std::fs::read_to_string(root().join(name)).unwrap();
        let (body, footer) = text.split_once("\n---\n").expect("page footer");
        let (user, notes) = body
            .split_once("\n## Technical notes\n")
            .expect("technical notes section");
        assert!(!notes.contains("\n## "), "{name}: section after notes");
        let mut fenced = false;
        for line in user.lines() {
            if line.starts_with("```") {
                fenced = !fenced;
            } else if !fenced {
                let lower = line.to_ascii_lowercase();
                for word in [
                    "the gate",
                    "gate.sh",
                    "gate green",
                    "owner step",
                    "owner check",
                    "the owner",
                    "owner decision",
                    "later task",
                    "later row",
                    "(d54)",
                    "(d55)",
                ] {
                    assert!(!lower.contains(word), "{name}: {line}");
                }
            }
        }
        for line in body.lines().filter(|line| line.starts_with('#')) {
            assert!(!line.contains("(owner steps)"), "{name}: {line}");
            assert!(
                ![
                    "## Status",
                    "## Lint and tests",
                    "## Lint",
                    "## Tests",
                    "## Test"
                ]
                .contains(&line),
                "{name}: {line}"
            );
        }
        let copyright = footer.find("Copyright (c)").expect("copyright notice");
        let after = footer[copyright..].split_once('\n').unwrap().1.trim();
        assert!(
            after.is_empty() || (after.starts_with("<!--") && after.ends_with("-->")),
            "{name}: content after footer"
        );
    }
}
