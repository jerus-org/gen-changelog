//! The command line works in a repository that has no GitHub remote.

use std::process::Command;

use git2::{Repository, Signature};
use tempfile::TempDir;

fn repo(remote: Option<&str>) -> TempDir {
    let td = TempDir::new().expect("temp dir");
    let repo = Repository::init(td.path()).expect("init");
    if let Some(url) = remote {
        repo.remote("origin", url).expect("remote");
    }
    let sig = Signature::now("Test User", "test@example.com").unwrap();
    let tree = repo
        .find_tree(repo.index().unwrap().write_tree().unwrap())
        .unwrap();
    repo.commit(Some("HEAD"), &sig, &sig, "feat: add a thing", &tree, &[])
        .unwrap();
    td
}

fn generate(dir: &TempDir) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_gen-changelog"))
        .args(["generate", "--no-save", "--show", "--repository-dir"])
        .arg(dir.path())
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("run gen-changelog")
}

#[test]
fn generate_succeeds_without_a_remote() {
    let out = generate(&repo(None));
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);

    assert!(out.status.success(), "stderr: {stderr}");
    assert!(!stderr.contains("panicked"), "stderr: {stderr}");
    assert!(stdout.contains(" - feat: add a thing"), "stdout: {stdout}");
}

#[test]
fn generate_succeeds_with_a_gitlab_remote() {
    let out = generate(&repo(Some("https://gitlab.com/example/project.git")));
    let stderr = String::from_utf8_lossy(&out.stderr);

    assert!(out.status.success(), "stderr: {stderr}");
    assert!(!stderr.contains("panicked"), "stderr: {stderr}");
}
