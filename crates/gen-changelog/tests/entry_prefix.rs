//! An entry shows the `type(scope):` prefix of its commit as `entry-prefix`
//! says, and the entries under Breaking Changes always keep the full subject.

mod common;
use common::{config_file, generate, repo_with_messages};

const HISTORY: [&str; 6] = [
    "feat(cli): add a flag",
    "fix: an ordinary fix",
    "fix(cli)!: drop a flag\n\nBREAKING CHANGE: it is gone",
    "fix(deps): update rust crate clap to 4.6.7",
    "fix(deps): update rust crate uuid to 1.29.0",
    "fix(parser): handle a case",
];

fn with_prefix(text: &str, value: &str) -> String {
    let edited = text.replace(
        r#"entry-prefix = "full""#,
        &format!(r#"entry-prefix = "{value}""#),
    );
    assert_ne!(text, edited, "the default file has no entry-prefix");
    edited
}

#[test]
fn the_default_file_has_the_full_prefix_and_a_comment() {
    let dir = repo_with_messages(&HISTORY);

    let path = config_file(&dir, str::to_string);

    let text = std::fs::read_to_string(path).unwrap();
    assert!(text.contains(r#"entry-prefix = "full""#), "{text}");
    assert!(text.contains("# What an entry shows of the"), "{text}");
}

#[test]
fn by_default_the_subject_is_as_written() {
    let out = generate(&repo_with_messages(&HISTORY), &[]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(out.status.success());
    assert!(stdout.contains(" - feat(cli): add a flag\n"), "{stdout}");
    assert!(stdout.contains(" - fix: an ordinary fix\n"), "{stdout}");
}

#[test]
fn scope_keeps_the_scope_and_none_keeps_the_description() {
    for (value, added, fixed) in [
        (
            "scope",
            " - cli: add a flag\n",
            " - parser: handle a case\n",
        ),
        ("none", " - add a flag\n", " - handle a case\n"),
    ] {
        let out = generate(&repo_with_messages(&HISTORY), &["--entry-prefix", value]);
        let stdout = String::from_utf8_lossy(&out.stdout);

        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(stdout.contains(added), "{value}: {stdout}");
        assert!(stdout.contains(fixed), "{value}: {stdout}");
        assert!(stdout.contains(" - an ordinary fix\n"), "{value}: {stdout}");
        assert!(
            stdout.contains(" - fix(cli)!: drop a flag\n   it is gone\n"),
            "{value}: {stdout}"
        );
    }
}

#[test]
fn the_file_sets_the_prefix_and_the_flag_overrides_it() {
    let dir = repo_with_messages(&HISTORY);
    let path = config_file(&dir, |text| with_prefix(text, "none"));

    let from_file = generate(&dir, &["--config-file", &path]);
    let overridden = generate(&dir, &["--config-file", &path, "--entry-prefix", "full"]);

    let from_file = String::from_utf8_lossy(&from_file.stdout);
    let overridden = String::from_utf8_lossy(&overridden.stdout);
    assert!(from_file.contains(" - add a flag\n"), "{from_file}");
    assert!(
        overridden.contains(" - feat(cli): add a flag\n"),
        "{overridden}"
    );
}

#[test]
fn the_combined_dependency_line_has_no_prefix_and_the_updates_are_still_recognised() {
    let dir = repo_with_messages(&HISTORY);
    let path = config_file(&dir, |text| {
        let scoped = text.replace("dependency-scopes = []", r#"dependency-scopes = ["deps"]"#);
        assert_ne!(text, scoped);
        with_prefix(&scoped, "none")
    });

    let out = generate(&dir, &["--config-file", &path]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        stdout.contains(" - Updated dependencies: uuid 1.29.0, clap 4.6.7\n")
            || stdout.contains(" - Updated dependencies: clap 4.6.7, uuid 1.29.0\n"),
        "{stdout}"
    );
}

#[test]
fn a_flag_value_that_is_not_allowed_names_the_allowed_values() {
    let out = generate(&repo_with_messages(&HISTORY), &["--entry-prefix", "short"]);
    let stderr = String::from_utf8_lossy(&out.stderr);

    assert!(!out.status.success());
    assert!(stderr.contains("short"), "{stderr}");
    for value in ["full", "scope", "none"] {
        assert!(stderr.contains(value), "{stderr}");
    }
}

#[test]
fn a_file_value_that_is_not_allowed_names_the_allowed_values() {
    let dir = repo_with_messages(&HISTORY);
    let path = config_file(&dir, |text| with_prefix(text, "short"));

    let out = generate(&dir, &["--config-file", &path]);
    let stderr = String::from_utf8_lossy(&out.stderr);

    assert!(!out.status.success());
    assert!(stderr.contains("short"), "{stderr}");
    for value in ["full", "scope", "none"] {
        assert!(stderr.contains(value), "{stderr}");
    }
}

#[test]
fn miscellaneous_keeps_the_full_subject() {
    let out = generate(
        &repo_with_messages(&["wip(cli): half done", "fix(cli): add a flag"]),
        &["--entry-prefix", "none", "--include-unrecognised-commits"],
    );
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(stdout.contains(" - wip(cli): half done\n"), "{stdout}");
    assert!(stdout.contains(" - add a flag\n"), "{stdout}");
}
