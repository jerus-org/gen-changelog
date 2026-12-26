//! A commit with one of the `dependency-scopes` of the configuration file is
//! listed under `Dependencies`.

mod common;
use common::{config_file, generate, repo_with_messages, with_list, with_scopes};

const HISTORY: [&str; 7] = [
    "feat: add a thing",
    "fix(deps): update rust crate clap to 4.6.7",
    "build(deps-dev): bump vitest from 1.0.0 to 1.0.1",
    "chore(deps): lock file maintenance",
    "dependency: bump the toolchain",
    "fix(deps): bump crossbeam-epoch (RUSTSEC-2026-0204)",
    "fix: an ordinary fix",
];

/// The lines listed under `heading`.
fn under(markdown: &str, heading: &str) -> String {
    let Some(start) = markdown.find(&format!("### {heading}\n")) else {
        return String::new();
    };
    let rest = &markdown[start + 4..];
    let end = rest.find("### ").unwrap_or(rest.len());
    rest[..end].to_string()
}

#[test]
fn the_default_file_has_the_default_scopes_and_the_dependencies_group() {
    let dir = repo_with_messages(&HISTORY);

    let path = config_file(&dir, str::to_string);

    let text = std::fs::read_to_string(path).unwrap();
    let scopes = &text[text.find("dependency-scopes").expect("the key")..];
    let scopes = &scopes[..scopes.find("]").expect("the list")];
    assert!(scopes.contains("deps"), "{text}");
    assert!(scopes.contains("deps-dev"), "{text}");
    assert!(text.contains("[groups.Dependencies]"), "{text}");
}

#[test]
fn by_default_the_deps_and_deps_dev_updates_are_listed_under_dependencies() {
    let out = generate(&repo_with_messages(&HISTORY), &[]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(out.status.success());
    let deps = under(&stdout, "Dependencies");
    assert!(deps.contains("clap 4.6.7"), "{stdout}");
    assert!(deps.contains("vitest 1.0.1"), "{stdout}");
    assert!(deps.contains("dependency: bump the toolchain"), "{stdout}");
    assert!(!under(&stdout, "Fixed").contains("clap"), "{stdout}");
    assert!(
        !under(&stdout, "Security").contains("toolchain"),
        "{stdout}"
    );
}

#[test]
fn an_empty_list_of_scopes_keeps_the_updates_in_their_own_groups() {
    let dir = repo_with_messages(&HISTORY);
    let path = config_file(&dir, |text| with_list(text, "dependency-scopes", "[]"));

    let out = generate(&dir, &["--config-file", &path]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        under(&stdout, "Fixed").contains("rust crate clap"),
        "{stdout}"
    );
    assert!(!under(&stdout, "Dependencies").contains("clap"), "{stdout}");
}

/// A list written on one line is read like one on several.
#[test]
fn a_list_on_one_line_is_read_like_one_on_several() {
    let dir = repo_with_messages(&HISTORY);
    let path = config_file(&dir, |text| {
        let one_line = with_list(text, "dependency-scopes", r#"["deps-dev"]"#);
        let again = with_list(&one_line, "dependency-scopes", r#"["deps-dev"]"#);
        // replacing a list on one line leaves the keys after it alone
        assert_eq!(one_line, again);
        assert!(again.contains("dependency-collapse = ["), "{again}");
        again
    });

    let out = generate(&dir, &["--config-file", &path]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        under(&stdout, "Dependencies").contains("bump vitest from 1.0.0 to 1.0.1"),
        "{stdout}"
    );
    assert!(
        under(&stdout, "Fixed").contains("rust crate clap"),
        "{stdout}"
    );
}

#[test]
fn a_file_without_the_key_has_the_default_scopes() {
    let dir = repo_with_messages(&HISTORY);
    let path = config_file(&dir, |text| {
        let start = text.find("dependency-scopes").unwrap();
        let end = start + text[start..].find("]\n").unwrap() + 2;
        format!("{}{}", &text[..start], &text[end..])
    });

    let out = generate(&dir, &["--config-file", &path]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        under(&stdout, "Dependencies").contains("clap 4.6.7"),
        "{stdout}"
    );
}

#[test]
fn the_scopes_of_the_file_list_the_updates_under_dependencies() {
    let dir = repo_with_messages(&HISTORY);
    let path = config_file(&dir, with_scopes);

    let out = generate(&dir, &["--config-file", &path]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let deps = under(&stdout, "Dependencies");
    assert!(deps.contains("clap 4.6.7"), "{stdout}");
    assert!(deps.contains("lock file maintenance"), "{stdout}");
    assert!(deps.contains("bump the toolchain"), "{stdout}");
    assert!(
        under(&stdout, "Security").contains("crossbeam-epoch"),
        "{stdout}"
    );
    assert!(
        !under(&stdout, "Fixed").contains("rust crate clap"),
        "{stdout}"
    );
}

#[test]
fn a_file_written_before_the_group_existed_still_gets_it() {
    let dir = repo_with_messages(&HISTORY);
    let path = config_file(&dir, |text| {
        let scoped = with_scopes(text);
        let a = scoped
            .find("[groups.Dependencies]")
            .expect("Dependencies table");
        let b = a + scoped[a..].find("\n\n").expect("end of the table") + 2;
        let without_table = format!("{}{}", &scoped[..a], &scoped[b..]);
        let without_heading = without_table.replace("Dependencies = 6\n", "");
        assert_ne!(without_table, without_heading, "no Dependencies heading");
        without_heading
    });

    let out = generate(&dir, &["--config-file", &path]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        under(&stdout, "Dependencies").contains("clap 4.6.7"),
        "{stdout}"
    );
}

/// A file written before the group and the key existed has neither, and still
/// lists the updates under `Dependencies`.
#[test]
fn a_file_written_before_the_group_and_the_key_existed_gets_both() {
    let dir = repo_with_messages(&HISTORY);
    let path = config_file(&dir, |text| {
        let a = text
            .find("[groups.Dependencies]")
            .expect("Dependencies table");
        let b = a + text[a..].find("\n\n").expect("end of the table") + 2;
        let without_table = format!("{}{}", &text[..a], &text[b..]);
        let without_heading = without_table.replace("Dependencies = 6\n", "");
        assert_ne!(without_table, without_heading, "no Dependencies heading");
        let start = without_heading.find("dependency-scopes").expect("the key");
        let end = start + without_heading[start..].find("]\n").expect("the list") + 2;
        format!("{}{}", &without_heading[..start], &without_heading[end..])
    });

    let out = generate(&dir, &["--config-file", &path]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let deps = under(&stdout, "Dependencies");
    assert!(deps.contains("clap 4.6.7"), "{stdout}");
    assert!(deps.contains("vitest 1.0.1"), "{stdout}");
}

#[test]
fn removing_the_dependencies_group_keeps_the_updates_in_their_own_groups() {
    let dir = repo_with_messages(&HISTORY);
    let path = config_file(&dir, with_scopes);

    let out = generate(
        &dir,
        &["--config-file", &path, "--remove-groups", "dependencies"],
    );
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(out.status.success());
    assert!(!stdout.contains("### Dependencies"), "{stdout}");
    assert!(
        under(&stdout, "Fixed").contains("rust crate clap"),
        "{stdout}"
    );
}

#[test]
fn a_file_that_keeps_the_dependency_type_under_security_keeps_it_there() {
    let dir = repo_with_messages(&HISTORY);
    let path = config_file(&dir, |text| {
        let scoped = with_scopes(text);
        let a = scoped
            .find("[groups.Dependencies]")
            .expect("Dependencies table");
        let b = a + scoped[a..].find("\n\n").expect("end of the table") + 2;
        let without_table = format!("{}{}", &scoped[..a], &scoped[b..]);
        let without_heading = without_table.replace("Dependencies = 6\n", "");
        assert_ne!(without_table, without_heading, "no Dependencies heading");
        let moved = without_heading.replace(
            r#"cc-types = ["security"]"#,
            r#"cc-types = ["security", "dependency"]"#,
        );
        assert_ne!(without_heading, moved, "no Security cc-types");
        moved
    });

    let out = generate(&dir, &["--config-file", &path]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        under(&stdout, "Dependencies").contains("clap 4.6.7"),
        "{stdout}"
    );
    assert!(
        under(&stdout, "Security").contains("dependency: bump the toolchain"),
        "{stdout}"
    );
    assert!(
        !under(&stdout, "Dependencies").contains("toolchain"),
        "{stdout}"
    );
}
