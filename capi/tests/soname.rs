//! The shared library of the C interface has the SONAME of its short name, and a program that is linked with
//! the full path of the file needs only that short name (the NEEDED list has no folder of the build machine).
#![cfg(target_os = "linux")]
#![expect(
    clippy::unwrap_used,
    reason = "test code: a failed unwrap or expect is a failed test"
)]

use std::fs;
use std::path::PathBuf;
use std::process::Command;

const SHORT: &str = "libricemath_agn_capi.so";

/// Search Cargo's configured target directory, its target-triple subdirectory, and release output.
fn shared_library() -> Option<PathBuf> {
    let target_dir =
        std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| PathBuf::from("target"), PathBuf::from);
    let target = option_env!("TARGET");
    let mut candidates = Vec::new();
    for root in [target_dir, PathBuf::from("target")] {
        candidates.push(root.join(SHORT));
        if let Some(triple) = target {
            candidates.push(root.join(triple).join(SHORT));
        }
        candidates.push(root.join("release").join(SHORT));
        if let Some(triple) = target {
            candidates.push(root.join(triple).join("release").join(SHORT));
        }
    }
    let exe = std::env::current_exe().unwrap();
    if let Some(package_build) = exe.ancestors().nth(3) {
        if let Ok(entries) = fs::read_dir(package_build) {
            candidates.extend(
                entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.path().join("out").join(SHORT)),
            );
        }
    }
    candidates.into_iter().find(|path| path.is_file())
}

fn library_or_skip() -> Option<PathBuf> {
    let library = shared_library();
    let target_is_emulated = cfg!(target_arch = "x86") != (std::env::consts::ARCH == "x86")
        || cfg!(target_arch = "x86_64") != (std::env::consts::ARCH == "x86_64")
        || cfg!(target_arch = "arm") != (std::env::consts::ARCH == "arm")
        || cfg!(target_arch = "aarch64") != (std::env::consts::ARCH == "aarch64")
        || cfg!(target_arch = "powerpc64") != (std::env::consts::ARCH == "powerpc64")
        || cfg!(target_arch = "s390x") != (std::env::consts::ARCH == "s390x")
        || cfg!(target_arch = "riscv64") != (std::env::consts::ARCH == "riscv64")
        || cfg!(target_os = "linux") != (std::env::consts::OS == "linux")
        || cfg!(target_os = "macos") != (std::env::consts::OS == "macos")
        || cfg!(target_os = "windows") != (std::env::consts::OS == "windows");
    if library.is_none() && (cfg!(target_env = "musl") || target_is_emulated) {
        use std::io::Write;
        let mut stderr = std::io::stderr().lock();
        let _ = writeln!(
            stderr,
            "shared C library is unavailable on this musl or emulated target; SONAME check skipped"
        );
        return None;
    }
    assert!(library.is_some(), "the shared library was not built");
    library
}

/// The output of `readelf -d` for a file.
fn dynamic_section(path: &std::path::Path) -> String {
    let output = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "readelf failed on {}",
        path.display()
    );
    String::from_utf8(output.stdout).unwrap()
}

/// The names in the NEEDED entries of a dynamic section.
fn needed(section: &str) -> Vec<String> {
    section
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter_map(|line| line.split("Shared library: [").nth(1))
        .filter_map(|rest| rest.split(']').next())
        .map(str::to_owned)
        .collect()
}

// Scenario: the shared library has its short name as SONAME
#[test]
fn shared_library_has_short_soname() {
    let Some(library) = library_or_skip() else {
        return;
    };
    let section = dynamic_section(&library);
    let soname = section
        .lines()
        .filter(|line| line.contains("(SONAME)"))
        .filter_map(|line| line.split("Library soname: [").nth(1))
        .find_map(|rest| rest.split(']').next());
    assert_eq!(soname, Some(SHORT));
}

// Scenario: a program linked with the full path of the library needs only the short name
#[test]
fn program_linked_by_full_path_needs_short_name() {
    let Some(library) = library_or_skip() else {
        return;
    };
    let folder = std::env::temp_dir().join(format!("rm-soname-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let source = folder.join("main.c");
    fs::write(&source, "int main(void) { return 0; }\n").unwrap();
    let program = folder.join("linked");
    let status = Command::new("cc")
        .arg("-o")
        .arg(&program)
        .arg(&source)
        .arg("-Wl,--no-as-needed")
        .arg(&library)
        .arg("-lm")
        .status()
        .unwrap();
    assert!(status.success(), "cc failed");
    let section = dynamic_section(&program);
    let names = needed(&section);
    fs::remove_dir_all(&folder).ok();
    assert!(names.iter().any(|name| name == SHORT), "NEEDED: {names:?}");
    assert!(
        names.iter().all(|name| !name.contains('/')),
        "a NEEDED entry has a folder: {names:?}"
    );
}
