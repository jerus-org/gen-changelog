//! A commit with one of the `dependency-scopes` of the configuration file is
//! listed under `Dependencies`.

mod common;
use common::{config_file, generate, repo_with_messages};

const HISTORY: [&str; 6] = [
    "feat: add a thing",
    "fix(deps): update rust crate clap to 4.6.7",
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

fn with_scopes(text: &str) -> String {
    let edited = text.replace("dependency-scopes = []", r#"dependency-scopes = ["deps"]"#);
    assert_ne!(text, edited, "the default file has no dependency-scopes");
    edited
}

#[test]
fn the_default_file_has_no_scopes_and_the_dependencies_group() {
    let dir = repo_with_messages(&HISTORY);

    let path = config_file(&dir, str::to_string);

    let text = std::fs::read_to_string(path).unwrap();
    assert!(text.contains("dependency-scopes = []"), "{text}");
    assert!(text.contains("[groups.Dependencies]"), "{text}");
}

#[test]
fn by_default_no_scope_chooses_a_group_and_the_dependency_type_is_listed() {
    let out = generate(&repo_with_messages(&HISTORY), &[]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(out.status.success());
    assert!(
        under(&stdout, "Fixed").contains("rust crate clap"),
        "{stdout}"
    );
    assert!(
        under(&stdout, "Dependencies").contains("dependency: bump the toolchain"),
        "{stdout}"
    );
    assert!(
        !under(&stdout, "Security").contains("toolchain"),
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
    assert!(deps.contains("rust crate clap"), "{stdout}");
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
        under(&stdout, "Dependencies").contains("rust crate clap"),
        "{stdout}"
    );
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
        under(&stdout, "Dependencies").contains("rust crate clap"),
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
