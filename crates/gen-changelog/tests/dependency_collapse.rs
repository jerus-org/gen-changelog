//! The updates of a release under `Dependencies` are listed once per crate,
//! unless the configuration file turns the rule off.

mod common;
use common::{config_file, generate, repo_with_messages};

const HISTORY: [&str; 6] = [
    "fix(deps): update rust crate clap to 4.6.6",
    "fix(deps): update rust crate uuid to 1.29.0",
    "fix(deps): update rust crate clap to 4.6.7",
    "chore(deps): lock file maintenance",
    "fix: an ordinary fix",
    "chore(deps): lock file maintenance",
];

/// The text of `edit`, with the list of `dependency-collapse` replaced by `list`.
fn with_collapse(text: &str, list: &str) -> String {
    let start = text
        .find("dependency-collapse = [")
        .expect("the file has the key");
    let end = start + text[start..].find("\n]\n").expect("end of the list") + 3;

    format!(
        "{}dependency-collapse = {list}\n{}",
        &text[..start],
        &text[end..]
    )
}

fn with_scopes(text: &str) -> String {
    let edited = text.replace("dependency-scopes = []", r#"dependency-scopes = ["deps"]"#);
    assert_ne!(text, edited, "the default file has no dependency-scopes");
    edited
}

#[test]
fn the_default_file_has_the_patterns_for_renovate_and_dependabot() {
    let dir = repo_with_messages(&HISTORY);

    let path = config_file(&dir, str::to_string);

    let text = std::fs::read_to_string(path).unwrap();
    assert!(text.contains("dependency-collapse = ["), "{text}");
    assert!(text.contains("update (?:[a-z]+ ){1,2}"), "{text}");
    assert!(text.contains(": bump (?P<crate>"), "{text}");
}

#[test]
fn by_default_the_updates_of_a_release_are_one_line() {
    let dir = repo_with_messages(&HISTORY);
    let path = config_file(&dir, with_scopes);

    let out = generate(&dir, &["--config-file", &path]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let line = stdout
        .lines()
        .find(|l| l.starts_with(" - Updated dependencies:"))
        .unwrap_or_else(|| panic!("no combined line in:\n{stdout}"));
    assert_eq!(1, line.matches("clap").count(), "{line}");
    assert_eq!(1, line.matches("uuid 1.29.0").count(), "{line}");
    assert_eq!(1, line.matches("lock file maintenance").count(), "{line}");
    assert_eq!(
        1,
        stdout.matches("Updated dependencies").count(),
        "{stdout}"
    );
    assert!(stdout.contains("an ordinary fix"), "{stdout}");
}

#[test]
fn an_empty_list_lists_every_update() {
    let dir = repo_with_messages(&HISTORY);
    let path = config_file(&dir, |text| with_collapse(&with_scopes(text), "[]"));

    let out = generate(&dir, &["--config-file", &path]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!stdout.contains("Updated dependencies"), "{stdout}");
    assert!(stdout.contains("clap to 4.6.6"), "{stdout}");
    assert!(stdout.contains("clap to 4.6.7"), "{stdout}");
}

#[test]
fn a_file_without_the_key_has_the_default_patterns() {
    let dir = repo_with_messages(&HISTORY);
    let path = config_file(&dir, |text| {
        let scoped = with_scopes(text);
        let start = scoped.find("dependency-collapse = [").unwrap();
        let end = start + scoped[start..].find("\n]\n").unwrap() + 3;
        format!("{}{}", &scoped[..start], &scoped[end..])
    });

    let out = generate(&dir, &["--config-file", &path]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(stdout.contains("Updated dependencies"), "{stdout}");
}

#[test]
fn the_patterns_of_the_file_replace_the_defaults() {
    let dir = repo_with_messages(&HISTORY);
    let path = config_file(&dir, |text| {
        with_collapse(
            &with_scopes(text),
            r#"['^\w+\(deps\): (?P<crate>lock file maintenance)$']"#,
        )
    });

    let out = generate(&dir, &["--config-file", &path]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(stdout.contains("clap to 4.6.6"), "{stdout}");
    assert!(stdout.contains("clap to 4.6.7"), "{stdout}");
}

#[test]
fn a_pattern_without_a_crate_group_stops_the_run() {
    let dir = repo_with_messages(&HISTORY);
    let path = config_file(&dir, |text| {
        with_collapse(&with_scopes(text), r#"['^update (\S+)$']"#)
    });

    let out = generate(&dir, &["--config-file", &path]);
    let stderr = String::from_utf8_lossy(&out.stderr);

    assert!(!out.status.success());
    assert!(stderr.contains("^update (\\S+)$"), "{stderr}");
    assert!(stderr.contains("no group named `crate`"), "{stderr}");
}
