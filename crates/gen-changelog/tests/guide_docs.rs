//! The guide describes what the tool does, so these checks run the tool: the
//! examples of the gitmoji prefix show what it writes, and the table of
//! headings names every heading a default run can publish.

use std::{collections::BTreeSet, fs, path::Path, process::Command};

use git2::Repository;
use lazy_regex::regex::Regex;
use tempfile::TempDir;

mod common;
use common::{commit_history, generate, section};

fn guide() -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/guide.md"))
        .expect("read docs/guide.md")
}

/// The commits of the gitmoji example, oldest first, with the tags on them.
const HISTORY: [(&str, &[&str]); 5] = [
    ("chore: start", &["v1.0.0"]),
    ("✨ feat: add the export command", &[]),
    (":bug: fix(cache): stop the cache growing", &[]),
    ("♻️ refactor: tidy the export code", &[]),
    ("🐛 add a thing with no type", &[]),
];

/// The two examples, as the guide gives them: the options and the output.
const EXAMPLES: [&[&str]; 2] = [
    &[],
    &["--entry-prefix", "none", "--include-unrecognised-commits"],
];

fn gitmoji_section(guide: &str) -> &str {
    section("docs/guide.md", guide, "### Gitmoji")
}

#[test]
fn the_gitmoji_example_lists_its_commits() {
    let guide = guide();
    let text = gitmoji_section(&guide);
    for (message, _) in HISTORY {
        assert!(
            text.lines().any(|line| line == message),
            "the gitmoji example does not list the commit `{message}`"
        );
    }
    let tag = HISTORY[0].1[0];
    assert!(
        text.contains(&format!("the first of them tagged `{tag}`")),
        "the gitmoji example does not say that its first commit is tagged `{tag}`"
    );
}

/// The section of the release the example writes, with the date of the run,
/// which is today, put back to the one the guide shows.
fn written(options: &[&str]) -> String {
    let td = TempDir::new().unwrap();
    let repo = Repository::init(td.path()).unwrap();
    let tree = repo
        .find_tree(repo.index().unwrap().write_tree().unwrap())
        .unwrap();
    commit_history(&repo, &tree, 60, &HISTORY);

    let mut args = vec!["--next-version", "1.1.0"];
    args.extend_from_slice(options);
    let out = generate(&td, &args);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    let release = text
        .split_once("\n## [1.1.0]")
        .map(|(_, rest)| format!("## [1.1.0]{rest}"))
        .expect("a section for 1.1.0");
    let release = release.split("\n## [1.0.0]").next().unwrap();
    Regex::new(r"(?m)^## \[1\.1\.0\] - \d{4}-\d{2}-\d{2}$")
        .unwrap()
        .replace(release, "## [1.1.0] - 2026-12-30")
        .trim()
        .to_string()
}

#[test]
fn the_gitmoji_output_is_what_the_tool_writes() {
    let guide = guide();
    let samples: Vec<String> = Regex::new(r"(?s)```markdown\n(.*?)```")
        .unwrap()
        .captures_iter(gitmoji_section(&guide))
        .map(|c| c[1].trim().to_string())
        .collect();
    assert_eq!(
        EXAMPLES.len(),
        samples.len(),
        "the gitmoji section has {} markdown samples",
        samples.len()
    );
    for (options, sample) in EXAMPLES.iter().zip(samples) {
        assert_eq!(
            written(options),
            sample,
            "a sample in the gitmoji section is not what the tool writes with {options:?}"
        );
    }
}

/// The headings in the first column of the table that says how to get each.
fn table_headings(guide: &str) -> BTreeSet<String> {
    section(
        "docs/guide.md",
        guide,
        "### Which heading, and how to get it",
    )
    .lines()
    .filter(|l| l.starts_with('|'))
    .filter_map(|l| l.split('|').nth(1))
    .map(|cell| cell.trim().to_string())
    .filter(|cell| !cell.is_empty() && cell != "Heading" && !cell.starts_with('-'))
    .collect()
}

/// A default run can publish Breaking Changes, `Security` (which the tool adds
/// itself) and every group that the default configuration publishes.
#[test]
fn the_table_names_every_heading_a_default_run_can_publish() {
    let out = Command::new(env!("CARGO_BIN_EXE_gen-changelog"))
        .args(["config", "--show"])
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("run gen-changelog");
    let config: toml::Table =
        toml::from_str(&String::from_utf8(out.stdout).unwrap()).expect("the configuration is TOML");

    let mut expected: BTreeSet<String> = ["Breaking Changes", "Security"]
        .map(String::from)
        .into_iter()
        .collect();
    for (name, group) in config["groups"].as_table().expect("groups") {
        if group["publish"].as_bool() == Some(true) {
            expected.insert(name.clone());
        }
    }
    assert_eq!(
        expected,
        table_headings(&guide()),
        "the table in the guide does not list the headings a default run publishes"
    );
}

/// The `[headings]` entry of the guide's list of configuration keys.
fn headings_key(guide: &str) -> String {
    guide
        .lines()
        .find(|line| line.starts_with("- `[headings]`"))
        .expect("the guide lists the `[headings]` key")
        .to_string()
}

#[test]
fn a_headings_table_publishes_only_the_groups_it_names_in_its_order() {
    let td = TempDir::new().unwrap();
    let repo = Repository::init(td.path()).unwrap();
    let tree = repo
        .find_tree(repo.index().unwrap().write_tree().unwrap())
        .unwrap();
    commit_history(&repo, &tree, 60, &HISTORY);
    let file = td.path().join("headings.toml");
    fs::write(&file, "[headings]\nFixed = 1\nAdded = 2\n").unwrap();

    let out = generate(
        &td,
        &["--next-version", "1.1.0", "-c", file.to_str().unwrap()],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    let release = text
        .split_once("\n## [1.1.0]")
        .and_then(|(_, rest)| rest.split("\n## [1.0.0]").next())
        .expect("a section for 1.1.0");
    let headings: Vec<_> = release.lines().filter(|l| l.starts_with("### ")).collect();
    assert_eq!(
        headings,
        ["### Fixed", "### Added"],
        "the refactor commit has a group that the table does not name"
    );
}

#[test]
fn the_guide_says_that_the_headings_table_also_chooses_the_groups() {
    let key = headings_key(&guide());
    assert!(
        key.contains("only the groups it names") && key.contains("in that order"),
        "the guide does not say that `[headings]` limits the groups as well as ordering them: {key}"
    );
}
