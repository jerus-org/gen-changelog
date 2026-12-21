//! `--next-version` takes a semantic version, and warns when it does not
//! follow the latest release.

use std::process::{Command, Output};

use git2::Repository;
use tempfile::TempDir;

mod common;

/// A repository with releases 0.1.0 and 0.2.0 and one unreleased commit.
fn repo() -> TempDir {
    let td = TempDir::new().expect("temp dir");
    let repo = Repository::init(td.path()).expect("init");
    repo.remote("origin", "https://github.com/example/project.git")
        .expect("remote");
    let tree = repo
        .find_tree(repo.index().unwrap().write_tree().unwrap())
        .unwrap();
    common::commit_history(
        &repo,
        &tree,
        60,
        &[
            ("feat: add a thing", &["v0.1.0"][..]),
            ("fix: fix a thing", &["v0.2.0"][..]),
            ("feat: add another thing", &[][..]),
        ],
    );
    td
}

fn run(dir: &TempDir, next_version: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gen-changelog"))
        .args(["generate", "--no-save", "--show", "--repository-dir"])
        .arg(dir.path())
        .args(["--next-version", next_version])
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("run gen-changelog")
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).to_string()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).to_string()
}

#[test]
fn a_value_that_is_not_a_semantic_version_is_rejected() {
    let out = run(&repo(), "not-a-version");

    assert!(!out.status.success(), "{}", stdout(&out));
    assert_eq!("", stdout(&out));
    let err = stderr(&out);
    assert!(err.contains("not-a-version"), "{err}");
    assert!(err.contains("semantic version"), "{err}");
}

#[test]
fn a_build_metadata_difference_alone_is_warned_about() {
    let out = run(&repo(), "0.2.0+build.7");

    assert!(out.status.success(), "{}", stderr(&out));
    assert!(
        stderr(&out).contains("not greater than"),
        "{}",
        stderr(&out)
    );
}

#[test]
fn a_version_with_a_v_prefix_is_rejected() {
    let out = run(&repo(), "v1.2.3");

    assert!(!out.status.success(), "{}", stdout(&out));
    assert!(stderr(&out).contains("v1.2.3"), "{}", stderr(&out));
}

#[test]
fn a_later_version_names_the_unreleased_section_without_a_warning() {
    for version in ["0.3.0", "1.0.0", "0.3.0-rc.1"] {
        let out = run(&repo(), version);

        assert!(out.status.success(), "{version}: {}", stderr(&out));
        assert!(
            stdout(&out).contains(&format!("## [{version}] - ")),
            "{version}: {}",
            stdout(&out)
        );
        assert!(
            !stderr(&out).contains("not greater than"),
            "{version}: {}",
            stderr(&out)
        );
    }
}

#[test]
fn a_version_that_does_not_follow_the_latest_release_is_warned_about() {
    for version in ["0.2.0", "0.1.5", "0.2.0-rc.1"] {
        let out = run(&repo(), version);

        assert!(out.status.success(), "{version}: {}", stderr(&out));
        let err = stderr(&out);
        assert!(err.contains(version), "{version}: {err}");
        assert!(err.contains("not greater than"), "{version}: {err}");
        assert!(err.contains("0.2.0"), "{version}: {err}");
        assert!(
            stdout(&out).contains(&format!("## [{version}] - ")),
            "{version}: {}",
            stdout(&out)
        );
    }
}
