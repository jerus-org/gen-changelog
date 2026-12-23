//! The file of yanked versions: marking the headings of the releases in it.

use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

use tempfile::TempDir;

mod common;

use common::git;

/// A repository with the releases `v0.1.0` and `v0.2.0`.
fn repository() -> TempDir {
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
    for (file, message, tag) in [
        ("a", "feat: add a thing", "v0.1.0"),
        ("b", "fix: mend a thing", "v0.2.0"),
    ] {
        fs::write(dir.join(file), "x\n").unwrap();
        git(dir, &["add", "."]);
        git(dir, &["commit", "-q", "-m", message]);
        git(dir, &["tag", tag]);
    }
    td
}

fn write(dir: &Path, name: &str, text: &str) {
    fs::write(dir.join(name), text).unwrap();
}

/// Generates the change log from inside the repository, so that a file in the
/// current directory can be found.
fn generate(td: &TempDir, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gen-changelog"))
        .args(["generate", "--no-save", "--show", "--repository-dir", "."])
        .args(extra)
        .current_dir(td.path())
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).to_string()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).to_string()
}

/// The heading line of the release `version`.
fn heading_of(md: &str, version: &str) -> String {
    md.lines()
        .find(|line| line.starts_with(&format!("## [{version}]")))
        .unwrap_or_else(|| panic!("no heading for {version} in:\n{md}"))
        .to_string()
}

/// `yanked.toml` in the current directory is read without being named.
#[test]
fn the_default_file_in_the_current_directory_is_read() {
    let td = repository();
    write(td.path(), "yanked.toml", "yanked = [\"0.1.0\"]\n");

    let output = generate(&td, &[]);

    assert!(output.status.success(), "{}", stderr(&output));
    let md = stdout(&output);
    assert!(heading_of(&md, "0.1.0").ends_with(" [YANKED]"), "{md}");
    assert!(!heading_of(&md, "0.2.0").contains("YANKED"), "{md}");
}

/// Another file can be named, and then the default file is not read.
#[test]
fn another_file_can_be_named() {
    let td = repository();
    write(td.path(), "yanked.toml", "yanked = [\"0.2.0\"]\n");
    write(td.path(), "other-yanked.toml", "yanked = [\"0.1.0\"]\n");

    let output = generate(&td, &["--yanked-file", "other-yanked.toml"]);

    assert!(output.status.success(), "{}", stderr(&output));
    let md = stdout(&output);
    assert!(heading_of(&md, "0.1.0").ends_with(" [YANKED]"), "{md}");
    assert!(!heading_of(&md, "0.2.0").contains("YANKED"), "{md}");
}

#[test]
fn no_file_marks_nothing() {
    let td = repository();

    let output = generate(&td, &[]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!stdout(&output).contains("YANKED"));
}

/// A file that is named has to be there; only the default may be missing.
#[test]
fn a_named_file_that_is_missing_is_an_error() {
    let td = repository();

    let output = generate(&td, &["--yanked-file", "none.toml"]);

    assert!(!output.status.success(), "{}", stdout(&output));
}

#[test]
fn a_version_that_is_not_semantic_is_an_error() {
    let td = repository();
    write(td.path(), "yanked.toml", "yanked = [\"v0.1.0\"]\n");

    let output = generate(&td, &[]);

    assert!(!output.status.success(), "{}", stdout(&output));
    assert!(stderr(&output).contains("v0.1.0"), "{}", stderr(&output));
}

/// A version that is not a release is reported, and the rest still apply.
#[test]
fn a_version_that_is_not_a_release_is_reported() {
    let td = repository();
    write(
        td.path(),
        "yanked.toml",
        "yanked = [\"0.1.0\", \"9.9.9\"]\n",
    );

    let output = generate(&td, &[]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stderr(&output).contains("9.9.9"), "{}", stderr(&output));
    assert!(heading_of(&stdout(&output), "0.1.0").ends_with(" [YANKED]"));
}
