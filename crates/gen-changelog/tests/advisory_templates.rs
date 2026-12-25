//! A commit that names an advisory is listed under `Security`, as the
//! `advisory-templates` of the configuration file say.

use std::{fs, process::Command};

use tempfile::TempDir;

mod common;
use common::generate;

const HISTORY: [&str; 4] = [
    "feat: add a thing",
    "fix(deps): bump crossbeam-epoch (RUSTSEC-2026-0204)",
    "fix: an ordinary fix",
    "fix: close OSV-2026-77",
];

fn repo() -> TempDir {
    common::repo_with_messages(&HISTORY)
}

/// The configuration file the tool writes, with `edit` applied to its text.
fn config_file(dir: &TempDir, edit: impl Fn(&str) -> String) -> String {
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

/// The lines listed under `heading`.
fn under(markdown: &str, heading: &str) -> String {
    let Some(start) = markdown.find(&format!("### {heading}")) else {
        return String::new();
    };
    let rest = &markdown[start + 4..];
    let end = rest.find("### ").unwrap_or(rest.len());
    rest[..end].to_string()
}

#[test]
fn the_configuration_file_the_tool_writes_has_the_default_templates() {
    let dir = repo();

    let path = config_file(&dir, str::to_string);

    let text = fs::read_to_string(path).unwrap();
    assert!(text.contains("advisory-templates"), "{text}");
    assert!(text.contains("RUSTSEC-"), "{text}");
}

#[test]
fn a_commit_that_names_an_advisory_is_listed_under_security_by_default() {
    let out = generate(&repo(), &[]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(out.status.success());
    assert!(
        under(&stdout, "Security").contains("crossbeam-epoch"),
        "{stdout}"
    );
    assert!(
        !under(&stdout, "Fixed").contains("crossbeam-epoch"),
        "{stdout}"
    );
    assert!(
        under(&stdout, "Fixed").contains("an ordinary fix"),
        "{stdout}"
    );
    assert!(under(&stdout, "Fixed").contains("OSV-2026-77"), "{stdout}");
}

#[test]
fn a_template_added_to_the_file_extends_the_defaults() {
    let dir = repo();
    let path = config_file(&dir, |text| {
        text.replace(
            "advisory-templates = [",
            "advisory-templates = [\n    'OSV-\\d{4}-\\d+',",
        )
    });

    let out = generate(&dir, &["--config-file", &path]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        under(&stdout, "Security").contains("crossbeam-epoch"),
        "{stdout}"
    );
    assert!(
        under(&stdout, "Security").contains("OSV-2026-77"),
        "{stdout}"
    );
}

#[test]
fn an_empty_list_turns_the_rule_off() {
    let dir = repo();
    let path = config_file(&dir, |text| {
        let start = text.find("advisory-templates").unwrap();
        let end = start + text[start..].find("\n]").unwrap() + 2;
        format!("{}advisory-templates = []{}", &text[..start], &text[end..])
    });

    let out = generate(&dir, &["--config-file", &path]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(out.status.success());
    assert!(!stdout.contains("### Security"), "{stdout}");
    assert!(
        under(&stdout, "Fixed").contains("crossbeam-epoch"),
        "{stdout}"
    );
}

#[test]
fn a_template_that_is_not_a_regular_expression_stops_the_run() {
    let dir = repo();
    let path = config_file(&dir, |text| {
        text.replace(
            "advisory-templates = [",
            "advisory-templates = [\n    'RUSTSEC-(',",
        )
    });

    let out = generate(&dir, &["--config-file", &path]);
    let stderr = String::from_utf8_lossy(&out.stderr);

    assert!(!out.status.success());
    assert!(stderr.contains("RUSTSEC-("), "{stderr}");
    assert!(
        stderr.contains("not a valid regular expression"),
        "{stderr}"
    );
}

#[test]
fn removing_the_security_group_keeps_the_commit_in_its_own_group() {
    let out = generate(&repo(), &["--remove-groups", "security"]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(out.status.success());
    assert!(!stdout.contains("### Security"), "{stdout}");
    assert!(
        under(&stdout, "Fixed").contains("crossbeam-epoch"),
        "{stdout}"
    );
}

#[test]
fn the_reason_of_a_security_footer_is_printed_under_the_entry() {
    let dir = common::repo_with_messages(&[
        "feat: add a thing",
        "chore(deny): accept RUSTSEC-2026-0001\n\nA long account that is not printed.\n\nSecurity: dev dependency only,\nnot reachable from the tool",
        "fix: an ordinary fix\n\nSecurity: not about an advisory",
    ]);

    let out = generate(&dir, &[]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(out.status.success());
    let security = under(&stdout, "Security");
    assert!(
        security.contains(
            " - chore(deny): accept RUSTSEC-2026-0001\n   dev dependency only,\n   not reachable from the tool\n"
        ),
        "{stdout}"
    );
    assert!(!stdout.contains("A long account"), "{stdout}");
    assert!(!stdout.contains("not about an advisory"), "{stdout}");
}
