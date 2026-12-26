mod cc_commit;
mod collapse;
mod section_header;

use std::{
    collections::BTreeMap,
    fmt::Display,
    path::{Path, PathBuf},
};

use git2::{Commit, Repository, Revwalk};
use lazy_regex::regex::{Regex, RegexSet};

use crate::{
    EntryPrefix,
    change_log::{
        Error,
        section::{cc_commit::ConvCommit, section_header::SectionHeader},
        tag::Tag,
    },
    change_log_config::heading_mgmt::HeadingMgmt,
    package::{RootFiles, RustPackage},
};

/// Heading for breaking commits: always rendered first, whatever the
/// configured headings, and only if the section has breaking commits.
const BREAKING_HEADING: &str = "Breaking Changes";

/// Heading for the chores that no group of the configuration places.
const CHORE_HEADING: &str = "Chore";

/// Heading for the commits of a dependency scope, when it is published.
const DEPENDENCIES_HEADING: &str = "Dependencies";

/// Heading for the commits that name an advisory, when it is published.
const SECURITY_HEADING: &str = "Security";
/// The group of a commit with a `Removed:` footer.
const REMOVED_HEADING: &str = "Removed";
/// The group of a commit with a `Deprecated:` footer.
const DEPRECATED_HEADING: &str = "Deprecated";
const MISCELLANEOUS_HEADING: &str = "Miscellaneous";
/// Unpublished group for commits that are not listed anywhere.
const UNKNOWN_GROUP: &str = "Unknown";
/// Written under a release whose commits are all left out of the change log.
const NOTHING_TO_LIST: &str = "No notable changes.";

pub(crate) enum WalkSetup<'a> {
    NoReleases,
    HeadToRelease(&'a Tag),
    FromReleaseToRelease(&'a Tag, &'a Tag),
    ReleaseToStart(&'a Tag),
}

#[derive(Debug, Clone)]
pub(crate) struct Section {
    tag: Option<Tag>,
    header: SectionHeader,
    headings: BTreeMap<u8, String>,
    summary_flag: bool,
    include_merge_commits: bool,
    include_unrecognised: bool,
    groups_mapping: BTreeMap<String, String>,
    // the templates that recognise an advisory id in a commit
    advisories: Option<RegexSet>,
    // the scopes, in lower case, that mark a dependency update
    dependency_scopes: Vec<String>,
    // the patterns that recognise a dependency update to list once
    dependency_collapse: Vec<Regex>,
    // what an entry shows of the `type(scope):` prefix of its commit
    entry_prefix: EntryPrefix,
    // commits in the section by group
    commits: BTreeMap<String, Vec<ConvCommit>>,
    // the section is written even when it has no commits: the version being
    // released now, and earlier releases that are asked for
    always_written: bool,
}

impl Display for Section {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.section_markdown())
    }
}

impl Section {
    pub(crate) fn new(
        tag: Option<Tag>,
        headings: &BTreeMap<u8, String>,
        summary_flag: bool,
        group_mapping: &BTreeMap<String, String>,
        include_merge_commits: bool,
        include_unrecognised: bool,
    ) -> Self {
        let mut headings = headings.to_owned();
        // Numbered after the highest configured key: the keys in a configuration
        // file need not be contiguous, so a count would sort it first or replace
        // a heading.
        if include_unrecognised && !headings.contains(MISCELLANEOUS_HEADING) {
            let next = headings
                .keys()
                .next_back()
                .map_or(1, |k| k.saturating_add(1));
            headings.insert(next, MISCELLANEOUS_HEADING.to_string());
        }
        log::trace!("Section headings to publish: {headings:?}");

        let header = SectionHeader::from(&tag);

        Section {
            tag,
            header,
            headings,
            summary_flag,
            include_merge_commits,
            include_unrecognised,
            groups_mapping: group_mapping.to_owned(),
            advisories: None,
            dependency_scopes: Vec::new(),
            dependency_collapse: Vec::new(),
            entry_prefix: EntryPrefix::Full,
            commits: Default::default(),
            always_written: false,
        }
    }

    /// The commits that match one of `advisories` are listed under `Security`.
    pub(crate) fn with_advisories(mut self, advisories: &Option<RegexSet>) -> Self {
        self.advisories = advisories.clone();
        self
    }

    /// The commits with one of `scopes` are listed under `Dependencies`.
    pub(crate) fn with_dependency_scopes(mut self, scopes: &[String]) -> Self {
        self.dependency_scopes = scopes
            .iter()
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty())
            .collect();
        self
    }

    /// The updates under `Dependencies` that match one of `patterns` are
    /// listed once per crate. The patterns are checked by the configuration, and
    /// one that is not a regular expression is left out.
    pub(crate) fn with_dependency_collapse(mut self, patterns: &[String]) -> Self {
        self.dependency_collapse = patterns.iter().filter_map(|p| Regex::new(p).ok()).collect();
        self
    }

    /// The entries show the prefix that `prefix` keeps, except under
    /// `Breaking Changes` and `Miscellaneous`, which keep the full subject.
    pub(crate) fn with_entry_prefix(mut self, prefix: EntryPrefix) -> Self {
        self.entry_prefix = prefix;
        self
    }

    pub(crate) fn walk_repository(
        &mut self,
        setup: &WalkSetup,
        repository: &Repository,
        revwalk: &mut Revwalk,
        rust_package: &Option<RustPackage>,
    ) -> Result<&mut Self, Error> {
        match setup {
            WalkSetup::NoReleases => {
                revwalk.push_head()?;
                log::trace!("Walking from the HEAD to the first commit");
                self.get_commits(revwalk, repository, rust_package);
                log::trace!("{}", self.report_status(false));
            }
            WalkSetup::HeadToRelease(tag) => {
                revwalk.push_head()?;
                let reference = tag.to_string();
                revwalk.hide_ref(&reference)?;
                log::trace!("Walking from the HEAD to the last release `{tag}`",);
                self.get_commits(revwalk, repository, rust_package);
                log::trace!("{}", self.report_status(false));
            }
            WalkSetup::FromReleaseToRelease(from_tag, to_tag) => {
                revwalk.push(*from_tag.id().unwrap())?;
                let reference = to_tag.to_string();
                revwalk.hide_ref(&reference)?;
                log::trace!("Walking from the release `{from_tag}` to release `{to_tag}`");
                self.get_commits(revwalk, repository, rust_package);
                log::trace!("{}", self.report_status(false));
            }
            WalkSetup::ReleaseToStart(tag) => {
                revwalk.push(*tag.id().unwrap())?;
                log::trace!("Walking from the first release `{tag}` to first commit");
                self.get_commits(revwalk, repository, rust_package);
                log::trace!("{}", self.report_status(false));
            }
        }

        Ok(self)
    }

    fn get_commits(
        &mut self,
        revwalk: &mut Revwalk,
        repository: &Repository,
        rust_package: &Option<RustPackage>,
    ) -> &mut Self {
        for oid in revwalk.flatten() {
            let Ok(commit) = repository.find_commit(oid) else {
                continue;
            };

            // Skip merge commits unless explicitly included
            if !self.include_merge_commits && commit.parent_count() > 1 {
                log::debug!(
                    "Skipping merge commit: {}",
                    commit
                        .summary()
                        .ok()
                        .flatten()
                        .unwrap_or("***no subject***")
                );
                continue;
            }

            // git2 0.21: Commit::summary() returns Result<Option<&str>, Error>.
            let summary = commit.summary().ok().flatten();

            // Filter out commits not in scope for a package
            if let Some(rp) = rust_package {
                // We are processing a rust package and will need to filter the
                // commits based on
                // - the root directory
                // - update to a dependency of the package

                let subject = summary.unwrap_or("***no subject***");
                let files_in_commit = self.list_files_related_to_commit(&commit, repository);

                let root_files = self.root_files_around(&commit, repository, &files_in_commit);

                if !rp.is_related_to_package(subject, files_in_commit.clone())
                    && !rp.is_related_through_lock(&files_in_commit, &root_files)
                {
                    log::debug!(
                        "commit {subject} not related to crate {:?}",
                        rp.root.split('/').next_back()
                    );
                    continue;
                }
            }

            // git2 0.21: Commit::body() returns Result<Option<&str>, Error>.
            let body = commit.body().ok().flatten();
            if summary.is_some() {
                self.add_commit(summary, body);
            }
            if let Some(s) = summary {
                log::trace!("Found commit with Summary:\t`{s}.");
            }
        }

        self
    }

    /// The text of the workspace `Cargo.lock` and `Cargo.toml` before and
    /// after `commit`, read only when the commit changes one of them.
    fn root_files_around(
        &self,
        commit: &Commit,
        repository: &Repository,
        files_in_commit: &[PathBuf],
    ) -> RootFiles {
        let touches = |name| files_in_commit.iter().any(|f| f == Path::new(name));
        if !touches("Cargo.lock") && !touches("Cargo.toml") {
            return RootFiles::default();
        }

        let text_in = |commit: &Commit, name: &str| {
            let tree = commit.tree().ok()?;
            let entry = tree.get_path(Path::new(name)).ok()?;
            let blob = repository.find_blob(entry.id()).ok()?;
            Some(String::from_utf8_lossy(blob.content()).into_owned())
        };
        let parent = commit.parent(0).ok();
        let before = |name| parent.as_ref().and_then(|p| text_in(p, name));

        RootFiles {
            lock_before: before("Cargo.lock"),
            lock_after: text_in(commit, "Cargo.lock"),
            manifest_before: before("Cargo.toml"),
            manifest_after: text_in(commit, "Cargo.toml"),
        }
    }

    pub(crate) fn list_files_related_to_commit(
        &self,
        commit: &Commit,
        repository: &Repository,
    ) -> Vec<PathBuf> {
        let mut diff_files = vec![];

        let a = if commit.parents().len() == 1 {
            let parent = commit.parent(0).unwrap();
            Some(parent.tree().unwrap())
        } else {
            None
        };
        let b = commit.tree().unwrap();
        let diff = repository
            .diff_tree_to_tree(a.as_ref(), Some(&b), None)
            .unwrap();
        let ds = diff.deltas();
        for d in ds {
            let file_name = d.new_file().path().unwrap().to_owned();
            // .unwrap().to_str().unwrap().to_owned()
            if !file_name.starts_with("master") {
                diff_files.push(file_name);
            }
        }

        diff_files
    }

    fn add_commit_to_hashmap(&mut self, class: &str, commit: ConvCommit) {
        let key = class.to_string();
        let mut new_value = if let Some(v) = self.commits.get(class) {
            v.clone()
        } else {
            Vec::new()
        };

        new_value.push(commit);
        self.commits.insert(key, new_value);
    }

    /// The group for a commit with an unrecognised type, or one that is not a
    /// conventional commit: Miscellaneous when asked, otherwise the unpublished
    /// Unknown group.
    fn fallback_group(&self) -> String {
        if self.include_unrecognised {
            MISCELLANEOUS_HEADING
        } else {
            UNKNOWN_GROUP
        }
        .to_string()
    }

    /// The number of commits left out of the change log because their type is
    /// not recognised or they are not conventional commits.
    pub(crate) fn unlisted_commits(&self) -> usize {
        self.commits.get(UNKNOWN_GROUP).map_or(0, Vec::len)
    }

    fn add_conventional_commit(&mut self, commit: &ConvCommit, kind: &str, advisory: bool) {
        if commit.is_breaking() {
            self.add_commit_to_hashmap(BREAKING_HEADING, commit.clone());
            return;
        }

        let group = if self.lists_as_security(advisory) {
            SECURITY_HEADING.to_string()
        } else if let Some(group) = self.dependency_group(commit) {
            group
        } else if let Some(group) = self.lifecycle_group(commit) {
            group
        } else {
            let kind = kind.to_lowercase();
            match self.groups_mapping.get(&kind) {
                Some(group) => group.clone(),
                // A chore the mapping does not place goes to its own group.
                None if kind == "chore" => CHORE_HEADING.to_string(),
                None => self.fallback_group(),
            }
        };

        self.add_commit_to_hashmap(&group, commit.clone());
    }

    fn add_non_conventional_commit(&mut self, commit: &ConvCommit, advisory: bool) {
        if commit.is_breaking() {
            self.add_commit_to_hashmap(BREAKING_HEADING, commit.clone());
            return;
        }

        let group = if self.lists_as_security(advisory) {
            SECURITY_HEADING.to_string()
        } else {
            self.lifecycle_group(commit)
                .unwrap_or_else(|| self.fallback_group())
        };

        self.add_commit_to_hashmap(&group, commit.clone());
    }

    /// `Removed` for a `Removed:` footer, else `Deprecated` for a `Deprecated:`
    /// footer, whatever the type of the commit. A group that is not published
    /// is skipped, so the commit stays in its own group.
    fn lifecycle_group(&self, commit: &ConvCommit) -> Option<String> {
        [
            (REMOVED_HEADING, commit.has_removed_footer()),
            (DEPRECATED_HEADING, commit.has_deprecated_footer()),
        ]
        .into_iter()
        .find(|(heading, footer)| *footer && self.headings.contains(heading))
        .map(|(heading, _)| heading.to_string())
    }

    /// A commit that names an advisory is listed under `Security`, but only
    /// when that group is published: a user who discarded it keeps the commit
    /// in its own group.
    fn lists_as_security(&self, advisory: bool) -> bool {
        advisory && self.headings.contains(SECURITY_HEADING)
    }

    /// `Dependencies` for a commit with a dependency scope, when that group is
    /// published. None when the commit has no such scope or the group is not
    /// published.
    fn dependency_group(&self, commit: &ConvCommit) -> Option<String> {
        let scope = commit.scope()?.to_lowercase();
        if !self.dependency_scopes.contains(&scope) || !self.headings.contains(DEPENDENCIES_HEADING)
        {
            return None;
        }

        Some(DEPENDENCIES_HEADING.to_string())
    }

    /// Whether the subject or the body of a commit names an advisory. A
    /// `Security:` footer says the same, so `add_commit` counts it too.
    fn names_an_advisory(&self, summary: Option<&str>, message: Option<&str>) -> bool {
        self.advisories.as_ref().is_some_and(|templates| {
            [summary, message]
                .into_iter()
                .flatten()
                .any(|text| templates.is_match(text))
        })
    }

    pub(crate) fn add_commit(&mut self, summary: Option<&str>, message: Option<&str>) {
        let conventional_commit = ConvCommit::new(summary, message);
        let advisory =
            self.names_an_advisory(summary, message) || conventional_commit.has_security_footer();
        if let Some(k) = conventional_commit.kind() {
            self.add_conventional_commit(&conventional_commit, &k, advisory);
        } else {
            self.add_non_conventional_commit(&conventional_commit, advisory);
        }
    }

    /// With `summary`, the `Summary:` line counting the groups the section
    /// lists, or an empty string when there is nothing to count. Otherwise the
    /// text of a trace log message.
    pub(crate) fn report_status(&self, summary: bool) -> String {
        if summary {
            let mut report = String::from("Summary: ");
            let mut comma_flag = false;
            let breaking = self.commits.get_key_value(BREAKING_HEADING);
            let others = self.commits.iter().filter(|(h, _)| *h != BREAKING_HEADING);
            for (h, c) in breaking
                .into_iter()
                .chain(others)
                .filter(|(h, c)| self.is_listed(h, c))
            {
                if comma_flag {
                    report.push_str(", ")
                }
                report.push_str(&format!("{}[{}]", h, c.len()));
                comma_flag = true;
            }
            if !comma_flag {
                // Nothing to count, so no empty `Summary:` line.
                return String::new();
            }
            report.push('\n');
            report.push('\n');
            report
        } else {
            let mut report = format!(
                "Section: {} contains:",
                if let Some(tag) = &self.tag {
                    tag.to_string()
                } else {
                    "Unreleased".to_string()
                }
            );

            for (h, c) in self.commits.iter() {
                report.push('\n');
                report.push_str(&format!("  {} commits under {} heading", c.len(), h));
            }
            report
        }
    }

    pub(crate) fn tag(&self) -> Option<&Tag> {
        self.tag.as_ref()
    }

    pub(crate) fn header(&self) -> &SectionHeader {
        &self.header
    }

    /// Marks the heading of the section `[YANKED]`.
    pub(crate) fn mark_yanked(&mut self) {
        self.header = self.header.yanked();
    }

    /// Writes the section, with the placeholder, even when it has no commits.
    pub(crate) fn write_when_empty(&mut self) {
        self.always_written = true;
    }

    /// The anchor of the section's link definition: its version, or
    /// `Unreleased`.
    pub(crate) fn anchor(&self) -> String {
        match self.tag.as_ref().and_then(Tag::version) {
            Some(version) => version.to_string(),
            None => "Unreleased".to_string(),
        }
    }

    /// Whether the section has any text, so that it has a heading and its link
    /// definition goes with it.
    pub(crate) fn is_written(&self) -> bool {
        !self.section_markdown().is_empty()
    }

    /// Sets the version of the section, and returns whether `value` is a
    /// version. A value that is not one leaves the section Unreleased.
    pub(crate) fn set_version(&mut self, value: &str) -> bool {
        log::debug!("Setting the version to `{value}`");
        let tag = Tag::new(value);
        let is_version = tag.is_version_tag();
        let tag_opt = Some(tag.clone());
        let header = SectionHeader::from(&tag_opt);

        self.tag = Some(tag);
        self.header = header;
        self.always_written = is_version;
        is_version
    }
}

// Markdown generation to support the fmt output

impl Section {
    pub(crate) fn section_markdown(&self) -> String {
        let mut headings = self.headings.values().cloned().collect::<Vec<_>>();
        if !self.headings.contains(BREAKING_HEADING) {
            headings.insert(0, BREAKING_HEADING.to_string());
        }

        let mut listed = String::new();
        for heading in &headings {
            if let Some(md) = self
                .commits
                .get(heading)
                .and_then(|commits| self.commits_markdown(heading, commits))
            {
                listed.push_str(&md);
            }
        }

        // A release whose commits are all unpublished or unrecognised still
        // has its section, so that every version is in the history.
        let has_commits = self.commits.values().any(|commits| !commits.is_empty());
        let nothing_to_list =
            listed.is_empty() && self.tag.is_some() && (has_commits || self.always_written);

        let summary = if self.summary_flag {
            self.report_status(true)
        } else {
            String::new()
        };

        let mut section_string = String::new();
        if !summary.is_empty() || !listed.is_empty() || nothing_to_list {
            section_string.push_str(&self.header.to_string());
            section_string.push_str("\n\n");
        }
        section_string.push_str(&summary);
        section_string.push_str(&listed);
        if nothing_to_list {
            section_string.push_str(NOTHING_TO_LIST);
            section_string.push_str("\n\n");
        }

        if section_string.is_empty() {
            log::debug!("`{}` section is empty", self.header());
        } else {
            log::trace!("constructed section markdown: {section_string}");
        }

        section_string
    }

    /// Whether the section lists the commits of this group: Breaking Changes
    /// always, any other group only when it is published.
    fn is_listed(&self, heading: &str, commits: &[ConvCommit]) -> bool {
        (heading == BREAKING_HEADING || self.headings.contains(heading)) && !commits.is_empty()
    }

    /// The title of an entry: the full subject under `Breaking Changes` and
    /// `Miscellaneous`, which do not name a type, and what the setting keeps
    /// under any other heading.
    fn entry_title(&self, heading: &str, commit: &ConvCommit) -> String {
        if heading == BREAKING_HEADING || heading == MISCELLANEOUS_HEADING {
            commit.title_as_string()
        } else {
            commit.title_with(self.entry_prefix)
        }
    }

    fn commits_markdown(&self, heading: &str, commits: &[ConvCommit]) -> Option<String> {
        if !self.is_listed(heading, commits) {
            None
        } else if heading == DEPENDENCIES_HEADING && !self.dependency_collapse.is_empty() {
            let titles: Vec<String> = commits.iter().map(ConvCommit::title_as_string).collect();
            let lines = collapse::collapse(&titles, &self.dependency_collapse);

            Some(format!(
                "### {heading}\n\n{}\n",
                lines
                    .iter()
                    .map(|line| match line {
                        collapse::Line::Entry(index) => {
                            format!(" - {}\n", self.entry_title(heading, &commits[*index]))
                        }
                        collapse::Line::Combined(text) => format!(" - {text}\n"),
                    })
                    .collect::<String>()
            ))
        } else {
            Some(format!(
                "### {heading}\n\n{}\n",
                commits
                    .iter()
                    .map(|c| {
                        let reason = match heading {
                            SECURITY_HEADING => c.security_description(),
                            REMOVED_HEADING => c.removed_description(),
                            DEPRECATED_HEADING => c.deprecated_description(),
                            _ => c.breaking_description(),
                        };
                        let description = reason
                            .map(|d| d.lines().map(|l| format!("   {l}\n")).collect::<String>())
                            .unwrap_or_default();
                        format!(" - {}\n{description}", self.entry_title(heading, c))
                    })
                    .collect::<String>()
            ))
        }
    }
}

#[cfg(test)]
mod date_header_tests {
    //! The date in a section header is `YYYY-MM-DD` in UTC, whether the tag is
    //! a new release (dated now) or an existing tag (dated by its commit).
    use std::collections::BTreeMap;

    use git2::{Oid, Repository, Signature, Time};
    use tempfile::TempDir;

    use super::{section_header::SectionHeader, *};
    use crate::test_utils::bracket_utc_today;

    fn section_for(tag: Option<Tag>) -> Section {
        Section::new(tag, &BTreeMap::new(), false, &BTreeMap::new(), false, false)
    }

    /// A repository with one commit at `seconds` (committer offset
    /// `offset_minutes`) and an annotated tag on it.
    fn repo_with_tag(seconds: i64, offset_minutes: i32) -> (TempDir, Repository, Oid) {
        let dir = TempDir::new().expect("temp dir");
        let repo = Repository::init(dir.path()).expect("init repo");
        let sig = Signature::new(
            "Test",
            "test@example.com",
            &Time::new(seconds, offset_minutes),
        )
        .expect("signature");
        let tag_id = {
            let tree_id = repo.index().expect("index").write_tree().expect("tree");
            let tree = repo.find_tree(tree_id).expect("find tree");
            let commit_id = repo
                .commit(Some("HEAD"), &sig, &sig, "chore: test", &tree, &[])
                .expect("commit");
            let commit = repo.find_object(commit_id, None).expect("commit object");
            repo.tag("v1.0.0", &commit, &sig, "v1.0.0", false)
                .expect("annotated tag")
        };
        (dir, repo, tag_id)
    }

    /// As `repo_with_tag`, but the tag is lightweight: its id is the commit's.
    fn repo_with_lightweight_tag(seconds: i64) -> (TempDir, Repository, Oid) {
        let (dir, repo, _) = repo_with_tag(seconds, 0);
        let id = {
            let commit = repo.head().expect("head").peel_to_commit().expect("commit");
            repo.tag_lightweight("v1.0.1", commit.as_object(), false)
                .expect("lightweight tag");
            commit.id()
        };
        (dir, repo, id)
    }

    fn tagged_header(seconds: i64, offset_minutes: i32) -> String {
        let (_dir, repo, tag_id) = repo_with_tag(seconds, offset_minutes);
        let tag = Tag::builder(Some(tag_id), "refs/tags/v1.0.0", &repo)
            .get_date()
            .build();
        SectionHeader::from(&Some(tag)).to_string()
    }

    #[test]
    fn new_release_header_is_dated_today_in_utc() {
        let ((header, section_header), allowed) = bracket_utc_today(|| {
            let tag = Tag::new("1.2.3");
            (
                SectionHeader::from(&Some(tag.clone())).to_string(),
                section_for(Some(tag)).header().to_string(),
            )
        });
        for text in [header, section_header] {
            assert!(
                allowed.iter().any(|d| text == format!("## [1.2.3] - {d}")),
                "{text} not dated one of {allowed:?}"
            );
        }
    }

    #[test]
    fn unreleased_header_has_no_date() {
        let tag = Tag::new("not a version");
        assert_eq!(
            SectionHeader::from(&Some(tag.clone())).to_string(),
            "## [Unreleased] - "
        );
        assert_eq!(
            section_for(Some(tag)).header().to_string(),
            "## [Unreleased] - "
        );
        assert_eq!(SectionHeader::from(&None).to_string(), "## [Unreleased]");
        assert_eq!(section_for(None).header().to_string(), "## [Unreleased]");
    }

    #[test]
    fn existing_tag_is_dated_by_its_commit_in_utc() {
        // Expected dates are fixed Unix times converted by hand, not by a
        // date-time crate. The third commit is 23:30 UTC on 14 Nov 2023 with a
        // +02:00 committer offset: local time is already the 15th, UTC is not.
        for (seconds, offset, expected) in [
            (0, 0, "1970-01-01"),
            (951_782_400, 0, "2000-02-29"),
            (1_700_000_000, 0, "2023-11-14"),
            (1_700_004_600, 120, "2023-11-14"),
        ] {
            let header = tagged_header(seconds, offset);
            assert!(
                header.ends_with(&format!(" - {expected}")),
                "{seconds} (+{offset}m): {header}"
            );
        }
    }

    #[test]
    fn lightweight_tag_is_dated_by_its_commit() {
        let (_dir, repo, id) = repo_with_lightweight_tag(1_700_000_000);
        let tag = Tag::builder(Some(id), "refs/tags/v1.0.1", &repo)
            .get_semver(&crate::change_log_config::ReleasePattern::Prefix(
                "v".to_string(),
            ))
            .get_date()
            .build();
        assert_eq!(
            SectionHeader::from(&Some(tag)).to_string(),
            "## [1.0.1] - 2023-11-14"
        );
    }
}

#[cfg(test)]
mod breaking_tests {
    //! Breaking commits are listed first, under their own heading and nowhere
    //! else, whatever their group or the configured headings.
    use std::collections::BTreeMap;

    use super::*;

    fn section() -> Section {
        let headings = BTreeMap::from([(1, "Added".to_string()), (2, "Fixed".to_string())]);
        let mapping = BTreeMap::from([
            ("feat".to_string(), "Added".to_string()),
            ("fix".to_string(), "Fixed".to_string()),
            ("docs".to_string(), "Documentation".to_string()),
        ]);
        Section::new(None, &headings, false, &mapping, false, false)
    }

    #[test]
    fn breaking_commits_are_listed_first_and_only_there() {
        let mut s = section();
        s.add_commit(Some("feat: add a thing"), None);
        s.add_commit(Some("fix!: change a thing"), None);
        s.add_commit(Some("feat: rework"), Some("BREAKING CHANGE: reworked"));

        let md = s.section_markdown();
        let breaking = md.find("### Breaking Changes").expect("heading");
        assert!(breaking < md.find("### Added").unwrap(), "{md}");
        assert_eq!(1, md.matches("add a thing").count(), "{md}");
        assert_eq!(1, md.matches("change a thing").count(), "{md}");
        assert!(!md.contains("### Fixed"), "{md}");
        let tail = &md[breaking..md.find("### Added").unwrap()];
        assert!(
            tail.contains("change a thing") && tail.contains("rework"),
            "{md}"
        );
    }

    #[test]
    fn breaking_commit_in_unpublished_group_still_appears() {
        let mut s = section();
        s.add_commit(Some("docs!: remove the old guide"), None);

        let md = s.section_markdown();
        assert!(md.contains("### Breaking Changes"), "{md}");
        assert!(md.contains("remove the old guide"), "{md}");
    }

    #[test]
    fn no_breaking_commits_means_no_breaking_heading() {
        let mut s = section();
        s.add_commit(Some("feat: add a thing"), None);

        assert!(!s.section_markdown().contains("Breaking Changes"));
    }

    #[test]
    fn configured_breaking_heading_is_not_rendered_twice() {
        let headings = BTreeMap::from([(1, "Breaking Changes".to_string())]);
        let mut s = Section::new(None, &headings, false, &BTreeMap::new(), false, false);
        s.add_commit(Some("feat!: change a thing"), None);

        assert_eq!(
            1,
            s.section_markdown().matches("### Breaking Changes").count()
        );
    }

    #[test]
    fn footer_description_is_listed_under_the_entry() {
        let mut s = section();
        s.add_commit(
            Some("feat: rework"),
            Some("BREAKING CHANGE: env vars now win\nover config files"),
        );
        s.add_commit(Some("fix!: change a thing"), None);

        let md = s.section_markdown();
        assert!(
            md.contains(" - feat: rework\n   env vars now win\n   over config files\n"),
            "{md}"
        );
        assert!(md.contains(" - fix!: change a thing\n"), "{md}");
    }
}

#[cfg(test)]
mod unrecognised_tests {
    //! Miscellaneous is appended after whatever headings are configured.
    use super::*;

    fn heading_order(headings: &[(u8, &str)]) -> Vec<String> {
        let headings = headings
            .iter()
            .map(|(k, v)| (*k, v.to_string()))
            .collect::<BTreeMap<_, _>>();
        let mut s = Section::new(None, &headings, false, &BTreeMap::new(), false, true);
        s.add_commit(Some("wip: tidy"), None);
        s.add_commit(Some("feat: add"), None);
        s.headings.values().cloned().collect()
    }

    #[test]
    fn miscellaneous_follows_headings_numbered_with_gaps() {
        assert_eq!(
            vec!["Added", "Miscellaneous"],
            heading_order(&[(10, "Added")])
        );
    }

    #[test]
    fn miscellaneous_does_not_replace_a_heading() {
        assert_eq!(
            vec!["Added", "Fixed", "Miscellaneous"],
            heading_order(&[(1, "Added"), (3, "Fixed")])
        );
    }
}

#[cfg(test)]
mod advisory_tests {
    //! A commit that names an advisory is listed under `Security` when that
    //! group is published, whatever its type.
    use std::collections::BTreeMap;

    use super::*;

    const DEFAULTS: [&str; 3] = [
        r"\bRUSTSEC-\d{4}-\d{4}\b",
        r"\bCVE-\d{4}-\d{4,}\b",
        r"\bGHSA-[0-9a-z]{4}-[0-9a-z]{4}-[0-9a-z]{4}\b",
    ];

    fn section_with(headings: &[&str], templates: &[&str]) -> Section {
        let headings: BTreeMap<u8, String> = headings
            .iter()
            .enumerate()
            .map(|(i, h)| (i as u8 + 1, h.to_string()))
            .collect();
        let mapping = BTreeMap::from([
            ("feat".to_string(), "Added".to_string()),
            ("fix".to_string(), "Fixed".to_string()),
            ("chore".to_string(), "Chore".to_string()),
        ]);
        let advisories = RegexSet::new(templates).ok();

        Section::new(None, &headings, true, &mapping, false, false).with_advisories(&advisories)
    }

    fn section() -> Section {
        section_with(&["Added", "Fixed", "Security"], &DEFAULTS)
    }

    /// The commits listed under `heading`, as text.
    fn under(md: &str, heading: &str) -> String {
        let Some(start) = md.find(&format!("### {heading}")) else {
            return String::new();
        };
        let rest = &md[start + 4..];
        let end = rest.find("### ").unwrap_or(rest.len());
        rest[..end].to_string()
    }

    #[test]
    fn an_id_in_the_subject_lists_the_commit_under_security() {
        let mut s = section();
        s.add_commit(
            Some("fix(deps): bump crossbeam-epoch (RUSTSEC-2026-0204)"),
            None,
        );
        s.add_commit(Some("fix: an ordinary fix"), None);

        let md = s.section_markdown();
        assert!(under(&md, "Security").contains("crossbeam-epoch"), "{md}");
        assert!(!under(&md, "Fixed").contains("crossbeam-epoch"), "{md}");
        assert!(under(&md, "Fixed").contains("an ordinary fix"), "{md}");
        assert!(md.contains("Security[1]"), "{md}");
    }

    #[test]
    fn an_id_in_the_body_lists_the_commit_under_security() {
        let mut s = section();
        s.add_commit(
            Some("fix: update anyhow"),
            Some("Fixes CVE-2026-12345 in the parser."),
        );

        let md = s.section_markdown();
        assert!(under(&md, "Security").contains("update anyhow"), "{md}");
        assert!(!under(&md, "Fixed").contains("update anyhow"), "{md}");
    }

    #[test]
    fn text_that_is_not_an_id_leaves_the_commit_where_it_is() {
        let mut s = section();
        s.add_commit(
            Some("fix: bump x"),
            Some("see RUSTSEC-26-1 and GHSA-ABCD-1234-WXYZ"),
        );

        let md = s.section_markdown();
        assert!(under(&md, "Fixed").contains("bump x"), "{md}");
        assert!(!md.contains("### Security"), "{md}");
    }

    #[test]
    fn a_type_that_is_not_published_does_not_hide_an_advisory_fix() {
        let mut s = section();
        s.add_commit(Some("chore(deps): bump y (GHSA-abcd-1234-wxyz)"), None);
        s.add_commit(Some("chore: tidy"), None);

        let md = s.section_markdown();
        assert!(under(&md, "Security").contains("bump y"), "{md}");
        assert!(!md.contains("tidy"), "{md}");
    }

    #[test]
    fn a_commit_that_is_not_conventional_is_listed_too() {
        let mut s = section();
        s.add_commit(Some("update anyhow to fix RUSTSEC-2026-0190"), None);

        let md = s.section_markdown();
        assert!(under(&md, "Security").contains("update anyhow"), "{md}");
    }

    #[test]
    fn a_breaking_commit_stays_under_breaking_changes() {
        let mut s = section();
        s.add_commit(Some("fix!: rework parsing (RUSTSEC-2026-0204)"), None);

        let md = s.section_markdown();
        assert!(
            under(&md, "Breaking Changes").contains("rework parsing"),
            "{md}"
        );
        assert!(!md.contains("### Security"), "{md}");
        assert_eq!(1, md.matches("rework parsing").count(), "{md}");
    }

    #[test]
    fn without_the_security_heading_the_commit_keeps_its_group() {
        let mut s = section_with(&["Added", "Fixed"], &DEFAULTS);
        s.add_commit(Some("fix: bump x (RUSTSEC-2026-0204)"), None);

        let md = s.section_markdown();
        assert!(under(&md, "Fixed").contains("bump x"), "{md}");
        assert!(!md.contains("### Security"), "{md}");
    }

    #[test]
    fn no_templates_means_the_rule_is_off() {
        let mut s = section_with(&["Added", "Fixed", "Security"], &[]);
        s.add_commit(Some("fix: bump x (RUSTSEC-2026-0204)"), None);

        let md = s.section_markdown();
        assert!(under(&md, "Fixed").contains("bump x"), "{md}");
        assert!(!md.contains("### Security"), "{md}");
    }

    #[test]
    fn a_template_of_the_user_recognises_another_id() {
        let mut s = section_with(&["Added", "Fixed", "Security"], &[r"\bOSV-\d+\b"]);
        s.add_commit(Some("fix: bump x (OSV-123)"), None);
        s.add_commit(Some("fix: bump y (RUSTSEC-2026-0204)"), None);

        let md = s.section_markdown();
        assert!(under(&md, "Security").contains("bump x"), "{md}");
        assert!(under(&md, "Fixed").contains("bump y"), "{md}");
    }
}

#[cfg(test)]
mod lifecycle_tests {
    //! A `Removed:` or `Deprecated:` footer lists the commit under that heading
    //! whatever its type, with its text printed under the entry. A breaking
    //! commit stays under `Breaking Changes`, and a heading that is not published
    //! leaves the commit in its own group.
    use std::collections::BTreeMap;

    use super::*;

    fn section_with(headings: &[&str]) -> Section {
        let headings: BTreeMap<u8, String> = headings
            .iter()
            .enumerate()
            .map(|(i, h)| (i as u8 + 1, h.to_string()))
            .collect();
        let mapping = BTreeMap::from([
            ("fix".to_string(), "Fixed".to_string()),
            ("refactor".to_string(), "Changed".to_string()),
        ]);

        Section::new(None, &headings, true, &mapping, false, false)
    }

    fn section() -> Section {
        section_with(&[
            "Added",
            "Changed",
            "Fixed",
            "Deprecated",
            "Removed",
            "Security",
            "Dependencies",
        ])
    }

    #[test]
    fn a_removed_footer_lists_the_commit_under_removed_with_its_text() {
        let mut s = section();
        s.add_commit(
            Some("refactor: drop the flag"),
            Some("Long text that is not printed.\n\nRemoved: `--old`, use `--new`\n\nRefs: #1"),
        );

        let md = s.section_markdown();
        assert!(
            md.contains("### Removed\n\n - refactor: drop the flag\n   `--old`, use `--new`\n"),
            "{md}"
        );
        assert!(!md.contains("### Changed"), "{md}");
        assert!(!md.contains("Long text"), "{md}");
    }

    #[test]
    fn a_deprecated_footer_lists_the_commit_under_deprecated_with_its_text() {
        let mut s = section();
        s.add_commit(
            Some("feat: add --new"),
            Some("Deprecated: `--old` goes in 1.0"),
        );

        let md = s.section_markdown();
        assert!(
            md.contains("### Deprecated\n\n - feat: add --new\n   `--old` goes in 1.0\n"),
            "{md}"
        );
        assert!(!md.contains("### Added"), "{md}");
    }

    #[test]
    fn a_footer_without_text_prints_no_text() {
        let mut s = section();
        s.add_commit(Some("fix: tidy"), Some("Removed:"));

        let md = s.section_markdown();
        assert!(md.contains("### Removed\n\n - fix: tidy\n\n"), "{md}");
    }

    #[test]
    fn a_dependency_scope_comes_before_the_footers() {
        let mut s = section().with_dependency_scopes(&["deps".to_string()]);
        s.add_commit(
            Some("chore(deps): bump foo from 1.0 to 2.0"),
            Some("Release notes\n\nRemoved: legacy API"),
        );

        let md = s.section_markdown();
        assert!(
            md.contains("### Dependencies\n\n - chore(deps): bump foo from 1.0 to 2.0\n"),
            "{md}"
        );
        assert!(!md.contains("### Removed"), "{md}");
        assert!(!md.contains("legacy API"), "{md}");
    }

    #[test]
    fn a_footer_still_decides_for_a_commit_without_a_dependency_scope() {
        let mut s = section().with_dependency_scopes(&["deps".to_string()]);
        s.add_commit(Some("chore(cli): drop a flag"), Some("Removed: `--old`"));

        let md = s.section_markdown();
        assert!(
            md.contains("### Removed\n\n - chore(cli): drop a flag\n"),
            "{md}"
        );
    }

    #[test]
    fn a_line_in_the_prose_of_the_body_is_not_a_footer() {
        let mut s = section();
        s.add_commit(
            Some("fix: tidy imports"),
            Some("Cleanups:\nRemoved: unused import\nAdded: nothing"),
        );

        let md = s.section_markdown();
        assert!(md.contains("### Fixed\n\n - fix: tidy imports\n"), "{md}");
        assert!(!md.contains("### Removed"), "{md}");
    }

    #[test]
    fn a_breaking_commit_stays_under_breaking_changes() {
        let mut s = section();
        s.add_commit(
            Some("feat!: drop the flag"),
            Some("Removed: `--old`\n\nBREAKING CHANGE: `--old` is gone"),
        );

        let md = s.section_markdown();
        assert!(
            md.contains("### Breaking Changes\n\n - feat!: drop the flag\n   `--old` is gone\n"),
            "{md}"
        );
        assert!(!md.contains("### Removed"), "{md}");
    }

    #[test]
    fn a_breaking_marker_alone_keeps_the_commit_under_breaking_changes() {
        let mut s = section();
        s.add_commit(Some("refactor!: drop the flag"), Some("Removed: `--old`"));

        let md = s.section_markdown();
        assert!(md.contains("### Breaking Changes"), "{md}");
        assert!(!md.contains("### Removed"), "{md}");
    }

    #[test]
    fn removed_comes_before_deprecated_when_both_footers_are_there() {
        let mut s = section();
        s.add_commit(
            Some("refactor: swap the flags"),
            Some("Deprecated: `--mid`\nRemoved: `--old`"),
        );

        let md = s.section_markdown();
        assert!(
            md.contains("### Removed\n\n - refactor: swap the flags\n"),
            "{md}"
        );
        assert!(!md.contains("### Deprecated"), "{md}");
    }

    #[test]
    fn security_comes_before_removed() {
        let mut s = section();
        s.add_commit(
            Some("fix: drop the unsafe call"),
            Some("Security: unsound\nRemoved: the unsafe call"),
        );

        let md = s.section_markdown();
        assert!(
            md.contains("### Security\n\n - fix: drop the unsafe call\n"),
            "{md}"
        );
        assert!(!md.contains("### Removed"), "{md}");
    }

    #[test]
    fn a_commit_that_is_not_conventional_is_listed_by_its_footer() {
        let mut s = section();
        s.add_commit(Some("Drop the flag"), Some("Removed: `--old`"));

        let md = s.section_markdown();
        assert!(
            md.contains("### Removed\n\n - Drop the flag\n   `--old`\n"),
            "{md}"
        );
    }

    #[test]
    fn a_heading_that_is_not_published_leaves_the_commit_in_its_own_group() {
        let mut s = section_with(&["Added", "Changed", "Fixed"]);
        s.add_commit(Some("refactor: drop the flag"), Some("Removed: `--old`"));

        let md = s.section_markdown();
        assert!(
            md.contains("### Changed\n\n - refactor: drop the flag\n"),
            "{md}"
        );
        assert!(!md.contains("### Removed"), "{md}");
    }

    #[test]
    fn removed_not_published_falls_to_deprecated_when_that_is() {
        let mut s = section_with(&["Added", "Changed", "Deprecated"]);
        s.add_commit(
            Some("refactor: swap the flags"),
            Some("Deprecated: `--mid`\nRemoved: `--old`"),
        );

        let md = s.section_markdown();
        assert!(
            md.contains("### Deprecated\n\n - refactor: swap the flags\n   `--mid`\n"),
            "{md}"
        );
    }

    #[test]
    fn a_commit_without_a_footer_is_as_it_was() {
        let mut s = section();
        s.add_commit(Some("refactor: tidy"), Some("Mentions Removed: mid-line"));

        let md = s.section_markdown();
        assert!(md.contains("### Changed\n\n - refactor: tidy\n"), "{md}");
        assert!(!md.contains("### Removed"), "{md}");
    }
}

#[cfg(test)]
mod security_reason_tests {
    //! The reason of a `Security:` footer is printed under the entry that is
    //! listed under `Security`, as the description of a breaking change is.
    use std::collections::BTreeMap;

    use super::*;

    fn section() -> Section {
        let headings: BTreeMap<u8, String> = ["Added", "Fixed", "Security"]
            .iter()
            .enumerate()
            .map(|(i, h)| (i as u8 + 1, h.to_string()))
            .collect();
        let mapping = BTreeMap::from([("fix".to_string(), "Fixed".to_string())]);
        let advisories = RegexSet::new([r"\bRUSTSEC-\d{4}-\d{4}\b"]).ok();

        Section::new(None, &headings, true, &mapping, false, false).with_advisories(&advisories)
    }

    #[test]
    fn the_reason_is_printed_under_the_security_entry() {
        let mut s = section();
        s.add_commit(
            Some("chore(deny): accept RUSTSEC-2026-0001"),
            Some("Long text that is not printed.\n\nSecurity: dev dependency only,\nnot reachable from the tool\n\nRefs: #1"),
        );

        let md = s.section_markdown();
        assert!(
            md.contains(
                " - chore(deny): accept RUSTSEC-2026-0001\n   dev dependency only,\n   not reachable from the tool\n"
            ),
            "{md}"
        );
        assert!(!md.contains("Long text"), "{md}");
    }

    #[test]
    fn an_entry_without_the_footer_is_as_it_was() {
        let mut s = section();
        s.add_commit(Some("fix: bump x (RUSTSEC-2026-0204)"), Some("Some body"));

        let md = s.section_markdown();
        assert!(
            md.contains(" - fix: bump x (RUSTSEC-2026-0204)\n\n"),
            "{md}"
        );
    }

    #[test]
    fn a_footer_lists_the_commit_under_security_whatever_its_type() {
        let mut s = section();
        s.add_commit(
            Some("fix: tidy"),
            Some("Security: closes a reported weakness"),
        );

        let md = s.section_markdown();
        assert!(
            md.contains("### Security\n\n - fix: tidy\n   closes a reported weakness\n"),
            "{md}"
        );
        assert!(!md.contains("### Fixed"), "{md}");
    }

    #[test]
    fn a_line_of_prose_is_not_a_security_footer() {
        let mut s = section();
        s.add_commit(
            Some("fix: tidy"),
            Some("Cleanups:\nSecurity: all good\nAdded: nothing"),
        );

        let md = s.section_markdown();
        assert!(md.contains("### Fixed\n\n - fix: tidy\n\n"), "{md}");
        assert!(!md.contains("### Security"), "{md}");
        assert!(!md.contains("all good"), "{md}");
    }

    #[test]
    fn a_footer_without_a_reason_lists_the_commit_and_prints_no_reason() {
        let mut s = section();
        s.add_commit(Some("fix: tidy"), Some("Security:"));

        let md = s.section_markdown();
        assert!(md.contains("### Security\n\n - fix: tidy\n\n"), "{md}");
    }

    #[test]
    fn a_commit_that_is_not_conventional_is_listed_by_its_footer() {
        let mut s = section();
        s.add_commit(Some("Tighten the parser"), Some("Security: a reason"));

        let md = s.section_markdown();
        assert!(md.contains("### Security"), "{md}");
        assert!(md.contains("Tighten the parser\n   a reason\n"), "{md}");
    }

    #[test]
    fn without_the_security_heading_the_footer_keeps_the_commit_in_its_group() {
        let headings: BTreeMap<u8, String> = [(1, "Fixed".to_string())].into();
        let mapping = BTreeMap::from([("fix".to_string(), "Fixed".to_string())]);
        let mut s = Section::new(None, &headings, true, &mapping, false, false);
        s.add_commit(Some("fix: tidy"), Some("Security: not shown here"));

        let md = s.section_markdown();
        assert!(md.contains("### Fixed\n\n - fix: tidy\n\n"), "{md}");
        assert!(!md.contains("not shown here"), "{md}");
    }

    #[test]
    fn a_breaking_commit_shows_its_breaking_description_only() {
        let mut s = section();
        s.add_commit(
            Some("fix!: rework (RUSTSEC-2026-0204)"),
            Some("BREAKING CHANGE: the old API is gone\n\nSecurity: a reason"),
        );

        let md = s.section_markdown();
        assert!(md.contains("the old API is gone"), "{md}");
        assert!(!md.contains("a reason"), "{md}");
    }

    #[test]
    fn a_commit_routed_to_security_by_its_type_shows_the_reason_too() {
        let headings: BTreeMap<u8, String> = [(1, "Security".to_string())].into();
        let mapping = BTreeMap::from([("security".to_string(), "Security".to_string())]);
        let mut s = Section::new(None, &headings, true, &mapping, false, false);
        s.add_commit(
            Some("security: harden the parser"),
            Some("Security: no advisory id needed"),
        );

        let md = s.section_markdown();
        assert!(
            md.contains(" - security: harden the parser\n   no advisory id needed\n"),
            "{md}"
        );
    }
}

#[cfg(test)]
mod chore_tests {
    //! The type `chore` follows the configured mapping like every other type,
    //! and goes to `Chore` when the mapping has no entry for it.
    use std::collections::BTreeMap;

    use super::*;

    fn section(headings: &[&str], mapping: &[(&str, &str)]) -> Section {
        let headings: BTreeMap<u8, String> = headings
            .iter()
            .enumerate()
            .map(|(i, h)| (i as u8 + 1, h.to_string()))
            .collect();
        let mapping: BTreeMap<String, String> = mapping
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();

        Section::new(None, &headings, true, &mapping, false, false)
    }

    #[test]
    fn a_chore_mapped_to_another_group_is_listed_there() {
        let mut s = section(&["Added", "Changed"], &[("chore", "Changed")]);
        s.add_commit(Some("chore: tidy the parser"), None);

        let md = s.section_markdown();
        assert!(md.contains("### Changed"), "{md}");
        assert!(md.contains("chore: tidy the parser"), "{md}");
    }

    #[test]
    fn the_type_is_matched_in_any_case() {
        let mut s = section(&["Added", "Changed"], &[("chore", "Changed")]);
        s.add_commit(Some("Chore: tidy the parser"), None);

        let md = s.section_markdown();
        assert!(md.contains("### Changed"), "{md}");
    }

    #[test]
    fn the_default_mapping_leaves_a_chore_unpublished() {
        let mut s = section(&["Added"], &[("chore", "Chore")]);
        s.add_commit(Some("chore: tidy the parser"), None);

        let md = s.section_markdown();
        assert!(!md.contains("tidy the parser"), "{md}");
    }

    #[test]
    fn a_chore_with_no_mapping_goes_to_the_chore_group() {
        let mut s = section(&["Added", "Chore"], &[]);
        s.add_commit(Some("chore: tidy the parser"), None);

        let md = s.section_markdown();
        assert!(md.contains("### Chore"), "{md}");
        assert!(md.contains("chore: tidy the parser"), "{md}");
    }

    #[test]
    fn a_chore_with_no_mapping_is_not_listed_when_chore_is_not_published() {
        let mut s = section(&["Added", "Miscellaneous"], &[]);
        s.add_commit(Some("chore: tidy the parser"), None);

        let md = s.section_markdown();
        assert!(!md.contains("tidy the parser"), "{md}");
    }
}

#[cfg(test)]
mod dependency_tests {
    //! A commit with a dependency scope is listed under `Dependencies`, whatever
    //! its type, unless it is breaking or it names an advisory; with a
    //! `Security:` footer it is listed under `Security`.
    use std::collections::BTreeMap;

    use super::*;

    fn section_with(headings: &[&str], scopes: &[&str]) -> Section {
        let headings: BTreeMap<u8, String> = headings
            .iter()
            .enumerate()
            .map(|(i, h)| (i as u8 + 1, h.to_string()))
            .collect();
        let mapping = BTreeMap::from([
            ("feat".to_string(), "Added".to_string()),
            ("fix".to_string(), "Fixed".to_string()),
            ("chore".to_string(), "Chore".to_string()),
            ("dependency".to_string(), "Dependencies".to_string()),
        ]);
        let advisories = RegexSet::new([r"\bRUSTSEC-\d{4}-\d{4}\b"]).ok();
        let scopes: Vec<String> = scopes.iter().map(|s| s.to_string()).collect();

        Section::new(None, &headings, true, &mapping, false, false)
            .with_advisories(&advisories)
            .with_dependency_scopes(&scopes)
    }

    fn section() -> Section {
        section_with(&["Added", "Fixed", "Security", "Dependencies"], &["deps"])
    }

    /// The text under `heading`, up to the next heading.
    fn under(md: &str, heading: &str) -> String {
        let Some(start) = md.find(&format!("### {heading}\n")) else {
            return String::new();
        };
        let rest = &md[start + 4..];
        let end = rest.find("### ").unwrap_or(rest.len());
        rest[..end].to_string()
    }

    #[test]
    fn a_commit_with_a_dependency_scope_is_listed_under_dependencies() {
        let mut s = section();
        s.add_commit(Some("fix(deps): update rust crate clap to 4.6.7"), None);
        s.add_commit(Some("chore(deps): lock file maintenance"), None);
        s.add_commit(Some("fix: an ordinary fix"), None);

        let md = s.section_markdown();
        let deps = under(&md, "Dependencies");
        assert!(deps.contains("update rust crate clap"), "{md}");
        assert!(deps.contains("lock file maintenance"), "{md}");
        assert!(!under(&md, "Fixed").contains("clap"), "{md}");
        assert!(under(&md, "Fixed").contains("an ordinary fix"), "{md}");
    }

    #[test]
    fn the_scope_is_matched_in_any_case() {
        let mut s = section();
        s.add_commit(Some("fix(DEPS): update rust crate clap"), None);

        let md = s.section_markdown();
        assert!(under(&md, "Dependencies").contains("clap"), "{md}");
    }

    #[test]
    fn a_scope_that_is_not_listed_keeps_its_group() {
        let mut s = section();
        s.add_commit(Some("fix(parser): handle a case"), None);

        let md = s.section_markdown();
        assert!(under(&md, "Fixed").contains("handle a case"), "{md}");
        assert!(!md.contains("### Dependencies"), "{md}");
    }

    #[test]
    fn with_no_scopes_the_commit_keeps_its_group() {
        let mut s = section_with(&["Added", "Fixed", "Security", "Dependencies"], &[]);
        s.add_commit(Some("fix(deps): update rust crate clap"), None);

        let md = s.section_markdown();
        assert!(under(&md, "Fixed").contains("clap"), "{md}");
        assert!(!md.contains("### Dependencies"), "{md}");
    }

    #[test]
    fn without_the_dependencies_heading_the_commit_keeps_its_group() {
        let mut s = section_with(&["Added", "Fixed", "Security"], &["deps"]);
        s.add_commit(Some("fix(deps): update rust crate clap"), None);

        let md = s.section_markdown();
        assert!(under(&md, "Fixed").contains("clap"), "{md}");
    }

    #[test]
    fn a_breaking_dependency_update_stays_under_breaking_changes() {
        let mut s = section();
        s.add_commit(Some("fix(deps)!: update rust crate clap to 5"), None);
        s.add_commit(
            Some("fix(deps): update rust crate serde"),
            Some("BREAKING CHANGE: the output changes"),
        );

        let md = s.section_markdown();
        assert!(under(&md, "Breaking Changes").contains("clap to 5"), "{md}");
        assert!(
            under(&md, "Breaking Changes").contains("rust crate serde"),
            "{md}"
        );
        assert!(!md.contains("### Dependencies"), "{md}");
    }

    #[test]
    fn an_advisory_id_lists_the_update_under_security() {
        let mut s = section();
        s.add_commit(
            Some("fix(deps): bump crossbeam-epoch (RUSTSEC-2026-0204)"),
            None,
        );

        let md = s.section_markdown();
        assert!(under(&md, "Security").contains("crossbeam-epoch"), "{md}");
        assert!(!md.contains("### Dependencies"), "{md}");
    }

    #[test]
    fn a_security_footer_lists_the_update_under_security_with_its_reason() {
        let mut s = section();
        s.add_commit(
            Some("chore(deps): update rust crate openssl"),
            Some("Security: closes a reported weakness"),
        );
        s.add_commit(Some("chore(deps): update rust crate clap"), None);

        let md = s.section_markdown();
        assert!(
            under(&md, "Security").contains(
                "chore(deps): update rust crate openssl\n   closes a reported weakness\n"
            ),
            "{md}"
        );
        assert!(
            under(&md, "Dependencies").contains("rust crate clap"),
            "{md}"
        );
        assert!(!under(&md, "Dependencies").contains("openssl"), "{md}");
    }

    #[test]
    fn a_security_footer_moves_a_commit_that_has_no_dependency_scope() {
        let mut s = section();
        s.add_commit(
            Some("fix(parser): handle a case"),
            Some("Security: a reason"),
        );

        let md = s.section_markdown();
        assert!(under(&md, "Security").contains("handle a case"), "{md}");
        assert!(!under(&md, "Fixed").contains("handle a case"), "{md}");
    }

    #[test]
    fn a_bare_security_footer_lists_a_dependency_update_under_security() {
        let mut s = section();
        s.add_commit(
            Some("chore(deps): update rust crate openssl"),
            Some("Security:"),
        );

        let md = s.section_markdown();
        assert!(
            under(&md, "Security").contains("rust crate openssl"),
            "{md}"
        );
        assert!(!md.contains("### Dependencies"), "{md}");
    }

    #[test]
    fn scope_names_are_trimmed_and_blank_ones_are_ignored() {
        let mut s = section_with(
            &["Added", "Fixed", "Security", "Dependencies"],
            &[" deps ", "", "  "],
        );
        s.add_commit(Some("fix(deps): update rust crate clap"), None);
        s.add_commit(Some("fix(parser): handle a case"), None);

        let md = s.section_markdown();
        assert!(
            under(&md, "Dependencies").contains("rust crate clap"),
            "{md}"
        );
        assert!(under(&md, "Fixed").contains("handle a case"), "{md}");
    }

    #[test]
    fn a_security_footer_without_the_security_heading_keeps_the_update_in_dependencies() {
        let mut s = section_with(&["Added", "Fixed", "Dependencies"], &["deps"]);
        s.add_commit(
            Some("chore(deps): update rust crate openssl"),
            Some("Security: closes a reported weakness"),
        );

        let md = s.section_markdown();
        assert!(under(&md, "Dependencies").contains("openssl"), "{md}");
    }

    #[test]
    fn a_dependency_update_that_is_not_conventional_keeps_its_group() {
        let mut s = section();
        s.add_commit(Some("update rust crate clap (deps)"), None);

        let md = s.section_markdown();
        assert!(!md.contains("### Dependencies"), "{md}");
    }
}

#[cfg(test)]
mod collapse_tests {
    //! The updates under `Dependencies` are listed once per crate, and no other
    //! heading is touched.
    use std::collections::BTreeMap;

    use super::*;

    const PATTERN: &str =
        r"^\w+(?:\([^)]*\))?: update rust crate (?P<crate>\S+) to (?P<version>\S+)$";

    fn section_with(patterns: &[&str]) -> Section {
        let headings: BTreeMap<u8, String> = ["Fixed", "Dependencies"]
            .iter()
            .enumerate()
            .map(|(i, h)| (i as u8 + 1, h.to_string()))
            .collect();
        let mapping = BTreeMap::from([("fix".to_string(), "Fixed".to_string())]);
        let scopes = ["deps".to_string()];
        let patterns: Vec<String> = patterns.iter().map(|p| p.to_string()).collect();

        Section::new(None, &headings, true, &mapping, false, false)
            .with_dependency_scopes(&scopes)
            .with_dependency_collapse(&patterns)
    }

    fn under(md: &str, heading: &str) -> String {
        let Some(start) = md.find(&format!("### {heading}\n")) else {
            return String::new();
        };
        let rest = &md[start + 4..];
        let end = rest.find("### ").unwrap_or(rest.len());
        rest[..end].to_string()
    }

    fn add_updates(s: &mut Section) {
        s.add_commit(Some("fix(deps): update rust crate clap to 4.6.7"), None);
        s.add_commit(Some("fix(deps): update rust crate uuid to 1.29.0"), None);
        s.add_commit(Some("fix(deps): update rust crate clap to 4.6.6"), None);
    }

    #[test]
    fn the_updates_under_dependencies_are_listed_once_per_crate() {
        let mut s = section_with(&[PATTERN]);
        add_updates(&mut s);

        let md = s.section_markdown();

        assert!(
            under(&md, "Dependencies")
                .contains(" - Updated dependencies: clap 4.6.7, uuid 1.29.0\n"),
            "{md}"
        );
        assert!(!md.contains("4.6.6"), "{md}");
    }

    #[test]
    fn the_summary_counts_the_commits_the_line_stands_for() {
        let mut s = section_with(&[PATTERN]);
        add_updates(&mut s);

        assert_eq!("Summary: Dependencies[3]\n\n", s.report_status(true));
    }

    #[test]
    fn without_patterns_every_update_is_listed() {
        let mut s = section_with(&[]);
        add_updates(&mut s);

        let md = s.section_markdown();

        assert!(under(&md, "Dependencies").contains("clap to 4.6.6"), "{md}");
        assert!(!md.contains("Updated dependencies"), "{md}");
    }

    #[test]
    fn entries_under_another_heading_are_not_collapsed() {
        let mut s = section_with(&[PATTERN]);
        s.add_commit(Some("fix: update rust crate clap to 4.6.7"), None);
        s.add_commit(Some("fix: update rust crate uuid to 1.29.0"), None);

        let md = s.section_markdown();

        assert!(under(&md, "Fixed").contains("clap to 4.6.7"), "{md}");
        assert!(under(&md, "Fixed").contains("uuid to 1.29.0"), "{md}");
        assert!(!md.contains("Updated dependencies"), "{md}");
    }

    #[test]
    fn a_pattern_that_is_not_a_regular_expression_is_left_out() {
        let mut s = section_with(&["(", PATTERN]);
        add_updates(&mut s);

        let md = s.section_markdown();

        assert!(
            md.contains("Updated dependencies: clap 4.6.7, uuid 1.29.0"),
            "{md}"
        );
    }
}

#[cfg(test)]
mod entry_prefix_tests {
    //! An entry shows the prefix the setting keeps, and the entries under
    //! `Breaking Changes` keep the full subject.
    use std::collections::BTreeMap;

    use super::*;
    use crate::ChangeLogConfig;

    const PATTERN: &str =
        r"^\w+(?:\([^)]*\))?: update rust crate (?P<crate>\S+) to (?P<version>\S+)$";

    fn section_with(prefix: EntryPrefix) -> Section {
        let headings: BTreeMap<u8, String> = ["Added", "Fixed", "Security", "Dependencies"]
            .iter()
            .enumerate()
            .map(|(i, h)| (i as u8 + 1, h.to_string()))
            .collect();
        let mapping = BTreeMap::from([
            ("feat".to_string(), "Added".to_string()),
            ("fix".to_string(), "Fixed".to_string()),
        ]);
        let advisories = RegexSet::new([r"\bRUSTSEC-\d{4}-\d{4}\b"]).ok();
        let scopes = ["deps".to_string()];

        Section::new(None, &headings, true, &mapping, false, true)
            .with_advisories(&advisories)
            .with_dependency_scopes(&scopes)
            .with_dependency_collapse(&[PATTERN.to_string()])
            .with_entry_prefix(prefix)
    }

    fn under(md: &str, heading: &str) -> String {
        let Some(start) = md.find(&format!("### {heading}\n")) else {
            return String::new();
        };
        let rest = &md[start + 4..];
        let end = rest.find("### ").unwrap_or(rest.len());
        rest[..end].to_string()
    }

    fn markdown(prefix: EntryPrefix, commits: &[(&str, Option<&str>)]) -> String {
        let mut s = section_with(prefix);
        for (summary, body) in commits {
            s.add_commit(Some(summary), *body);
        }
        s.section_markdown()
    }

    #[test]
    fn full_lists_the_subject_as_written() {
        let md = markdown(EntryPrefix::Full, &[("fix(cli): add a flag", None)]);

        assert!(
            under(&md, "Fixed").contains(" - fix(cli): add a flag\n"),
            "{md}"
        );
    }

    #[test]
    fn scope_keeps_the_scope_and_drops_the_type() {
        let md = markdown(
            EntryPrefix::Scope,
            &[("fix(cli): add a flag", None), ("feat: add a thing", None)],
        );

        assert!(under(&md, "Fixed").contains(" - cli: add a flag\n"), "{md}");
        assert!(under(&md, "Added").contains(" - add a thing\n"), "{md}");
    }

    #[test]
    fn none_lists_the_description_only() {
        let md = markdown(EntryPrefix::None, &[("fix(cli): add a flag", None)]);

        assert!(under(&md, "Fixed").contains(" - add a flag\n"), "{md}");
    }

    #[test]
    fn breaking_changes_keep_the_full_subject_whatever_the_setting() {
        for prefix in [EntryPrefix::Full, EntryPrefix::Scope, EntryPrefix::None] {
            let md = markdown(
                prefix,
                &[(
                    "fix(cli)!: drop a flag",
                    Some("BREAKING CHANGE: it is gone"),
                )],
            );

            let breaking = under(&md, "Breaking Changes");
            assert!(
                breaking.contains(" - fix(cli)!: drop a flag\n"),
                "{prefix:?}: {md}"
            );
            assert!(breaking.contains("   it is gone\n"), "{prefix:?}: {md}");
        }
    }

    #[test]
    fn a_commit_that_is_not_conventional_is_unchanged() {
        let md = markdown(EntryPrefix::None, &[("Tighten the parser", None)]);

        assert!(md.contains(" - Tighten the parser\n"), "{md}");
    }

    #[test]
    fn a_security_entry_is_stripped_and_keeps_its_reason() {
        let md = markdown(
            EntryPrefix::None,
            &[(
                "fix(deps): bump crossbeam-epoch (RUSTSEC-2026-0204)",
                Some("Security: not reachable"),
            )],
        );

        assert!(
            under(&md, "Security")
                .contains(" - bump crossbeam-epoch (RUSTSEC-2026-0204)\n   not reachable\n"),
            "{md}"
        );
    }

    #[test]
    fn the_combined_line_has_no_prefix_and_a_lone_crate_is_stripped() {
        let two = markdown(
            EntryPrefix::None,
            &[
                ("fix(deps): update rust crate clap to 4.6.7", None),
                ("fix(deps): update rust crate uuid to 1.29.0", None),
            ],
        );
        let one = markdown(
            EntryPrefix::None,
            &[
                ("fix(deps): update rust crate clap to 4.6.7", None),
                ("fix(deps): update rust crate clap to 4.6.6", None),
            ],
        );

        assert!(
            under(&two, "Dependencies")
                .contains(" - Updated dependencies: clap 4.6.7, uuid 1.29.0\n"),
            "{two}"
        );
        assert!(
            under(&one, "Dependencies").contains(" - update rust crate clap to 4.6.7\n"),
            "{one}"
        );
        assert!(!one.contains("4.6.6"), "{one}");
    }

    #[test]
    fn miscellaneous_keeps_the_full_subject_whatever_the_setting() {
        for prefix in [EntryPrefix::Full, EntryPrefix::Scope, EntryPrefix::None] {
            let md = markdown(
                prefix,
                &[
                    ("wip(cli): half done", None),
                    ("revert: drop a thing", None),
                    ("Tighten the parser", None),
                ],
            );

            let misc = under(&md, "Miscellaneous");
            assert!(
                misc.contains(" - wip(cli): half done\n"),
                "{prefix:?}: {md}"
            );
            assert!(
                misc.contains(" - revert: drop a thing\n"),
                "{prefix:?}: {md}"
            );
            assert!(misc.contains(" - Tighten the parser\n"), "{prefix:?}: {md}");
        }
    }

    /// The default patterns read the gitmoji and the type, and the printed
    /// entry keeps the gitmoji.
    #[test]
    fn a_gitmoji_update_under_dependencies_is_combined_or_stripped_to_its_description() {
        let patterns = ChangeLogConfig::default().dependency_collapse().to_vec();
        let build = |commits: &[&str]| {
            let mut s = section_with(EntryPrefix::None).with_dependency_collapse(&patterns);
            for c in commits {
                s.add_commit(Some(c), None);
            }
            under(&s.section_markdown(), "Dependencies")
        };

        let several = build(&[
            "⬆️ fix(deps): update rust crate clap to 4.6.7",
            ":arrow_up: fix(deps): update rust crate uuid to 1.29.0",
        ]);
        let lone = build(&[
            "⬆️ fix(deps): update rust crate clap to 4.6.7",
            "⬆️ fix(deps): update rust crate clap to 4.6.6",
        ]);

        assert!(
            several.contains(" - Updated dependencies: clap 4.6.7, uuid 1.29.0\n"),
            "{several}"
        );
        assert!(
            lone.contains(" - ⬆️ update rust crate clap to 4.6.7\n"),
            "{lone}"
        );
        assert!(!lone.contains("4.6.6"), "{lone}");
    }

    #[test]
    fn entries_the_patterns_do_not_match_are_stripped_under_dependencies() {
        let md = markdown(
            EntryPrefix::Scope,
            &[
                ("ci(deps): pin the orb", None),
                ("fix(deps): update rust crate clap to 4.6.7", None),
            ],
        );

        assert!(
            under(&md, "Dependencies").contains(" - deps: pin the orb\n"),
            "{md}"
        );
    }
}
