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

use crate::EntryPrefix;

/// `[gitmoji ]type[(scope)][!]: description`.
///
/// The optional prefix is one or more gitmoji, each a Unicode emoji or symbol
/// (never a letter or digit), a keycap such as `1️⃣`, or a `:shortcode:`,
/// followed by a space. Ordinary text never counts as one, so the type is the
/// first word and the description is everything after the first `: `. The type
/// is case-insensitive (it is kept as written and compared in lowercase). A
/// scope cannot contain parentheses.
pub static CONVENTIONAL: Lazy<Regex> = lazy_regex!(
    r"^(?P<emoji>(?:(?:[^\x00-\x7F\p{L}\p{N}]+|[0-9#*]\x{FE0F}?\x{20E3}|:[a-z0-9_+-]+:)\s)+)?(?P<type>[a-zA-Z]+)(?:\((?P<scope>[^()]+)\))?(?P<breaking>!)?: (?P<description>.*)$"
);

/// Start of a git trailer / conventional commit footer line.
static FOOTER_TOKEN: Lazy<Regex> = lazy_regex!(r"^[A-Za-z][A-Za-z0-9-]*(: | #)");

/// Whether a line starts a footer: a git trailer, a `BREAKING CHANGE:` footer,
/// or one of the footers the tool reads when it has no text.
fn is_footer_line(line: &str) -> bool {
    const TOKENS: [&str; 5] = [
        "BREAKING CHANGE:",
        "BREAKING-CHANGE:",
        "Security:",
        "Removed:",
        "Deprecated:",
    ];

    FOOTER_TOKEN.is_match(line)
        || TOKENS.iter().any(|token| {
            line.get(..token.len())
                .is_some_and(|start| start.eq_ignore_ascii_case(token))
        })
}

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
    /// the continuation lines up to a blank line or the next footer. The token
    /// is upper case, as Conventional Commits requires.
    pub(crate) fn breaking_description(&self) -> Option<String> {
        self.footer_description(&["BREAKING CHANGE:", "BREAKING-CHANGE:"], false, false)
    }

    /// The reason of a `Security:` footer, read as a breaking description is.
    /// The token is matched in any case, as git trailers are, and has to be in
    /// the footer block, see `find_footer`.
    pub(crate) fn security_description(&self) -> Option<String> {
        self.footer_description(&["Security:"], true, true)
    }

    /// The text of the first footer that starts with one of `tokens`: the rest
    /// of its line and the lines after it up to a blank line or the next
    /// footer. A token has to be followed by a space or the end of the line.
    /// With `in_block`, only a footer in the footer block counts, see
    /// `find_footer`.
    fn footer_description(
        &self,
        tokens: &[&str],
        ignore_case: bool,
        in_block: bool,
    ) -> Option<String> {
        let (index, length) = self.find_footer(tokens, ignore_case, in_block)?;
        let mut lines = self.body.lines().skip(index);
        let first = lines.next()?[length..].trim();

        let description = std::iter::once(first)
            .chain(
                lines
                    .take_while(|l| {
                        !l.trim().is_empty()
                            && !FOOTER_TOKEN.is_match(l)
                            && !l.starts_with("BREAKING CHANGE:")
                            && !l.starts_with("BREAKING-CHANGE:")
                    })
                    .map(str::trim),
            )
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
            .join("\n");

        (!description.is_empty()).then_some(description)
    }

    /// The index of the first body line that starts with one of `tokens`, and
    /// the length of the token it starts with. A token has to be followed by a
    /// space or the end of the line, so `Removed:x` is not a footer.
    ///
    /// With `in_block`, the line also has to be where a footer can be: the
    /// first line of a paragraph, or in a paragraph that already holds a
    /// footer. A line of prose that begins `Removed:` in the middle of a
    /// paragraph is not a footer.
    fn find_footer(
        &self,
        tokens: &[&str],
        ignore_case: bool,
        in_block: bool,
    ) -> Option<(usize, usize)> {
        let token_of = |line: &str| {
            tokens.iter().find_map(|token| {
                let start = line.get(..token.len())?;
                let matches = if ignore_case {
                    start.eq_ignore_ascii_case(token)
                } else {
                    start == *token
                };
                (matches
                    && line[token.len()..]
                        .chars()
                        .next()
                        .is_none_or(char::is_whitespace))
                .then_some(token.len())
            })
        };

        let mut starts_paragraph = true;
        let mut in_footers = false;
        for (index, line) in self.body.lines().enumerate() {
            if line.trim().is_empty() {
                starts_paragraph = true;
                in_footers = false;
                continue;
            }

            if let Some(length) = token_of(line) {
                if !in_block || starts_paragraph || in_footers {
                    return Some((index, length));
                }
            }
            // a paragraph that starts with a footer is a footer block to its end
            in_footers = in_footers || (starts_paragraph && is_footer_line(line));
            starts_paragraph = false;
        }

        None
    }

    /// The text of a `Removed:` footer, read as a security reason is. The token
    /// is matched in any case.
    pub(crate) fn removed_description(&self) -> Option<String> {
        self.footer_description(&["Removed:"], true, true)
    }

    /// The text of a `Deprecated:` footer, read as a security reason is.
    pub(crate) fn deprecated_description(&self) -> Option<String> {
        self.footer_description(&["Deprecated:"], true, true)
    }

    /// Whether the body has a `Removed:` footer, with or without text.
    pub(crate) fn has_removed_footer(&self) -> bool {
        self.find_footer(&["Removed:"], true, true).is_some()
    }

    /// Whether the body has a `Deprecated:` footer, with or without text.
    pub(crate) fn has_deprecated_footer(&self) -> bool {
        self.find_footer(&["Deprecated:"], true, true).is_some()
    }

    /// The scope of the commit, if it has one.
    pub(crate) fn scope(&self) -> Option<&str> {
        self.scope.as_deref()
    }

    /// Whether the body has a `Security:` footer, with or without a reason.
    pub(crate) fn has_security_footer(&self) -> bool {
        self.find_footer(&["Security:"], true, true).is_some()
    }

    pub(crate) fn kind(&self) -> Option<String> {
        self.kind.clone()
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

    /// The summary line with the prefix that `prefix` keeps: a gitmoji stays,
    /// and a commit that is not conventional is the bare summary whatever the
    /// setting.
    pub(crate) fn title_with(&self, prefix: EntryPrefix) -> String {
        if self.kind.is_none() || prefix == EntryPrefix::Full {
            return self.title_as_string();
        }

        let emoji = self.emoji.clone().unwrap_or_default();
        match (&self.scope, prefix) {
            (Some(scope), EntryPrefix::Scope) => format!("{emoji}{scope}: {}", self.title),
            _ => format!("{emoji}{}", self.title),
        }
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
    #[case(Some("BREAKING CHANGE:\n  env vars now win"), Some("env vars now win"))]
    #[case(Some("breaking change: env vars"), None)]
    fn test_breaking_description(#[case] body: Option<&str>, #[case] expected: Option<&str>) {
        let c = ConvCommit::new(Some("feat!: x"), body);
        assert_eq!(expected.map(String::from), c.breaking_description());
    }

    #[rstest]
    #[case(None, None)]
    #[case(Some("Body only"), None)]
    #[case(Some("Security: dev dependency only"), Some("dev dependency only"))]
    #[case(
        Some("Intro\n\nSecurity: not reachable\nfrom the tool\n\nRefs: #1"),
        Some("not reachable\nfrom the tool")
    )]
    #[case(Some("Security: accepted\nReviewed-by: A"), Some("accepted"))]
    #[case(Some("Security:"), None)]
    // a footer is in the footer block, not a line of prose
    #[case(Some("Notes:\nSecurity: all good"), None)]
    #[case(Some("Some prose\nSecurity: not a footer"), None)]
    #[case(Some("Refs: #1\nSecurity: accepted"), Some("accepted"))]
    #[case(Some("Intro\n\nSecurity: kept"), Some("kept"))]
    #[case(Some("Notes: x\nSecurity: y"), Some("y"))]
    #[case(Some("Refs: #1\nSecurity: a\n more"), Some("a\nmore"))]
    #[case(
        Some("security: any case is the footer"),
        Some("any case is the footer")
    )]
    #[case(
        Some("SECURITY: any case is the footer"),
        Some("any case is the footer")
    )]
    #[case(
        Some("Security: dev only\nBREAKING CHANGE: api gone"),
        Some("dev only")
    )]
    #[case(
        Some("Security: dev only\nBREAKING-CHANGE: api gone"),
        Some("dev only")
    )]
    #[case(Some("Security:\n  dev dependency only"), Some("dev dependency only"))]
    #[case(Some("Security:\n\nnot a continuation"), None)]
    #[case(Some("Mentions Security: mid-line"), None)]
    #[case(Some("Security: first\n\nSecurity: second"), Some("first"))]
    #[case(Some("BREAKING CHANGE: gone"), None)]
    fn test_security_description(#[case] body: Option<&str>, #[case] expected: Option<&str>) {
        let c = ConvCommit::new(Some("chore(deny): accept RUSTSEC-2026-0001"), body);
        assert_eq!(expected.map(String::from), c.security_description());
    }

    #[rstest]
    #[case(None, false)]
    #[case(Some("Body only"), false)]
    #[case(Some("Security: dev dependency only"), true)]
    #[case(Some("security: any case"), true)]
    #[case(Some("SECURITY: any case"), true)]
    #[case(Some("Security:"), true)]
    #[case(Some("Intro\n\nSecurity:\n\nRefs: #1"), true)]
    #[case(Some("Mentions Security: mid-line"), false)]
    #[case(Some("Securityx: not the token"), false)]
    #[case(Some("Notes:\nSecurity: all good"), false)]
    #[case(Some("Some prose\nSecurity: x"), false)]
    #[case(Some("Refs: #1\nSecurity:"), true)]
    #[case(Some("Intro\n\nSecurity: x"), true)]
    #[case(Some("Notes: x\nSecurity: y"), true)]
    #[case(Some("Refs: #1\nand more\nSecurity: y"), true)]
    #[case(Some("Security:x"), false)]
    #[case(Some("BREAKING CHANGE: gone"), false)]
    fn test_has_security_footer(#[case] body: Option<&str>, #[case] expected: bool) {
        let c = ConvCommit::new(Some("fix: x"), body);
        assert_eq!(expected, c.has_security_footer());
    }

    #[rstest]
    #[case("Removed", None, None)]
    #[case("Removed", Some("Body only"), None)]
    #[case(
        "Removed",
        Some("Removed: `old_api`, use `new_api`"),
        Some("`old_api`, use `new_api`")
    )]
    #[case("Removed", Some("removed: any case"), Some("any case"))]
    #[case(
        "Removed",
        Some("Intro\n\nRemoved: the flag\nand its alias\n\nRefs: #1"),
        Some("the flag\nand its alias")
    )]
    #[case("Removed", Some("Removed:"), None)]
    #[case("Removed", Some("Mentions Removed: mid-line"), None)]
    #[case("Removed", Some("Cleanups:\nRemoved: unused import"), None)]
    #[case("Removed", Some("Refs: #1\nRemoved: the flag"), Some("the flag"))]
    #[case("Removed", Some("Removed:x"), None)]
    #[case("Removed", Some("Deprecated: other footer"), None)]
    #[case(
        "Deprecated",
        Some("Deprecated: `old_api` goes in 1.0"),
        Some("`old_api` goes in 1.0")
    )]
    #[case("Deprecated", Some("DEPRECATED: any case"), Some("any case"))]
    #[case(
        "Deprecated",
        Some("Deprecated: first\nRemoved: second"),
        Some("first")
    )]
    #[case("Deprecated", Some("Removed: other footer"), None)]
    fn test_lifecycle_descriptions(
        #[case] token: &str,
        #[case] body: Option<&str>,
        #[case] expected: Option<&str>,
    ) {
        let c = ConvCommit::new(Some("refactor: x"), body);
        let found = match token {
            "Removed" => c.removed_description(),
            _ => c.deprecated_description(),
        };
        assert_eq!(expected.map(String::from), found);
    }

    #[rstest]
    #[case(None, false, false)]
    #[case(Some("Body only"), false, false)]
    #[case(Some("Removed: the flag"), true, false)]
    #[case(Some("removed: any case"), true, false)]
    #[case(Some("Removed:"), true, false)]
    #[case(Some("Deprecated: the flag"), false, true)]
    #[case(Some("DEPRECATED:"), false, true)]
    #[case(Some("Deprecated: a\nRemoved: b"), true, true)]
    #[case(Some("Mentions Removed: mid-line"), false, false)]
    #[case(Some("Removedx: not the token"), false, false)]
    #[case(Some("BREAKING CHANGE: gone"), false, false)]
    // the token has to be followed by a space or the end of the line
    #[case(Some("Removed:x"), false, false)]
    #[case(Some("Deprecated::"), false, false)]
    // a footer starts a paragraph, or follows another footer
    #[case(Some("Intro\n\nRemoved: the flag"), true, false)]
    #[case(Some("Intro\n\nRefs: #1\nRemoved: the flag"), true, false)]
    #[case(Some("Security: a\nand more\nDeprecated: the flag"), false, true)]
    #[case(Some("BREAKING CHANGE: gone\nRemoved: the flag"), true, false)]
    #[case(
        Some("Cleanups:\nRemoved: unused import\nAdded: nothing"),
        false,
        false
    )]
    #[case(Some("Some prose\nRemoved: not a footer"), false, false)]
    #[case(Some("Release notes\n\nRemoved: legacy API"), true, false)]
    fn test_lifecycle_footers(
        #[case] body: Option<&str>,
        #[case] removed: bool,
        #[case] deprecated: bool,
    ) {
        let c = ConvCommit::new(Some("refactor: x"), body);
        assert_eq!(removed, c.has_removed_footer());
        assert_eq!(deprecated, c.has_deprecated_footer());
    }

    #[rstest]
    #[case("feat: add a thing", EntryPrefix::Full, "feat: add a thing")]
    #[case("feat: add a thing", EntryPrefix::Scope, "add a thing")]
    #[case("feat: add a thing", EntryPrefix::None, "add a thing")]
    #[case("fix(cli)!: add a flag", EntryPrefix::Full, "fix(cli)!: add a flag")]
    #[case("fix(cli)!: add a flag", EntryPrefix::Scope, "cli: add a flag")]
    #[case("fix(cli)!: add a flag", EntryPrefix::None, "add a flag")]
    #[case(
        "✨ feat(core): add a thing",
        EntryPrefix::Full,
        "✨ feat(core): add a thing"
    )]
    #[case(
        "✨ feat(core): add a thing",
        EntryPrefix::Scope,
        "✨ core: add a thing"
    )]
    #[case("✨ feat(core): add a thing", EntryPrefix::None, "✨ add a thing")]
    #[case("✨ feat: add a thing", EntryPrefix::Scope, "✨ add a thing")]
    #[case(
        ":sparkles: feat(core): add a thing",
        EntryPrefix::None,
        ":sparkles: add a thing"
    )]
    #[case("Drop v1 support", EntryPrefix::Full, "Drop v1 support")]
    #[case("Drop v1 support", EntryPrefix::Scope, "Drop v1 support")]
    #[case("Drop v1 support", EntryPrefix::None, "Drop v1 support")]
    #[case("wip: a: b: c", EntryPrefix::None, "a: b: c")]
    fn test_title_with(#[case] title: &str, #[case] prefix: EntryPrefix, #[case] expected: &str) {
        let commit = ConvCommit::new(Some(title), None);

        assert_eq!(expected, commit.title_with(prefix));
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

    /// Everything after the first `: ` is description, and an optional gitmoji
    /// prefix never takes part of the description for the type.
    #[rstest]
    #[case::colon_in_description(
        "feat: handle colon: in text",
        None,
        "feat",
        None,
        false,
        "handle colon: in text"
    )]
    #[case::type_word_in_description(
        "fix: handle the feat: keyword",
        None,
        "fix",
        None,
        false,
        "handle the feat: keyword"
    )]
    #[case::parens_in_description(
        "fix(parser): update parse(x): result",
        None,
        "fix",
        Some("parser"),
        false,
        "update parse(x): result"
    )]
    #[case::scope_then_parens(
        "feat(a): use foo(b): extra",
        None,
        "feat",
        Some("a"),
        false,
        "use foo(b): extra"
    )]
    #[case::breaking_colon(
        "feat!: remove flag: --old is gone",
        None,
        "feat",
        None,
        true,
        "remove flag: --old is gone"
    )]
    #[case::breaking_scope_colon(
        "refactor(api)!: rename: call",
        None,
        "refactor",
        Some("api"),
        true,
        "rename: call"
    )]
    #[case::unicode_emoji(
        "✨ feat(ci): add flag",
        Some("✨ "),
        "feat",
        Some("ci"),
        false,
        "add flag"
    )]
    #[case::emoji_with_selector(
        "♻️ refactor: tidy up",
        Some("♻️ "),
        "refactor",
        None,
        false,
        "tidy up"
    )]
    #[case::shortcode(
        ":sparkles: feat: add flag",
        Some(":sparkles: "),
        "feat",
        None,
        false,
        "add flag"
    )]
    #[case::emoji_breaking("💥 feat!: drop api", Some("💥 "), "feat", None, true, "drop api")]
    #[case::emoji_and_colon("🐛 fix: handle a: b", Some("🐛 "), "fix", None, false, "handle a: b")]
    #[case::keycap("1️⃣ feat: first", Some("1️⃣ "), "feat", None, false, "first")]
    #[case::uppercase_type("FEAT: loud", None, "FEAT", None, false, "loud")]
    #[case::capitalised_type("Fix(core)!: big", None, "Fix", Some("core"), true, "big")]
    #[case::two_emoji(
        "✨ 🎉 feat: first release",
        Some("✨ 🎉 "),
        "feat",
        None,
        false,
        "first release"
    )]
    fn test_parse_prefix_and_description(
        #[case] title: &str,
        #[case] emoji: Option<&str>,
        #[case] kind: &str,
        #[case] scope: Option<&str>,
        #[case] breaking: bool,
        #[case] description: &str,
    ) {
        let c = ConvCommit::new(Some(title), None);
        assert_eq!(emoji.map(String::from), c.emoji, "emoji of `{title}`");
        assert_eq!(Some(kind.to_string()), c.kind, "kind of `{title}`");
        assert_eq!(scope.map(String::from), c.scope, "scope of `{title}`");
        assert_eq!(breaking, c.breaking, "breaking of `{title}`");
        assert_eq!(description, c.title, "description of `{title}`");
        assert_eq!(title, c.title_as_string(), "round trip of `{title}`");
    }

    /// Text that is not a Conventional Commit stays non-conventional.
    #[rstest]
    #[case("A plain commit")]
    #[case("Merge branch 'x': done")]
    #[case("feat missing colon")]
    #[case("feat:no space after colon")]
    #[case::letters_are_not_emoji("日本語 feat: add y")]
    #[case::digits_are_not_emoji("2024 feat: add y")]
    #[case::nested_scope_parens("fix(foo(bar)): handle x")]
    fn test_parse_non_conventional(#[case] title: &str) {
        let c = ConvCommit::new(Some(title), None);
        assert!(c.kind.is_none(), "`{title}` parsed as {:?}", c.kind);
        assert_eq!(title, c.title_as_string());
    }
}
