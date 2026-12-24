//! The command line reports commits it leaves out, and lists them on request.

use std::process::Command;

mod common;
use common::generate;

const HISTORY: [&str; 3] = [
    "feat: add a thing",
    "wip: tidy whitespace",
    "A plain commit",
];

#[test]
fn commits_left_out_are_reported_at_the_default_verbosity() {
    let out = generate(&common::repo_with_messages(&HISTORY), &[]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);

    assert!(out.status.success(), "stderr: {stderr}");
    assert!(!stdout.contains("tidy whitespace"), "stdout: {stdout}");
    assert!(
        stderr.contains("2 commit(s) left out")
            && stderr.contains("--include-unrecognised-commits"),
        "stderr: {stderr}"
    );
}

#[test]
fn the_flag_lists_them_and_nothing_is_reported() {
    let out = generate(
        &common::repo_with_messages(&HISTORY),
        &["--include-unrecognised-commits"],
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);

    assert!(out.status.success(), "stderr: {stderr}");
    assert!(stdout.contains("### Miscellaneous"), "stdout: {stdout}");
    assert!(
        stdout.contains(" - wip: tidy whitespace"),
        "stdout: {stdout}"
    );
    assert!(stdout.contains(" - A plain commit"), "stdout: {stdout}");
    assert!(!stderr.contains("commit(s) left out"), "stderr: {stderr}");
}

#[test]
fn the_configuration_file_turns_it_on() {
    let dir = common::repo_with_messages(&HISTORY);
    let config = dir.path().join("custom.toml");

    let saved = Command::new(env!("CARGO_BIN_EXE_gen-changelog"))
        .args(["config", "--save", "--file"])
        .arg(&config)
        .output()
        .expect("run gen-changelog config");
    assert!(saved.status.success());
    let text = std::fs::read_to_string(&config).expect("read config");
    assert!(
        text.contains("include-unrecognised-commits = false"),
        "{text}"
    );
    std::fs::write(
        &config,
        text.replace(
            "include-unrecognised-commits = false",
            "include-unrecognised-commits = true",
        ),
    )
    .expect("write config");

    let out = generate(&dir, &["--config-file", config.to_str().unwrap()]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);

    assert!(out.status.success(), "stderr: {stderr}");
    assert!(
        stdout.contains(" - wip: tidy whitespace"),
        "stdout: {stdout}"
    );
    assert!(!stderr.contains("commit(s) left out"), "stderr: {stderr}");
}
