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

/// A link definition goes with its heading: the releases that have no section
/// have no definition.
#[test]
fn a_package_added_later_has_no_link_definitions_for_the_earlier_releases() {
    let td = workspace();

    for extra in [&[][..], &["--display-summaries"][..]] {
        let stdout = change_log_of_b(&td, extra);

        assert!(!stdout.contains("[0.2.0]:"), "{extra:?}: {stdout}");
        assert!(!stdout.contains("[0.1.0]:"), "{extra:?}: {stdout}");
        assert!(stdout.contains("[1.0.0]: "), "{extra:?}: {stdout}");
    }
}

/// With `--keep-earlier-releases` the releases before the package's own tags
/// are in its change log, each with a heading and a link, whether or not any
/// commit relates to the package.
#[test]
fn the_earlier_releases_are_kept_on_request() {
    let td = workspace();

    for extra in [
        &["--keep-earlier-releases"][..],
        &["--keep-earlier-releases", "--display-summaries"][..],
    ] {
        let stdout = change_log_of_b(&td, extra);

        for version in ["0.2.0", "0.1.0"] {
            let section = stdout
                .split(&format!("## [{version}]"))
                .nth(1)
                .unwrap_or_else(|| panic!("{extra:?}: no section for {version}: {stdout}"))
                .split("\n## [")
                .next()
                .unwrap();
            assert!(
                section.contains("No notable changes."),
                "{extra:?}: {version}: {stdout}"
            );
            assert!(
                stdout.contains(&format!("[{version}]: https://github.com/")),
                "{extra:?}: {version}: {stdout}"
            );
        }
        assert!(stdout.contains("fix(b): change b"), "{extra:?}: {stdout}");
        assert!(stdout.contains("feat(b): add b"), "{extra:?}: {stdout}");
        assert!(!stdout.contains("change to a"), "{extra:?}: {stdout}");
        let at = |heading: &str| stdout.find(heading).unwrap();
        assert!(
            at("## [1.0.0]") < at("## [0.2.0]") && at("## [0.2.0]") < at("## [0.1.0]"),
            "newest first: {stdout}"
        );
    }
}

/// A release tagged by the package is a release of the package even when no
/// commit in it relates to the package, as when only another crate changed.
#[test]
fn a_release_of_the_package_with_no_related_commits_has_its_section() {
    let td = workspace();
    git(td.path(), &["tag", "b-v1.0.1"]);
    write(td.path(), "crates/a/src/lib.rs", "// only a changed\n");
    commit(td.path(), "fix(a): change a again");
    git(td.path(), &["tag", "b-v1.0.2"]);

    for extra in [&[][..], &["--display-summaries"][..]] {
        let stdout = change_log_of_b(&td, extra);

        let section = stdout
            .split("## [1.0.2]")
            .nth(1)
            .unwrap_or_else(|| panic!("{extra:?}: no section for 1.0.2: {stdout}"))
            .split("\n## [")
            .next()
            .unwrap();
        assert!(
            section.contains("No notable changes."),
            "{extra:?}: {stdout}"
        );
        assert!(
            stdout.contains("[1.0.2]: https://github.com/"),
            "{extra:?}: {stdout}"
        );
        assert!(!stdout.contains("change a again"), "{extra:?}: {stdout}");
    }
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

/// Two packages released from one commit each list a change they share, such
/// as an update of a shared dependency: a tag of another package is not a
/// release of this one, so it takes no commits away.
#[test]
fn packages_tagged_on_one_commit_each_list_the_shared_change() {
    let td = workspace();
    let dir = td.path();
    write(dir, "Cargo.lock", "# updated\n");
    write(dir, "crates/a/src/lib.rs", "// updated\n");
    write(dir, "crates/b/src/lib.rs", "// updated\n");
    commit(dir, "fix(deps): update the shared dependency");
    git(dir, &["tag", "b-v1.0.1"]);
    git(dir, &["tag", "a-v2.0.0"]);

    for (package, version) in [("a", "2.0.0"), ("b", "1.0.1")] {
        let out = Command::new(env!("CARGO_BIN_EXE_gen-changelog"))
            .args(["generate", "--package", package, "--no-save", "--show"])
            .arg("--repository-dir")
            .arg(dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap();
        assert!(out.status.success());
        let stdout = String::from_utf8_lossy(&out.stdout);
        let section = stdout
            .split(&format!("## [{version}]"))
            .nth(1)
            .unwrap_or_else(|| panic!("{package}: no section for {version}: {stdout}"))
            .split("\n## [")
            .next()
            .unwrap();
        assert!(
            section.contains("update the shared dependency"),
            "{package}: {stdout}"
        );
    }
}

/// A version in the file of yanked versions marks the release of the package
/// whose tag carries it, whatever the package's tag prefix.
#[test]
fn a_yanked_release_of_the_package_is_marked() {
    let td = workspace();
    write(td.path(), "yanked.toml", "yanked = [\"1.0.0\"]\n");
    let file = td.path().join("yanked.toml");

    let md = change_log_of_b(&td, &["--yanked-file", file.to_str().unwrap()]);

    let heading = md
        .lines()
        .find(|line| line.starts_with("## [1.0.0]"))
        .unwrap_or_else(|| panic!("no heading for 1.0.0 in:\n{md}"));
    assert!(heading.ends_with(" [YANKED]"), "{md}");
}
