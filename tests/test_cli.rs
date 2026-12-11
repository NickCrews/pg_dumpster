use std::process::{Command, Output};

use pg_dumpster::test_utils::case::get_test_case_by_name;

/// Runs the CLI with stdout connected to a pipe whose read end is already
/// closed, so the first write fails with EPIPE (as with `pg_dumpster ... | head`).
fn run_with_closed_stdout(args: &[&str]) -> Output {
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    Command::new(env!("CARGO_BIN_EXE_pg_dumpster"))
        .args(args)
        .stdout(writer)
        .output()
        .unwrap()
}

fn assert_quiet_success(output: &Output) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "exit status {}; stderr: {stderr}",
        output.status
    );
    assert!(!stderr.contains("Error"), "stderr: {stderr}");
}

#[test]
fn toc_exits_quietly_when_stdout_is_closed() {
    let dump = get_test_case_by_name("escaping").src_dump();
    assert_quiet_success(&run_with_closed_stdout(&["toc", dump.to_str().unwrap()]));
}

#[test]
fn table_ls_exits_quietly_when_stdout_is_closed() {
    let dump = get_test_case_by_name("escaping").src_dump();
    assert_quiet_success(&run_with_closed_stdout(&[
        "table",
        "ls",
        dump.to_str().unwrap(),
    ]));
}

#[test]
fn table_read_exits_quietly_when_stdout_is_closed() {
    let dump = get_test_case_by_name("escaping").src_dump();
    assert_quiet_success(&run_with_closed_stdout(&[
        "table",
        "read",
        dump.to_str().unwrap(),
        "escaping.values",
    ]));
}

#[test]
fn missing_dump_fails_with_error_message() {
    let output = Command::new(env!("CARGO_BIN_EXE_pg_dumpster"))
        .args(["toc", "does-not-exist.dump"])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(stderr.starts_with("Error: "), "stderr: {stderr}");
}
