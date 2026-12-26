//! A `Removed:` or `Deprecated:` footer lists a commit under that heading,
//! whatever its type, and a breaking commit stays under `Breaking Changes`.

mod common;
use common::{config_file, generate, repo_with_messages};

const HISTORY: [&str; 9] = [
    "feat: add --new",
    "refactor: drop the old flag\n\nRemoved: `--old`, use `--new`",
    "fix: warn about --mid\n\nDeprecated: `--mid` goes in 1.0",
    "feat!: drop the alias\n\nRemoved: `--alias`\n\nBREAKING CHANGE: `--alias` is gone",
    "fix: an ordinary fix",
    "refactor: tidy",
    "chore(deps): bump foo from 1.0 to 2.0\n\nRelease notes\n\nRemoved: legacy API",
    "fix: tidy imports\n\nCleanups:\nRemoved: unused import\nAdded: nothing",
    "fix: swap the flags\n\nRemoved:x",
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

/// The configuration file as an older version saved it: no `Deprecated` or
/// `Removed` group, and no heading for either.
fn before_the_groups(text: &str) -> String {
    text.split("\n\n")
        .filter(|block| {
            !block.starts_with("[groups.Deprecated]") && !block.starts_with("[groups.Removed]")
        })
        .map(|block| {
            block
                .lines()
                .filter(|l| !l.starts_with("Deprecated = ") && !l.starts_with("Removed = "))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

#[test]
fn the_footers_list_the_commits_under_their_headings_by_default() {
    let out = generate(&repo_with_messages(&HISTORY), &[]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(out.status.success());
    assert!(
        under(&stdout, "Removed").contains("drop the old flag\n   `--old`, use `--new`"),
        "{stdout}"
    );
    assert!(
        under(&stdout, "Deprecated").contains("warn about --mid\n   `--mid` goes in 1.0"),
        "{stdout}"
    );
    assert!(!under(&stdout, "Fixed").contains("--mid"), "{stdout}");
}

#[test]
fn a_breaking_removal_stays_under_breaking_changes_only() {
    let out = generate(&repo_with_messages(&HISTORY), &[]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(
        under(&stdout, "Breaking Changes").contains("drop the alias\n   `--alias` is gone"),
        "{stdout}"
    );
    assert!(!under(&stdout, "Removed").contains("alias"), "{stdout}");
}

#[test]
fn remove_groups_discards_the_group_and_keeps_the_commit_in_its_own() {
    let out = generate(
        &repo_with_messages(&HISTORY),
        &["--remove-groups", "removed"],
    );
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(out.status.success());
    assert!(!stdout.contains("### Removed"), "{stdout}");
    assert!(
        under(&stdout, "Changed").contains("drop the old flag"),
        "{stdout}"
    );
    assert!(stdout.contains("### Deprecated"), "{stdout}");
}

#[test]
fn the_default_file_has_the_groups_and_their_headings() {
    let dir = repo_with_messages(&HISTORY);

    let path = config_file(&dir, str::to_string);

    let text = std::fs::read_to_string(path).unwrap();
    assert!(text.contains("[groups.Deprecated]"), "{text}");
    assert!(text.contains("[groups.Removed]"), "{text}");
    assert!(text.contains("\nDeprecated = "), "{text}");
    assert!(text.contains("\nRemoved = "), "{text}");
}

#[test]
fn a_file_written_before_the_groups_existed_gets_them() {
    let dir = repo_with_messages(&HISTORY);
    let path = config_file(&dir, before_the_groups);
    let old = std::fs::read_to_string(&path).unwrap();
    assert!(
        !old.contains("Removed"),
        "the groups are still there:\n{old}"
    );

    let out = generate(&dir, &["--config-file", &path]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        under(&stdout, "Removed").contains("drop the old flag"),
        "{stdout}"
    );
    assert!(
        under(&stdout, "Deprecated").contains("warn about --mid"),
        "{stdout}"
    );
}

#[test]
fn a_dependency_update_with_release_notes_stays_under_dependencies() {
    let out = generate(&repo_with_messages(&HISTORY), &[]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(
        under(&stdout, "Dependencies").contains("bump foo from 1.0 to 2.0"),
        "{stdout}"
    );
    assert!(!stdout.contains("legacy API"), "{stdout}");
}

#[test]
fn a_line_in_the_prose_of_a_body_is_not_a_footer() {
    let out = generate(&repo_with_messages(&HISTORY), &[]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    let fixed = under(&stdout, "Fixed");
    assert!(fixed.contains("fix: tidy imports"), "{stdout}");
    assert!(fixed.contains("fix: swap the flags"), "{stdout}");
    let removed = under(&stdout, "Removed");
    assert!(!removed.contains("tidy imports"), "{stdout}");
    assert!(!removed.contains("swap the flags"), "{stdout}");
}
