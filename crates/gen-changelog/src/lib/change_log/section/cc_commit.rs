//! Convention Commit
//!
//! Classified conventional commit based on analysis of the commit summary only.
//! The analysis of the summary determines if it is a conventional commit and
//! provides segregated emoji, commit kind, scope and breaking flag if it is. If
//! not the summary in its entirety is listed in the title. The commit summary
//! and body are displayed correctly regardless whether or not the commit is a
//! conventional commit.
//!
//! No analysis is done on the body to separate main information and footer
//! information. This is stored and reported as it is in the original commit
//! message.

use lazy_regex::{Lazy, Regex, lazy_regex};

pub static CONVENTIONAL: Lazy<Regex> = lazy_regex!(
    r"^(?P<emoji>.+\s)?(?P<type>[a-z]+)(?:\((?P<scope>.+)\))?(?P<breaking>!)?: (?P<description>.*)$$"
);

/// Start of a git trailer / conventional commit footer line.
static FOOTER_TOKEN: Lazy<Regex> = lazy_regex!(r"^[A-Za-z][A-Za-z0-9-]*(: | #)");

#[derive(Debug, Default, Clone)]
pub(crate) struct ConvCommit {
    title: String,
    emoji: Option<String>,
    kind: Option<String>,
    scope: Option<String>,
    breaking: bool,
    body: String,
}

impl ConvCommit {
    pub(crate) fn new(title: Option<&str>, body: Option<&str>) -> Self {
        let mut cc = ConvCommit::default();
        if let Some(t) = title {
            cc = ConvCommit::parse(t);
        }
        if let Some(b) = body {
            cc.body = b.to_string();
        }
        cc
    }

    fn parse(title: &str) -> Self {
        log::trace!("String to parse: `{title}`");

        let cmt_summary = if let Some(captures) = CONVENTIONAL.captures(title) {
            log::trace!("Captures: {captures:#?}");
            let emoji = captures.name("emoji").map(|m| m.as_str().to_string());
            let kind = captures.name("type").map(|m| m.as_str().to_string());
            let scope = captures.name("scope").map(|m| m.as_str().to_string());
            let breaking = captures.name("breaking").is_some();
            let title = captures
                .name("description")
                .map(|m| m.as_str().to_string())
                .unwrap();

            Self {
                title,
                emoji,
                kind,
                scope,
                breaking,
                body: String::new(),
            }
        } else {
            Self {
                title: title.to_string(),
                emoji: None,
                kind: None,
                scope: None,
                breaking: false,
                body: String::new(),
            }
        };

        log::trace!("Parsed title: {cmt_summary:?}");

        cmt_summary
    }

    pub(crate) fn is_conventional(&self) -> bool {
        self.kind.is_some()
    }

    /// A commit is breaking if its summary carries the `!` marker or any body
    /// line starts a `BREAKING CHANGE:` or `BREAKING-CHANGE:` footer.
    pub(crate) fn is_breaking(&self) -> bool {
        self.breaking
            || self
                .body
                .lines()
                .any(|l| l.starts_with("BREAKING CHANGE:") || l.starts_with("BREAKING-CHANGE:"))
    }

    /// The description of a `BREAKING CHANGE:` footer: the rest of its line and
    /// the continuation lines up to a blank line or the next footer.
    pub(crate) fn breaking_description(&self) -> Option<String> {
        let mut lines = self.body.lines();
        let first = lines.find_map(|l| {
            l.strip_prefix("BREAKING CHANGE:")
                .or_else(|| l.strip_prefix("BREAKING-CHANGE:"))
        })?;

        let description = std::iter::once(first.trim())
            .chain(
                lines
                    .take_while(|l| !l.trim().is_empty() && !FOOTER_TOKEN.is_match(l))
                    .map(str::trim),
            )
            .collect::<Vec<_>>()
            .join("\n");

        (!description.is_empty()).then_some(description)
    }

    pub(crate) fn kind(&self) -> Option<String> {
        self.kind.clone()
    }

    pub(crate) fn scope(&self) -> Option<String> {
        self.scope.clone()
    }

    /// The summary line as written: the full `type(scope)!: description` form
    /// for a conventional commit, the bare summary for any other.
    pub(crate) fn title_as_string(&self) -> String {
        let Some(kind) = &self.kind else {
            return self.title.clone();
        };

        format!(
            "{}{kind}{}{}: {}",
            self.emoji.clone().unwrap_or_default(),
            self.scope
                .as_ref()
                .map_or("".to_string(), |s| format!("({s})")),
            if self.breaking { "!" } else { "" },
            self.title,
        )
    }
}

impl std::fmt::Display for ConvCommit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}\n\n{}", self.title_as_string(), self.body)
    }
}

//test module
#[cfg(test)]
mod tests {

    use rstest::rstest;

    use super::*;
    use crate::test_utils::get_test_logger;

    #[test]
    fn test_cmt_summary_parse() {
        let cmt_summary = ConvCommit::new(Some("feat: add new feature"), None);
        assert_eq!(cmt_summary.title, "add new feature");
        assert_eq!(cmt_summary.kind, Some("feat".to_string()));
        assert_eq!(cmt_summary.scope, None);
        assert!(!cmt_summary.breaking);

        let cmt_summary = ConvCommit::new(Some("feat(core): add new feature"), None);
        assert_eq!(cmt_summary.title, "add new feature");
        assert_eq!(cmt_summary.kind, Some("feat".to_string()));
        assert_eq!(cmt_summary.scope, Some("core".to_string()));
        assert!(!cmt_summary.breaking);

        let cmt_summary = ConvCommit::new(Some("feat(core)!: add new feature"), None);
        assert_eq!(cmt_summary.title, "add new feature");
        assert_eq!(cmt_summary.kind, Some("feat".to_string()));
        assert_eq!(cmt_summary.scope, Some("core".to_string()));
        assert!(cmt_summary.breaking);
    }

    #[test]
    fn test_cmt_summary_parse_with_breaking_scope() {
        let cmt_summary = ConvCommit::new(Some("feat(core)!: add new feature"), None);
        assert_eq!(cmt_summary.title, "add new feature");
        assert_eq!(cmt_summary.kind, Some("feat".to_string()));
        assert_eq!(cmt_summary.scope, Some("core".to_string()));
        assert!(cmt_summary.breaking);
    }

    #[test]
    fn test_cmt_summary_parse_with_security_scope() {
        let cmt_summary = ConvCommit::new(Some("fix(security): fix security vulnerability"), None);
        assert_eq!(cmt_summary.title, "fix security vulnerability");
        assert_eq!(cmt_summary.kind, Some("fix".to_string()));
        assert_eq!(cmt_summary.scope, Some("security".to_string()));
        assert!(!cmt_summary.breaking);
    }

    #[test]
    fn test_cmt_summary_parse_with_deprecate_scope() {
        let cmt_summary = ConvCommit::new(Some("chore(deprecate): deprecate old feature"), None);
        assert_eq!(cmt_summary.title, "deprecate old feature");
        assert_eq!(cmt_summary.kind, Some("chore".to_string()));
        assert_eq!(cmt_summary.scope, Some("deprecate".to_string()));
        assert!(!cmt_summary.breaking);
    }

    #[test]
    fn test_cmt_summary_parse_without_scope() {
        let cmt_summary = ConvCommit::new(Some("docs: update documentation"), None);
        assert_eq!(cmt_summary.title, "update documentation");
        assert_eq!(cmt_summary.kind, Some("docs".to_string()));
        assert_eq!(cmt_summary.scope, None);
        assert!(!cmt_summary.breaking);
    }

    #[test]
    fn test_cmt_summary_parse_issue_172() {
        let cmt_summary = ConvCommit::new(
            Some("chore(config.yml): update jerus-org/circleci-toolkit orb version to 0.4.0"),
            None,
        );
        assert_eq!(
            cmt_summary.title,
            "update jerus-org/circleci-toolkit orb version to 0.4.0"
        );
        assert_eq!(cmt_summary.kind, Some("chore".to_string()));
        assert_eq!(cmt_summary.scope, Some("config.yml".to_string()));
        assert!(!cmt_summary.breaking);
    }

    #[rstest]
    #[case("feat: add new feature", "feat")]
    #[case("✨ feat: add new feature", "feat")]
    #[case("feat: add new feature", "feat")]
    #[case("feat: add new feature", "feat")]
    #[case("feat: add new feature", "feat")]
    #[case("✨ feat: add new feature", "feat")]
    #[case("fix: fix an existing feature", "fix")]
    #[case("🐛 fix: fix an existing feature", "fix")]
    #[case("style: fix typo and lint issues", "style")]
    #[case("💄 style: fix typo and lint issues", "style")]
    #[case("test: update tests", "test")]
    #[case("fix(security): Fix security vulnerability", "fix")]
    #[case("chore(deps): Update dependencies", "chore")]
    #[case("🔧 chore(deps): Update dependencies", "chore")]
    #[case("refactor(remove): Remove unused code", "refactor")]
    #[case("♻️ refactor(remove): Remove unused code", "refactor")]
    #[case("docs(deprecate): Deprecate old API", "docs")]
    #[case("📚 docs(deprecate): Deprecate old API", "docs")]
    #[case("ci(other-scope): Update CI configuration", "ci")]
    #[case("👷 ci(other-scope): Update CI configuration", "ci")]
    #[case("test!: Update test cases", "test")]
    #[case::issue_172(
        "chore(config.yml): update jerus-org/circleci-toolkit orb version to 0.4.0",
        "chore"
    )]
    #[case::with_emoji("✨ feat(ci): add optional flag for push failure handling", "feat")]
    fn test_calculate_kind_and_description(#[case] title: &str, #[case] expected_type: &str) {
        get_test_logger();

        let commit = ConvCommit::new(Some(title), None);
        assert_eq!(expected_type, &commit.kind.unwrap());
    }

    #[rstest]
    #[case("feat!: drop the old API", None, true)]
    #[case(
        "feat: drop the old API",
        Some("BREAKING CHANGE: the old API is gone"),
        true
    )]
    #[case(
        "feat: drop the old API",
        Some("Body text\n\nBREAKING-CHANGE: gone"),
        true
    )]
    #[case("feat: add a thing", Some("Mentions BREAKING CHANGE mid-line"), false)]
    #[case("feat: add a thing", Some("Body only"), false)]
    #[case("not conventional", Some("BREAKING CHANGE: gone"), true)]
    fn test_is_breaking(#[case] title: &str, #[case] body: Option<&str>, #[case] expected: bool) {
        assert_eq!(expected, ConvCommit::new(Some(title), body).is_breaking());
    }

    #[rstest]
    #[case(None, None)]
    #[case(Some("Body only"), None)]
    #[case(Some("BREAKING CHANGE: env vars now win"), Some("env vars now win"))]
    #[case(Some("BREAKING-CHANGE: env vars now win"), Some("env vars now win"))]
    #[case(
        Some("Intro\n\nBREAKING CHANGE: env vars\nnow win over files\n\nRefs: #1"),
        Some("env vars\nnow win over files")
    )]
    #[case(Some("BREAKING CHANGE: env vars\nReviewed-by: A"), Some("env vars"))]
    #[case(Some("BREAKING CHANGE:"), None)]
    fn test_breaking_description(#[case] body: Option<&str>, #[case] expected: Option<&str>) {
        let c = ConvCommit::new(Some("feat!: x"), body);
        assert_eq!(expected.map(String::from), c.breaking_description());
    }

    #[rstest]
    #[case("feat: add a thing", "feat: add a thing")]
    #[case("feat(core)!: add a thing", "feat(core)!: add a thing")]
    #[case("✨ feat: add a thing", "✨ feat: add a thing")]
    #[case("Drop v1 support", "Drop v1 support")]
    fn test_title_and_display_have_no_orphaned_colon(#[case] title: &str, #[case] expected: &str) {
        let commit = ConvCommit::new(Some(title), Some("body"));
        assert_eq!(expected, commit.title_as_string());
        assert_eq!(format!("{expected}\n\nbody"), commit.to_string());
    }
}
