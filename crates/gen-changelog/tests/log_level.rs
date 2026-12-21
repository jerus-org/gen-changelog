//! Warnings are visible by default, and an ordinary run prints none.

use std::{fs, process::Command};

use git2::Repository;
use tempfile::TempDir;

mod common;

/// A repository whose history ends on a release, so that the unreleased
/// section is empty, with tags that are not releases as well.
fn repo(remote: Option<&str>) -> TempDir {
    let td = TempDir::new().expect("temp dir");
    let repo = Repository::init(td.path()).expect("init");
    if let Some(url) = remote {
        repo.remote("origin", url).expect("remote");
    }
    let tree = repo
        .find_tree(repo.index().unwrap().write_tree().unwrap())
        .unwrap();

    common::commit_history(
        &repo,
        &tree,
        60,
        &[
            ("feat: add a thing", &["v0.1.0"][..]),
            (
                "fix: fix a thing",
                &["v0.2.0", "latest", "v1", "mypkg-v0.2.0"][..],
            ),
        ],
    );
    td
}

/// Runs `gen-changelog <global> generate … <generate>` and returns whether it
/// succeeded and what it printed to standard error.
fn run(dir: &TempDir, global: &[&str], generate: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_gen-changelog"))
        .args(global)
        .args(["generate", "--no-save", "--show", "--repository-dir"])
        .arg(dir.path())
        .args(generate)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("run gen-changelog");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

const REMOTE: &str = "https://github.com/example/project.git";

#[test]
fn a_missing_remote_is_reported_by_default() {
    let (ok, stderr) = run(&repo(None), &[], &[]);

    assert!(ok, "{stderr}");
    assert!(stderr.contains("no GitHub remote"), "{stderr}");
}

#[test]
fn quiet_hides_the_warning() {
    let (ok, stderr) = run(&repo(None), &["-q"], &[]);

    assert!(ok, "{stderr}");
    assert!(!stderr.contains("no GitHub remote"), "{stderr}");
}

/// Tags that are not releases (`latest`, `v1`, another package's) and an empty
/// unreleased section are ordinary, not warnings.
#[test]
fn an_ordinary_run_prints_nothing() {
    let (ok, stderr) = run(&repo(Some(REMOTE)), &[], &[]);

    assert!(ok, "{stderr}");
    assert_eq!("", stderr.trim(), "an ordinary run printed: {stderr}");
}

/// The command line publishes `Security` itself; a configuration without that
/// group is not a mistake.
#[test]
fn a_configuration_without_a_security_group_is_not_reported() {
    let dir = repo(Some(REMOTE));
    let config = dir.path().join("minimal.toml");
    fs::write(
        &config,
        r#"[headings]
Added = 1
Fixed = 2

[groups.Added]
name = "Added"
publish = true
cc-types = ["feat"]

[groups.Fixed]
name = "Fixed"
publish = true
cc-types = ["fix"]
"#,
    )
    .unwrap();

    let (ok, stderr) = run(&dir, &[], &["--config-file", config.to_str().unwrap()]);

    assert!(ok, "{stderr}");
    assert_eq!("", stderr.trim(), "{stderr}");
}

/// A group the user asks for that does not exist is worth a message, and the
/// message names it.
#[test]
fn an_unknown_group_named_by_the_user_is_reported_with_its_name() {
    let (ok, stderr) = run(&repo(Some(REMOTE)), &[], &["--add-groups", "reveted"]);

    assert!(ok, "{stderr}");
    assert!(stderr.contains("WARN"), "{stderr}");
    assert!(stderr.contains("Reveted"), "{stderr}");
}

#[test]
fn quiet_twice_shows_nothing_even_for_an_error() {
    let dir = repo(None);
    let (ok, stderr) = run(&dir, &["-qq"], &["--add-groups", "reveted"]);

    assert!(ok, "{stderr}");
    assert_eq!("", stderr.trim(), "{stderr}");
}

#[test]
fn an_unknown_group_to_remove_is_reported_with_its_name() {
    let (ok, stderr) = run(&repo(Some(REMOTE)), &[], &["--remove-groups", "reveted"]);

    assert!(ok, "{stderr}");
    assert!(
        stderr.contains("no group named `Reveted` to unpublish"),
        "{stderr}"
    );
}

/// A tag shaped like a release but not a valid version is worth a message
/// that names the tag.
#[test]
fn a_release_shaped_tag_that_is_not_a_version_is_reported_with_its_name() {
    let dir = repo(Some(REMOTE));
    let repo = Repository::open(dir.path()).unwrap();
    let head = repo.head().unwrap().peel_to_commit().unwrap();
    repo.tag_lightweight("v1.2.03", head.as_object(), false)
        .unwrap();

    let (ok, stderr) = run(&dir, &[], &[]);

    assert!(ok, "{stderr}");
    assert!(stderr.contains("v1.2.03"), "{stderr}");
    assert!(stderr.contains("not a valid version"), "{stderr}");
}

const SECURITY_CONFIG_UNPUBLISHED: &str = r#"[headings]
Added = 1

[groups.Added]
name = "Added"
publish = true
cc-types = ["feat"]

[groups.Security]
name = "Security"
publish = false
cc-types = ["security"]
"#;

/// Adds an unreleased `security:` commit and writes `config`; returns the
/// standard output of `generate` with `extra` arguments.
fn generate_with_security_commit(config: &str, extra: &[&str]) -> String {
    let dir = repo(Some(REMOTE));
    let repository = Repository::open(dir.path()).unwrap();
    let head = repository.head().unwrap().peel_to_commit().unwrap();
    let sig = git2::Signature::now("Test User", "test@example.com").unwrap();
    repository
        .commit(
            Some("HEAD"),
            &sig,
            &sig,
            "security: close the hole",
            &head.tree().unwrap(),
            &[&head],
        )
        .unwrap();
    let path = dir.path().join("config.toml");
    fs::write(&path, config).unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_gen-changelog"))
        .args(["generate", "--no-save", "--show", "--repository-dir"])
        .arg(dir.path())
        .args(["--config-file", path.to_str().unwrap()])
        .args(extra)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(out.status.success());
    String::from_utf8_lossy(&out.stdout).to_string()
}

/// Security is published by default: a group the configuration leaves
/// unpublished is published anyway.
#[test]
fn a_security_group_the_configuration_leaves_unpublished_is_published() {
    let stdout = generate_with_security_commit(SECURITY_CONFIG_UNPUBLISHED, &[]);

    assert!(stdout.contains("close the hole"), "{stdout}");
}

/// The user can still discard it.
#[test]
fn remove_groups_discards_security() {
    let stdout = generate_with_security_commit(
        SECURITY_CONFIG_UNPUBLISHED,
        &["--remove-groups", "security"],
    );

    assert!(!stdout.contains("close the hole"), "{stdout}");
}

/// A configuration with no `Security` group at all still lists security
/// changes.
#[test]
fn security_changes_are_listed_when_the_configuration_has_no_security_group() {
    let stdout = generate_with_security_commit(
        r#"[headings]
Added = 1

[groups.Added]
name = "Added"
publish = true
cc-types = ["feat"]
"#,
        &[],
    );

    assert!(stdout.contains("### Security"), "{stdout}");
    assert!(stdout.contains("close the hole"), "{stdout}");
}
