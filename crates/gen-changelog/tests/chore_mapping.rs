//! The type `chore` follows the `[groups]` table of the configuration file.

mod common;
use common::{config_file, generate, repo_with_messages};

const HISTORY: [&str; 3] = [
    "feat: add a thing",
    "chore: tidy the parser",
    "chore(deps): bump a crate",
];

#[test]
fn a_chore_is_not_listed_by_default() {
    let out = generate(&repo_with_messages(&HISTORY), &[]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(out.status.success());
    assert!(stdout.contains("add a thing"), "{stdout}");
    assert!(!stdout.contains("tidy the parser"), "{stdout}");
}

#[test]
fn a_chore_mapped_to_a_published_group_is_listed_there() {
    let dir = repo_with_messages(&HISTORY);
    let path = config_file(&dir, |text| {
        let freed = text.replace(r#"cc-types = ["chore"]"#, "cc-types = []");
        assert_ne!(text, freed, "the Chore group is not in the default file");
        let moved = freed.replace(
            r#"cc-types = ["refactor"]"#,
            r#"cc-types = ["refactor", "chore"]"#,
        );
        assert_ne!(freed, moved, "the Changed group is not in the default file");
        moved
    });

    let out = generate(&dir, &["--config-file", &path]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let changed = &stdout[stdout.find("### Changed").expect("Changed heading")..];
    assert!(changed.contains("chore: tidy the parser"), "{stdout}");
    assert!(changed.contains("chore(deps): bump a crate"), "{stdout}");
}

#[test]
fn removing_the_chore_group_keeps_a_chore_unlisted() {
    let dir = repo_with_messages(&HISTORY);
    let path = config_file(&dir, str::to_string);

    let out = generate(&dir, &["--config-file", &path, "--remove-groups", "chore"]);
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(out.status.success());
    assert!(!stdout.contains("tidy the parser"), "{stdout}");
}

#[test]
fn a_type_in_two_groups_warns_and_goes_to_the_same_group_every_time() {
    let dir = repo_with_messages(&HISTORY);
    let path = config_file(&dir, |text| {
        let both = text.replace(
            r#"cc-types = ["refactor"]"#,
            r#"cc-types = ["refactor", "chore"]"#,
        );
        assert_ne!(text, both, "the Changed group is not in the default file");
        both
    });

    for _ in 0..8 {
        let out = generate(&dir, &["--config-file", &path]);
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);

        assert!(out.status.success(), "{stderr}");
        assert!(
            stderr.contains("the type `chore` is in the groups Changed, Chore"),
            "{stderr}"
        );
        assert!(!stdout.contains("tidy the parser"), "{stdout}");
    }
}
