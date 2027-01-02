//! Fixtures shared by the integration tests.

#![allow(dead_code, reason = "each test binary uses some of these")]

use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

use git2::{Oid, Repository, Signature, Time, Tree};
use tempfile::TempDir;

/// Whether `crate_dir` is the unpacked package. Cargo writes `Cargo.toml.orig`
/// into every package, and a checkout of the workspace has none.
pub fn packaged(crate_dir: &Path) -> bool {
    crate_dir.join("Cargo.toml.orig").is_file()
}

/// Whether a test that reads `relative` of the release tooling has to be
/// skipped: the crate is the package, which does not ship the file. In the
/// workspace a missing file is not skipped, so the test fails.
pub fn skip_without(crate_dir: &Path, relative: &str) -> bool {
    packaged(crate_dir) && !crate_dir.join(relative).exists()
}

/// Returns from the test that calls it when `relative`, a file of the release
/// tooling, is not in the package.
#[allow(unused_macros)]
macro_rules! require_in_workspace {
    ($relative:expr) => {
        if common::skip_without(std::path::Path::new(env!("CARGO_MANIFEST_DIR")), $relative) {
            eprintln!("skipped: {} is not in the package", $relative);
            return;
        }
    };
}

/// Commits each `(message, tags)` in turn on top of the last, all with `tree`,
/// `step_secs` apart, and puts an annotated tag for every name in `tags` on it.
pub fn commit_history(repo: &Repository, tree: &Tree, step_secs: i64, history: &[(&str, &[&str])]) {
    let mut parent: Option<Oid> = None;
    for (n, (message, tags)) in history.iter().enumerate() {
        let sig = Signature::new(
            "Test User",
            "test@example.com",
            &Time::new(1_700_000_000 + step_secs * n as i64, 0),
        )
        .unwrap();
        let parents: Vec<_> = parent
            .map(|p| repo.find_commit(p).unwrap())
            .into_iter()
            .collect();
        let refs: Vec<_> = parents.iter().collect();
        let oid = repo
            .commit(Some("HEAD"), &sig, &sig, message, tree, &refs)
            .unwrap();
        parent = Some(oid);
        for name in *tags {
            let obj = repo.find_object(oid, None).unwrap();
            repo.tag(name, &obj, &sig, name, false).unwrap();
        }
    }
}

/// Runs `git` in `dir`, with no configuration but its own identity.
pub fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "Test User")
        .env("GIT_AUTHOR_EMAIL", "test@example.com")
        .env("GIT_COMMITTER_NAME", "Test User")
        .env("GIT_COMMITTER_EMAIL", "test@example.com")
        .status()
        .expect("run git");
    assert!(status.success(), "git {args:?} failed");
}

/// A new repository with one commit for each message, oldest first, and no tags.
pub fn repo_with_messages(messages: &[&str]) -> TempDir {
    let td = TempDir::new().expect("temp dir");
    let repo = Repository::init(td.path()).expect("init");
    let sig = Signature::now("Test User", "test@example.com").unwrap();
    let tree = repo
        .find_tree(repo.index().unwrap().write_tree().unwrap())
        .unwrap();
    let mut parent = None;
    for message in messages {
        let parents: Vec<_> = parent.iter().collect();
        let oid = repo
            .commit(Some("HEAD"), &sig, &sig, message, &tree, &parents)
            .unwrap();
        parent = Some(repo.find_commit(oid).unwrap());
    }
    td
}

/// Runs `generate --no-save --show` on the repository in `dir`, with `args`.
pub fn generate(dir: &TempDir, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gen-changelog"))
        .args(["generate", "--no-save", "--show", "--repository-dir"])
        .arg(dir.path())
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("run gen-changelog")
}

/// The configuration file the tool writes, with `edit` applied to its text.
pub fn config_file(dir: &TempDir, edit: impl Fn(&str) -> String) -> String {
    let path = dir.path().join("custom.toml");
    let saved = Command::new(env!("CARGO_BIN_EXE_gen-changelog"))
        .args(["config", "--save", "--file"])
        .arg(&path)
        .output()
        .expect("run gen-changelog config");
    assert!(saved.status.success());
    let text = fs::read_to_string(&path).expect("read config");
    fs::write(&path, edit(&text)).expect("write config");

    path.to_str().unwrap().to_string()
}

/// The text with the list of `key` replaced by `list`, a TOML array, whether
/// the file writes the list on one line or on several.
pub fn with_list(text: &str, key: &str, list: &str) -> String {
    let start = text
        .find(&format!("{key} = ["))
        .unwrap_or_else(|| panic!("the file has no `{key}`:\n{text}"));
    let open = start + key.len() + 3;
    let line_end = text[open..].find('\n').map_or(text.len(), |n| open + n);
    let end = match text[open..line_end].find(']') {
        // the list is on one line
        Some(close) => open + close + 1,
        None => open + text[open..].find("\n]").expect("end of the list") + 2,
    };

    format!("{}{key} = {list}{}", &text[..start], &text[end..])
}

/// The text with `dependency-scopes` set to `deps` alone.
pub fn with_scopes(text: &str) -> String {
    with_list(text, "dependency-scopes", r#"["deps"]"#)
}

/// The text after the line that is `heading`, which must be a whole line
/// outside a fenced code block. `name` is the document, for the message.
pub fn after_heading<'a>(name: &str, doc: &'a str, heading: &str) -> &'a str {
    let mut fenced = false;
    let mut offset = 0;
    for line in doc.split_inclusive('\n') {
        offset += line.len();
        if line.starts_with("```") {
            fenced = !fenced;
        } else if !fenced && line.trim_end() == heading {
            return &doc[offset..];
        }
    }
    panic!("{name} has no line `{heading}`");
}

/// The text from `heading` to the next heading of the same or a higher level.
/// A line inside a fenced code block is never a heading.
pub fn section<'a>(name: &str, doc: &'a str, heading: &str) -> &'a str {
    let level = heading.chars().take_while(|c| *c == '#').count();
    let rest = after_heading(name, doc, heading);
    let mut fenced = false;
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        if line.starts_with("```") {
            fenced = !fenced;
        } else if !fenced {
            let hashes = line.chars().take_while(|c| *c == '#').count();
            if (1..=level).contains(&hashes) && line[hashes..].starts_with(' ') {
                break;
            }
        }
        offset += line.len();
    }
    &rest[..offset]
}
