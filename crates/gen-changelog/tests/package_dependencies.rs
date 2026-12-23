//! A package lists the commits that change the crates it is built with, as
//! `Cargo.lock` records them, whatever the commit says and wherever it changes.

use std::{fs, path::Path, process::Command};

use tempfile::TempDir;

mod common;

use common::git;

const REGISTRY: &str = "registry+https://github.com/rust-lang/crates.io-index";

fn write(dir: &Path, path: &str, text: &str) {
    let path = dir.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn commit(dir: &Path, message: &str) {
    git(dir, &["add", "."]);
    git(dir, &["commit", "-q", "-m", message]);
}

/// A lock file in which `a` and `b` depend on `shared`, `a` alone on `only-a`,
/// and `shared` on `deep`.
fn lock(shared: &str, only_a: &str, deep: &str) -> String {
    format!(
        r#"version = 4

[[package]]
name = "a"
version = "0.1.0"
dependencies = ["only-a", "shared"]

[[package]]
name = "b"
version = "0.1.0"
dependencies = ["shared"]

[[package]]
name = "deep"
version = "{deep}"
source = "{REGISTRY}"

[[package]]
name = "only-a"
version = "{only_a}"
source = "{REGISTRY}"

[[package]]
name = "shared"
version = "{shared}"
source = "{REGISTRY}"
dependencies = ["deep"]
"#
    )
}

/// Crates `a` and `b`, each tagged once, then one commit after the tags for
/// each change in the lock file or the manifest.
fn workspace(with_lock: bool) -> TempDir {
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
        "[workspace]\nmembers = [\"crates/a\", \"crates/b\"]\nresolver = \"2\"\n",
    );
    for name in ["a", "b"] {
        write(
            dir,
            &format!("crates/{name}/Cargo.toml"),
            &format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        );
        write(dir, &format!("crates/{name}/src/lib.rs"), "\n");
    }
    if with_lock {
        write(dir, "Cargo.lock", &lock("1.0.0", "1.0.0", "1.0.0"));
    }
    commit(dir, "feat: add the crates");
    git(dir, &["tag", "a-v0.1.0"]);
    git(dir, &["tag", "b-v0.1.0"]);
    td
}

fn change_log(td: &TempDir, package: &str) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_gen-changelog"))
        .args(["generate", "--package", package, "--no-save", "--show"])
        .arg("--repository-dir")
        .arg(td.path())
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(out.status.success());
    String::from_utf8_lossy(&out.stdout).to_string()
}

#[test]
fn a_bump_of_a_crate_two_packages_use_is_in_both_change_logs() {
    let td = workspace(true);
    write(td.path(), "Cargo.lock", &lock("1.0.1", "1.0.0", "1.0.0"));
    commit(td.path(), "fix: refresh the lock file");

    for package in ["a", "b"] {
        let stdout = change_log(&td, package);
        assert!(
            stdout.contains("fix: refresh the lock file"),
            "{package}: {stdout}"
        );
    }
}

#[test]
fn a_bump_of_a_crate_one_package_uses_is_in_that_change_log_only() {
    let td = workspace(true);
    write(td.path(), "Cargo.lock", &lock("1.0.0", "1.0.1", "1.0.0"));
    commit(td.path(), "fix: refresh the lock file");

    assert!(change_log(&td, "a").contains("fix: refresh the lock file"));
    assert!(!change_log(&td, "b").contains("fix: refresh the lock file"));
}

#[test]
fn a_bump_of_a_crate_that_a_dependency_uses_is_in_the_change_log() {
    let td = workspace(true);
    write(td.path(), "Cargo.lock", &lock("1.0.0", "1.0.0", "1.0.1"));
    commit(td.path(), "fix: refresh the lock file");

    for package in ["a", "b"] {
        let stdout = change_log(&td, package);
        assert!(
            stdout.contains("fix: refresh the lock file"),
            "{package}: {stdout}"
        );
    }
}

#[test]
fn a_commit_that_leaves_the_lock_file_alone_is_not_in_the_change_log() {
    let td = workspace(true);
    write(td.path(), "README.md", "text\n");
    commit(td.path(), "fix: reword the readme");
    write(
        td.path(),
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/a\", \"crates/b\"]\nresolver = \"2\"\n# note\n",
    );
    commit(td.path(), "fix: note in the workspace manifest");

    for package in ["a", "b"] {
        let stdout = change_log(&td, package);
        assert!(!stdout.contains("reword the readme"), "{package}: {stdout}");
        assert!(
            !stdout.contains("workspace manifest"),
            "{package}: {stdout}"
        );
    }
}

#[test]
fn a_release_that_only_bumps_the_package_is_not_a_change_in_what_it_uses() {
    let td = workspace(true);
    write(
        td.path(),
        "Cargo.lock",
        &lock("1.0.0", "1.0.0", "1.0.0").replace(
            "name = \"a\"\nversion = \"0.1.0\"",
            "name = \"a\"\nversion = \"0.2.0\"",
        ),
    );
    commit(td.path(), "fix: release a");

    assert!(!change_log(&td, "a").contains("fix: release a"));
}

/// Without a lock file the workspace manifest is the only record.
#[test]
fn without_a_lock_file_a_change_to_the_workspace_manifest_is_in_the_change_log() {
    let td = workspace(false);
    write(
        td.path(),
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/a\", \"crates/b\"]\nresolver = \"2\"\n\n[workspace.dependencies]\nshared = \"1.0.1\"\n",
    );
    commit(td.path(), "fix: raise the shared version");
    write(td.path(), "README.md", "text\n");
    commit(td.path(), "fix: reword the readme");

    for package in ["a", "b"] {
        let stdout = change_log(&td, package);
        assert!(
            stdout.contains("fix: raise the shared version"),
            "{package}: {stdout}"
        );
        assert!(!stdout.contains("reword the readme"), "{package}: {stdout}");
    }
}
