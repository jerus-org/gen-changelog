//! The quick start of the crate README shows what the tool does, so these
//! checks run the tool. The README's links and badge are checked by
//! `ci/check-readme.sh`, which needs no Rust.

use std::{fs, path::Path};

use git2::Repository;
use lazy_regex::regex::Regex;
use tempfile::TempDir;

mod common;
use common::{commit_history, generate};

fn crate_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn read(relative: &str) -> String {
    fs::read_to_string(crate_dir().join(relative))
        .unwrap_or_else(|e| panic!("read {relative}: {e}"))
}

/// The quick start section of the README, so an example elsewhere in the README
/// is not taken for the sample.
fn quick_start() -> String {
    common::section("README.md", &read("README.md"), "## Quick start").to_string()
}

/// The commits of the quick start, oldest first, with the tags on them.
const HISTORY: [(&str, &[&str]); 7] = [
    ("feat: add the export command", &["v1.2.0"]),
    ("fix: stop the cache growing without limit", &[]),
    ("feat: add a --json flag to export", &[]),
    ("fix(deps): update rust crate serde to 1.0.200", &[]),
    ("fix(deps): update rust crate clap to 4.5.4", &[]),
    ("docs: describe the export formats", &[]),
    (
        "feat!: rename export --out to --output\n\nBREAKING CHANGE: the --out flag is gone; use --output",
        &[],
    ),
];

/// The quick start lists the commits it shows the output for.
#[test]
fn the_quick_start_lists_the_commits_the_sample_is_for() {
    let readme = quick_start();
    for (message, _) in HISTORY {
        let subject = message.lines().next().unwrap();
        assert!(
            readme.lines().any(|line| line == subject),
            "the quick start does not list the commit `{subject}`"
        );
    }
}

/// The sample change log in the quick start, as the tool writes it for the
/// history above. Only the date of the release, which is today, is not fixed.
#[test]
fn the_sample_output_is_what_the_tool_writes() {
    let td = TempDir::new().unwrap();
    let repo = Repository::init(td.path()).unwrap();
    let tree = repo
        .find_tree(repo.index().unwrap().write_tree().unwrap())
        .unwrap();
    commit_history(&repo, &tree, 60, &HISTORY);

    let out = generate(&td, &["--next-version", "1.3.0"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let written = String::from_utf8(out.stdout).unwrap();
    let date = Regex::new(r"(?m)^## \[1\.3\.0\] - \d{4}-\d{2}-\d{2}$").unwrap();
    let release = date
        .replace(
            written
                .split_once("\n## [1.3.0]")
                .map(|(_, rest)| format!("## [1.3.0]{rest}"))
                .expect("a section for 1.3.0")
                .split("\n## [1.2.0]")
                .next()
                .unwrap(),
            "## [1.3.0] - 2026-12-28",
        )
        .trim()
        .to_string();

    let readme = quick_start();
    let sample = Regex::new(r"(?s)```markdown\n(.*?)```")
        .unwrap()
        .captures(&readme)
        .expect("a markdown sample in the quick start")[1]
        .trim()
        .to_string();
    assert_eq!(
        release, sample,
        "the sample in the quick start of README.md is not what the tool writes"
    );
}

/// The commands the quick start tells the reader to run work in a repository
/// that has a commit.
#[cfg(unix)]
#[test]
fn the_quick_start_commands_run() {
    use std::process::Command;

    let readme = quick_start();
    let fence = Regex::new(r"(?s)```bash\n(.*?)```").unwrap();
    let bin_dir = Path::new(env!("CARGO_BIN_EXE_gen-changelog"))
        .parent()
        .unwrap()
        .display()
        .to_string();
    let path = format!("{bin_dir}:{}", std::env::var("PATH").unwrap());

    let mut ran = 0;
    for block in fence.captures_iter(&readme) {
        for line in block[1].lines().filter(|l| l.starts_with("gen-changelog ")) {
            let td = common::repo_with_messages(&["feat: first"]);
            let out = Command::new("bash")
                .args(["-c", line])
                .current_dir(td.path())
                .env("PATH", &path)
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .output()
                .expect("run the command");
            assert!(
                out.status.success(),
                "`{line}` failed: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            ran += 1;
        }
    }
    assert!(ran >= 2, "found only {ran} commands to run");
}
