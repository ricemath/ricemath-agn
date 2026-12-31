//! Shared lint selection and failure behavior without installed language linters.
#![cfg(unix)]

use std::fs;
use std::io::Write;

type TestResult<T = ()> = Result<T, Box<dyn core::error::Error>>;
static NEXT: AtomicUsize = AtomicUsize::new(0);
use core::sync::atomic::{AtomicUsize, Ordering};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Sandbox(PathBuf);

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn sandbox() -> TestResult<Option<Sandbox>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        std::io::stderr().write_all(
            b"tools/ is absent from the crate package; skipping repository lint check\n",
        )?;
        return Ok(None);
    }
    let path = std::env::temp_dir().join(format!(
        "agn-lint-test-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(path.join("tools"))?;
    fs::copy(root.join("tools/lint.sh"), path.join("tools/lint.sh"))?;
    for folder in ["wasm", "capi", "bin", "home"] {
        fs::create_dir(path.join(folder))?;
    }
    fs::write(path.join("wasm/old.js"), "// syntax input\n")?;
    fs::write(path.join("capi/old.c"), "/* syntax input */\n")?;
    for tool in [
        "git", "dirname", "mktemp", "sort", "cut", "grep", "cat", "touch", "rm",
    ] {
        symlink(format!("/usr/bin/{tool}"), path.join("bin").join(tool))?;
    }
    fs::write(
        path.join("bin/node"),
        "#!/bin/sh\necho fake-node\nexit \"${FAKE_LINT_STATUS:-0}\"\n",
    )?;
    fs::set_permissions(path.join("bin/node"), fs::Permissions::from_mode(0o755))?;
    let sandbox = Sandbox(path);
    for args in [
        vec!["init", "-q"],
        vec!["add", "."],
        vec![
            "-c",
            "user.name=Lint Test",
            "-c",
            "user.email=lint@example.invalid",
            "commit",
            "-qm",
            "initial",
        ],
        vec!["update-ref", "refs/remotes/origin/main", "HEAD"],
    ] {
        let out = Command::new("/usr/bin/git")
            .args(args)
            .current_dir(&sandbox.0)
            .env("HOME", sandbox.0.join("home"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()?;
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    Ok(Some(sandbox))
}

fn run(sandbox: &Sandbox, args: &[&str], status: &str) -> TestResult<Output> {
    Ok(Command::new("/bin/sh")
        .arg("tools/lint.sh")
        .args(args)
        .current_dir(&sandbox.0)
        .env("PATH", sandbox.0.join("bin"))
        .env("HOME", sandbox.0.join("home"))
        .env("FAKE_LINT_STATUS", status)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()?)
}

#[test]
fn clean_branch_names_no_language() -> TestResult {
    let Some(sandbox) = sandbox()? else {
        return Ok(());
    };
    let out = run(&sandbox, &[], "0")?;
    assert!(out.status.success(), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    Ok(())
}

#[test]
fn untracked_file_selects_only_its_language() -> TestResult {
    let Some(sandbox) = sandbox()? else {
        return Ok(());
    };
    fs::write(sandbox.0.join("wasm/new.js"), "// untracked\n")?;
    let out = run(&sandbox, &[], "0")?;
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("lint: wasm is done"), "{text}");
    assert!(!text.contains("capi"), "{text}");
    Ok(())
}

#[test]
fn finding_exits_one_and_names_language() -> TestResult {
    let Some(sandbox) = sandbox()? else {
        return Ok(());
    };
    let out = run(&sandbox, &["wasm"], "1")?;
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("fake-node"), "{text}");
    assert!(text.contains("lint: wasm has findings"), "{text}");
    Ok(())
}

#[test]
fn missing_required_tool_fails() -> TestResult {
    let Some(sandbox) = sandbox()? else {
        return Ok(());
    };
    fs::remove_file(sandbox.0.join("bin/node"))?;
    let out = run(&sandbox, &["wasm"], "0")?;
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("lint: wasm has findings"));
    Ok(())
}
