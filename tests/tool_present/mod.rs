#![expect(
    unreachable_pub,
    reason = "test code: a failed unwrap, index or panic is a failed test"
)]

/// True when `program` starts. In the gate a missing program is an error, not a skip.
pub fn tool_present(program: &str, version_argument: &str) -> bool {
    let starts = std::process::Command::new(program)
        .arg(version_argument)
        .output()
        .is_ok_and(|o| o.status.success());
    assert!(
        starts || std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "the gate needs {program}"
    );
    if !starts {
        // Written to the process stderr, not through eprintln!, so the test
        // harness capture does not hide the line from a passing run.
        let _ = std::io::Write::write_all(
            &mut std::io::stderr(),
            format!("SKIP: {program} is not installed\n").as_bytes(),
        );
    }
    starts
}
