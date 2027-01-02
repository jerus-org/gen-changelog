//! The release hook writes the crate's own change log, from the crate's tags.
//!
//! The hook is run by `cargo release` from the crate directory of a workspace;
//! the crate's `CHANGELOG.md` is shipped in the published package.

#![cfg(unix)]

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
};

use git2::Repository;
use tempfile::TempDir;

#[macro_use]
mod common;

const CRATE: &str = "gen-changelog";

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A workspace holding one crate, with a workspace tag (`v0.1.0`) and a crate
/// tag (`gen-changelog-v0.1.0`) on different commits, and one commit after.
fn workspace() -> TempDir {
    let td = TempDir::new().expect("temp dir");
    let root = td.path();
    write(
        &root.join("Cargo.toml"),
        &format!("[workspace]\nmembers = [\"crates/{CRATE}\"]\nresolver = \"2\"\n"),
    );
    write(
        &root.join(format!("crates/{CRATE}/Cargo.toml")),
        &format!("[package]\nname = \"{CRATE}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
    );
    write(&root.join(format!("crates/{CRATE}/src/lib.rs")), "\n");

    let repo = Repository::init(root).expect("init");
    repo.remote("origin", "https://github.com/example/project.git")
        .expect("remote");
    let mut index = repo.index().unwrap();
    index
        .add_all(["*"].iter(), git2::IndexAddOption::DEFAULT, None)
        .unwrap();
    index.write().unwrap();
    let tree = repo.find_tree(index.write_tree().unwrap()).unwrap();

    let crate_tag = format!("{CRATE}-v0.1.0");
    common::commit_history(
        &repo,
        &tree,
        86_400,
        &[
            ("feat: first", &[crate_tag.as_str()][..]),
            ("fix: shadow release", &["v0.1.0"][..]),
            ("feat: after the release", &[][..]),
        ],
    );
    td
}

/// Run the real hook from the crate directory, with `bin_dir` first on `PATH`
/// so that it finds the `gen-changelog` that directory holds.
fn run_hook(td: &TempDir, bin_dir: &Path) -> Output {
    let hook = Path::new(env!("CARGO_MANIFEST_DIR")).join("release-hook.sh");
    let path = format!("{}:{}", bin_dir.display(), std::env::var("PATH").unwrap());
    Command::new("bash")
        .arg(&hook)
        .current_dir(td.path().join(format!("crates/{CRATE}")))
        .env("PATH", path)
        .env("NEW_VERSION", "0.2.0")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("run the hook")
}

/// A directory holding a `gen-changelog` that records its arguments in `args`
/// and, when `body` is given, writes it to the file named by `--name`.
fn stub_generator(body: Option<&str>) -> (TempDir, PathBuf) {
    let dir = TempDir::new().expect("temp dir");
    let script = dir.path().join("gen-changelog");
    let write_body = body
        .map(|b| format!("cat > \"$name\" <<'EOF'\n{b}\nEOF\n"))
        .unwrap_or_default();
    let text = format!(
        "#!/bin/bash\nprintf '%s\\n' \"$@\" > \"$(dirname \"$0\")/args\"\nwhile [ $# -gt 0 ]; do\n  [ \"$1\" = --name ] && name=\"$2\"\n  shift\ndone\n{write_body}"
    );
    fs::write(&script, text).unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    let path = dir.path().to_path_buf();
    (dir, path)
}

/// The hook must ask for the crate's own change log, not the workspace's.
fn assert_asked_for_the_package(bin_dir: &Path) {
    let args = fs::read_to_string(bin_dir.join("args")).expect("the stub was not run");
    let lines: Vec<_> = args.lines().collect();
    assert!(
        lines.windows(2).any(|w| w == ["--package", CRATE]),
        "the hook did not pass --package {CRATE}: {args}"
    );
}

#[test]
fn the_hook_writes_the_crate_change_log_from_the_crate_tags() {
    require_in_workspace!("release-hook.sh");
    let td = workspace();
    let crate_dir = td.path().join(format!("crates/{CRATE}"));
    let bin_dir = Path::new(env!("CARGO_BIN_EXE_gen-changelog"))
        .parent()
        .unwrap()
        .to_path_buf();

    let out = run_hook(&td, &bin_dir);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "hook failed: {stderr}");

    let crate_log = fs::read_to_string(crate_dir.join("CHANGELOG.md"))
        .unwrap_or_else(|e| panic!("the crate CHANGELOG.md was not written ({e}): {stderr}"));
    assert!(crate_log.contains("## [0.2.0]"), "{crate_log}");
    assert_eq!(
        1,
        crate_log.matches("## [0.1.0]").count(),
        "the workspace tag must not add a second 0.1.0: {crate_log}"
    );
    assert!(
        crate_log.contains(&format!("{CRATE}-v0.1.0...HEAD"))
            || crate_log.contains(&format!("releases/tag/{CRATE}-v0.1.0")),
        "links do not name the crate tag: {crate_log}"
    );
    assert!(
        crate_log.contains(&format!(
            "[0.2.0]: https://github.com/example/project/compare/{CRATE}-v0.1.0...{CRATE}-v0.2.0"
        )),
        "the new version has no link definition: {crate_log}"
    );
    assert!(
        !crate_log.contains("[Unreleased]:"),
        "a link is left for a section that is not there: {crate_log}"
    );
    assert!(
        !td.path().join("CHANGELOG.md").exists(),
        "the hook wrote a CHANGELOG.md at the workspace root"
    );
}

#[test]
fn the_hook_fails_the_release_when_a_version_heading_is_duplicated() {
    require_in_workspace!("release-hook.sh");
    let td = workspace();
    let (_keep, bin_dir) = stub_generator(Some(
        "# Changelog\n\n## [0.2.0] - 2026-01-02\n\n## [0.1.0] - 2026-01-01\n\n## [0.1.0] - 2025-12-01",
    ));

    let out = run_hook(&td, &bin_dir);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !out.status.success(),
        "a duplicated heading passed: {stderr}"
    );
    assert!(
        stderr.contains("Error: CHANGELOG.md has duplicate version headings"),
        "{stderr}"
    );
    assert_asked_for_the_package(&bin_dir);
}

#[test]
fn the_hook_fails_the_release_when_the_new_version_is_missing() {
    require_in_workspace!("release-hook.sh");
    let td = workspace();
    let (_keep, bin_dir) = stub_generator(Some("# Changelog\n\n## [0.1.0] - 2026-01-01"));

    let out = run_hook(&td, &bin_dir);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !out.status.success(),
        "a missing new version passed: {stderr}"
    );
    assert!(
        stderr.contains("Error: CHANGELOG.md has no section for 0.2.0"),
        "{stderr}"
    );
    assert_asked_for_the_package(&bin_dir);
}

#[test]
fn the_hook_fails_the_release_when_no_change_log_is_written() {
    require_in_workspace!("release-hook.sh");
    let td = workspace();
    // A file left by an earlier, aborted attempt must not satisfy the check.
    write(
        &td.path().join(format!("crates/{CRATE}/CHANGELOG.md")),
        "# Changelog\n\n## [0.2.0] - 2026-01-02\n",
    );
    let (_keep, bin_dir) = stub_generator(None);

    let out = run_hook(&td, &bin_dir);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "a missing file passed: {stderr}");
    assert!(
        stderr.contains("Error: CHANGELOG.md was not written"),
        "{stderr}"
    );
    assert_asked_for_the_package(&bin_dir);
}

/// As `workspace()`, but the crate was added after a release of the workspace:
/// the plain tag `v0.0.1` is on a commit that touches nothing of the crate.
fn workspace_with_an_earlier_release() -> TempDir {
    let td = TempDir::new().expect("temp dir");
    let root = td.path();
    common::git(root, &["init", "-q", "."]);
    common::git(
        root,
        &[
            "remote",
            "add",
            "origin",
            "https://github.com/example/project.git",
        ],
    );
    let commit = |message: &str, tag: Option<&str>| {
        common::git(root, &["add", "."]);
        common::git(root, &["commit", "-q", "-m", message]);
        if let Some(tag) = tag {
            common::git(root, &["tag", tag]);
        }
    };

    write(&root.join("old.txt"), "before the crate\n");
    commit("feat: before the crate", Some("v0.0.1"));
    write(
        &root.join("Cargo.toml"),
        &format!("[workspace]\nmembers = [\"crates/{CRATE}\"]\nresolver = \"2\"\n"),
    );
    write(
        &root.join(format!("crates/{CRATE}/Cargo.toml")),
        &format!("[package]\nname = \"{CRATE}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
    );
    write(&root.join(format!("crates/{CRATE}/src/lib.rs")), "\n");
    commit("feat: add the crate", Some(&format!("{CRATE}-v0.1.0")));
    write(
        &root.join(format!("crates/{CRATE}/src/lib.rs")),
        "// changed\n",
    );
    commit("fix: change the crate", None);
    td
}

/// The releases before the crate's own tags are releases of the crate, so the
/// change log keeps them even though no commit of theirs relates to the crate.
#[test]
fn the_hook_keeps_the_releases_before_the_crate_tags() {
    require_in_workspace!("release-hook.sh");
    let td = workspace_with_an_earlier_release();
    let bin_dir = Path::new(env!("CARGO_BIN_EXE_gen-changelog"))
        .parent()
        .unwrap()
        .to_path_buf();

    let out = run_hook(&td, &bin_dir);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "hook failed: {stderr}");

    let log = fs::read_to_string(td.path().join(format!("crates/{CRATE}/CHANGELOG.md"))).unwrap();
    let earlier = log
        .split("## [0.0.1]")
        .nth(1)
        .unwrap_or_else(|| panic!("no section for 0.0.1: {log}"));
    assert!(
        earlier
            .split("\n## [")
            .next()
            .unwrap()
            .contains("No notable changes."),
        "{log}"
    );
    assert!(log.contains("[0.0.1]: https://github.com/"), "{log}");
    assert!(
        log.contains("## [0.2.0]") && log.contains("## [0.1.0]"),
        "{log}"
    );
}

/// The hook runs the `gen-changelog` the CI toolkit provides, which may be
/// older than the option it would like to pass; an older one is not given it.
#[test]
fn the_hook_does_not_pass_an_option_the_generator_lacks() {
    require_in_workspace!("release-hook.sh");
    let td = workspace_with_an_earlier_release();
    let dir = TempDir::new().expect("temp dir");
    let real = env!("CARGO_BIN_EXE_gen-changelog");
    let script = dir.path().join("gen-changelog");
    fs::write(
        &script,
        format!(
            "#!/bin/bash\nprintf '%s\\n' \"$@\" >> \"$(dirname \"$0\")/calls\"\nfor a in \"$@\"; do\n  if [ \"$a\" = --keep-earlier-releases ]; then echo 'error: unexpected argument' >&2; exit 2; fi\ndone\nif [ \"$1 $2\" = 'generate --help' ]; then echo 'Usage: gen-changelog generate [OPTIONS]'; exit 0; fi\nexec {real} \"$@\"\n"
        ),
    )
    .unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();

    let out = run_hook(&td, dir.path());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "hook failed: {stderr}");

    let calls = fs::read_to_string(dir.path().join("calls")).expect("the stub was not run");
    assert!(!calls.contains("--keep-earlier-releases"), "{calls}");
    assert!(calls.lines().any(|l| l == "--package"), "{calls}");
}

/// A release must not lose the versions the shipped file already lists: the
/// generator that ran may be older than the code being released.
#[test]
fn the_hook_fails_the_release_when_a_version_of_the_previous_file_is_lost() {
    require_in_workspace!("release-hook.sh");
    let td = workspace();
    commit_shipped_change_log(
        &td,
        "# Changelog\n\n## [0.1.0] - 2026-01-01\n\n## [0.0.1] - 2025-12-01\n\n## [0.0.0] - 2025-11-01\n",
    );
    let (_keep, bin_dir) = stub_generator(Some(
        "# Changelog\n\n## [0.2.0] - 2026-01-02\n\n## [0.1.0] - 2026-01-01",
    ));

    let out = run_hook(&td, &bin_dir);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "lost versions passed: {stderr}");
    assert!(
        stderr.contains("Error: CHANGELOG.md has lost versions the previous file listed"),
        "{stderr}"
    );
    assert!(
        stderr.contains("0.0.1") && stderr.contains("0.0.0"),
        "the lost versions are not named: {stderr}"
    );
    assert_asked_for_the_package(&bin_dir);
}

#[test]
fn the_hook_accepts_a_file_that_keeps_every_version_of_the_previous_one() {
    require_in_workspace!("release-hook.sh");
    let td = workspace();
    commit_shipped_change_log(
        &td,
        "# Changelog\n\n## [0.1.0] - 2026-01-01\n\n## [0.0.0] - 2025-11-01\n",
    );
    let (_keep, bin_dir) = stub_generator(Some(
        "# Changelog\n\n## [Unreleased]\n\n## [0.2.0] - 2026-01-02\n\n## [0.1.0] - 2026-01-01\n\n## [0.0.0] - 2025-11-01",
    ));

    let out = run_hook(&td, &bin_dir);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "a complete file failed: {stderr}");
}

/// Commits `CHANGELOG.md` as the crate's shipped file, as an earlier release
/// left it.
fn commit_shipped_change_log(td: &TempDir, text: &str) {
    write(
        &td.path().join(format!("crates/{CRATE}/CHANGELOG.md")),
        text,
    );
    common::git(td.path(), &["add", "."]);
    common::git(td.path(), &["commit", "-q", "-m", "chore: earlier release"]);
}

/// A failed attempt leaves its file in the working tree. A second attempt
/// compares with the shipped file, not with that one.
#[test]
fn the_hook_compares_with_the_shipped_file_not_with_the_working_tree() {
    require_in_workspace!("release-hook.sh");
    let td = workspace();
    commit_shipped_change_log(
        &td,
        "# Changelog\n\n## [0.1.0] - 2026-01-01\n\n## [0.0.1] - 2025-12-01\n",
    );
    write(
        &td.path().join(format!("crates/{CRATE}/CHANGELOG.md")),
        "# Changelog\n\n## [0.1.0] - 2026-01-01\n",
    );
    let (_keep, bin_dir) = stub_generator(Some(
        "# Changelog\n\n## [0.2.0] - 2026-01-02\n\n## [0.1.0] - 2026-01-01",
    ));

    let out = run_hook(&td, &bin_dir);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !out.status.success(),
        "the truncated working-tree file was taken as the baseline: {stderr}"
    );
    assert!(stderr.contains("0.0.1"), "{stderr}");
}

/// The first release has no shipped file to compare with.
#[test]
fn the_hook_accepts_a_first_release_with_no_shipped_file() {
    require_in_workspace!("release-hook.sh");
    let td = workspace();
    assert!(
        !td.path()
            .join(format!("crates/{CRATE}/CHANGELOG.md"))
            .exists()
    );
    let (_keep, bin_dir) = stub_generator(Some("# Changelog\n\n## [0.2.0] - 2026-01-02"));

    let out = run_hook(&td, &bin_dir);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "a first release failed: {stderr}");
}

/// The error says how to let a version go on purpose.
#[test]
fn the_error_names_the_step_for_removing_a_version_on_purpose() {
    require_in_workspace!("release-hook.sh");
    let td = workspace();
    commit_shipped_change_log(&td, "# Changelog\n\n## [0.0.1] - 2025-12-01\n");
    let (_keep, bin_dir) = stub_generator(Some("# Changelog\n\n## [0.2.0] - 2026-01-02"));

    let out = run_hook(&td, &bin_dir);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{stderr}");
    assert!(
        stderr.contains("remove its heading from the committed CHANGELOG.md"),
        "{stderr}"
    );
}

/// A generator older than the code being released ignores the file of yanked
/// versions, so a release must not lose the `[YANKED]` marks of the shipped file.
#[test]
fn the_hook_fails_the_release_when_a_yanked_mark_is_lost() {
    require_in_workspace!("release-hook.sh");
    let td = workspace();
    commit_shipped_change_log(
        &td,
        "# Changelog\n\n## [0.1.0] - 2026-01-01 [YANKED]\n\n## [0.0.1] - 2025-12-01 [YANKED]\n",
    );
    let (_keep, bin_dir) = stub_generator(Some(
        "# Changelog\n\n## [0.2.0] - 2026-01-02\n\n## [0.1.0] - 2026-01-01\n\n## [0.0.1] - 2025-12-01 [YANKED]",
    ));

    let out = run_hook(&td, &bin_dir);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "a lost mark passed: {stderr}");
    assert!(
        stderr.contains("Error: CHANGELOG.md has lost [YANKED] marks the previous file had"),
        "{stderr}"
    );
    assert!(
        stderr.contains("0.1.0"),
        "the version is not named: {stderr}"
    );
    // The trace of the hook's own commands, before the error, names every
    // version; only what follows the error is the report.
    let report = stderr
        .split("Error: CHANGELOG.md has lost [YANKED]")
        .nth(1)
        .unwrap();
    assert!(
        !report.contains("0.0.1"),
        "a kept mark was reported as lost: {report}"
    );
    assert!(
        stderr.contains("remove the mark from the committed CHANGELOG.md"),
        "{stderr}"
    );
}

#[test]
fn the_hook_accepts_a_file_that_keeps_and_adds_yanked_marks() {
    require_in_workspace!("release-hook.sh");
    let td = workspace();
    commit_shipped_change_log(&td, "# Changelog\n\n## [0.1.0] - 2026-01-01 [YANKED]\n");
    let (_keep, bin_dir) = stub_generator(Some(
        "# Changelog\n\n## [0.2.0] - 2026-01-02 [YANKED]\n\n## [0.1.0] - 2026-01-01 [YANKED]",
    ));

    let out = run_hook(&td, &bin_dir);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
}
