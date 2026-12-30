//! The shared library of the C interface has the SONAME of its short name, and a program that is linked with
//! the full path of the file needs only that short name (the NEEDED list has no folder of the build machine).
#![cfg(target_os = "linux")]
#![expect(
    clippy::unwrap_used,
    clippy::panic,
    reason = "test code: a failed unwrap or expect is a failed test"
)]

use std::fs;
use std::path::PathBuf;
use std::process::Command;

const SHORT: &str = "libricemath_agn_capi.so";

/// The cdylib is built in `target/<profile>/build/ricemath-agn-capi-<hash>/out/`, and the test binary runs in
/// `target/<profile>/build/ricemath-agn-capi/<hash>/out/`. The newest copy of the library in a sibling folder is used.
fn shared_library() -> PathBuf {
    let exe = std::env::current_exe().unwrap();
    let package_build = exe.ancestors().nth(3).unwrap().to_path_buf();
    let newest = fs::read_dir(&package_build)
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path().join("out").join(SHORT))
        .filter(|path| path.is_file())
        .max_by_key(|path| fs::metadata(path).and_then(|m| m.modified()).ok());
    newest.unwrap_or_else(|| {
        panic!(
            "the shared library is not built under {}",
            package_build.display()
        )
    })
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
    let section = dynamic_section(&shared_library());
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
    let library = shared_library();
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
