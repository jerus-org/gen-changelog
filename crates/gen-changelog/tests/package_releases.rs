//! A package added to a workspace after its first releases.

use std::{fs, path::Path, process::Command};

use tempfile::TempDir;

mod common;

use common::git;

fn write(dir: &Path, path: &str, text: &str) {
    let path = dir.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn commit(dir: &Path, message: &str) {
    git(dir, &["add", "."]);
    git(dir, &["commit", "-q", "-m", message]);
}

/// Crate `a` has the releases `v0.1.0` and `v0.2.0`; crate `b` is added
/// afterwards and has its own tag `b-v1.0.0`.
fn workspace() -> TempDir {
    let td = TempDir::new().unwrap();
    let dir = td.path();
    git(dir, &["init", "-q", "."]);
    git(
        dir,
        &[
            "remote",
            "add",
            "origin",
            "https://github.com/example/project.git",
        ],
    );
    write(
        dir,
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/a\"]\nresolver = \"2\"\n",
    );
    write(
        dir,
        "crates/a/Cargo.toml",
        "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(dir, "crates/a/src/lib.rs", "\n");
    commit(dir, "feat(a): first change to a");
    git(dir, &["tag", "v0.1.0"]);

    write(dir, "crates/a/src/lib.rs", "// changed\n");
    commit(dir, "fix(a): second change to a");
    git(dir, &["tag", "v0.2.0"]);

    write(
        dir,
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/a\", \"crates/b\"]\nresolver = \"2\"\n",
    );
    write(
        dir,
        "crates/b/Cargo.toml",
        "[package]\nname = \"b\"\nversion = \"1.0.0\"\nedition = \"2021\"\n",
    );
    write(dir, "crates/b/src/lib.rs", "\n");
    commit(dir, "feat(b): add b");
    git(dir, &["tag", "b-v1.0.0"]);

    write(dir, "crates/b/src/lib.rs", "// changed\n");
    commit(dir, "fix(b): change b");
    td
}

/// The change log of package `b` of `workspace()`, with `extra` arguments.
fn change_log_of_b(td: &TempDir, extra: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_gen-changelog"))
        .args(["generate", "--package", "b", "--no-save", "--show"])
        .args(extra)
        .arg("--repository-dir")
        .arg(td.path())
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(out.status.success());
    String::from_utf8_lossy(&out.stdout).to_string()
}

/// The change log of `b` has `b`'s own commits only: the releases before it
/// existed have no commits for it, so they have no section.
#[test]
fn a_package_added_later_lists_only_its_own_changes() {
    let td = workspace();

    let stdout = change_log_of_b(&td, &[]);

    assert!(stdout.contains("## [Unreleased]"), "{stdout}");
    assert!(stdout.contains("## [1.0.0]"), "{stdout}");
    assert!(stdout.contains("fix(b): change b"), "{stdout}");
    assert!(stdout.contains("feat(b): add b"), "{stdout}");
    assert!(!stdout.contains("## [0.2.0]"), "{stdout}");
    assert!(!stdout.contains("## [0.1.0]"), "{stdout}");
    assert!(!stdout.contains("change to a"), "{stdout}");
    assert!(
        stdout.contains("[1.0.0]: https://github.com/example/project/compare/v0.2.0...b-v1.0.0"),
        "{stdout}"
    );
}

/// The same with summaries.
#[test]
fn a_package_added_later_has_no_empty_sections_with_summaries_either() {
    let td = workspace();

    let stdout = change_log_of_b(&td, &["--display-summaries"]);

    assert!(stdout.contains("## [1.0.0]"), "{stdout}");
    assert!(!stdout.contains("## [0.2.0]"), "{stdout}");
    assert!(!stdout.contains("## [0.1.0]"), "{stdout}");
}
