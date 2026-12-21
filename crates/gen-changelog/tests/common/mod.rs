//! Fixtures shared by the integration tests.

#![allow(dead_code, reason = "each test binary uses some of these")]

use std::{path::Path, process::Command};

use git2::{Oid, Repository, Signature, Time, Tree};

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
