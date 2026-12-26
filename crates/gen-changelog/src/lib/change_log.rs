mod header;
mod link;
mod section;
mod tag;

use std::{
    cmp::min,
    collections::{BTreeSet, HashSet},
    fmt::{Debug, Display},
    path::PathBuf,
};

use git2::Repository;
use header::Header;
use lazy_regex::{Lazy, Regex, lazy_regex, regex::RegexSet};
use link::Link;
use section::{Section, WalkSetup};
use semver::Version;
use tag::Tag;

use crate::{
    ChangeLogConfig, Error, YankedReleases,
    change_log_config::{
        DisplaySections, ReleasePattern, check_collapse_patterns, check_templates,
    },
    package::RustPackage,
};

/// What the unreleased section is compared with in its link.
#[derive(Debug, Clone)]
enum UnreleasedBase {
    /// No release has been made yet.
    NoRelease,
    /// The latest release, by its tag name.
    Release(String),
}

/// default name for the file to save the changelog.
pub const DEFAULT_CHANGELOG_FILENAME: &str = "CHANGELOG.md";

/// Regular expression for the GitHub remote of a repository.
///
/// Accepts the usual spellings, with or without the `.git` suffix or a trailing
/// slash:
/// - HTTPS or HTTP: `https://github.com/owner/repo.git`, optionally with
///   credentials (`https://user:token@github.com/...`), which are never captured
/// - SCP style: `git@github.com:owner/repo.git`
/// - SSH or git URL: `ssh://git@github.com/owner/repo.git`, with an optional
///   port, and `git://github.com/owner/repo.git`
///
/// Other hosts and other spellings give no links.
///
/// Captures named groups:
/// - `owner`: The repository owner/organization name must be valid GitHub owner
/// - `repo`: The repository name, which may contain `.`, `_` and `-`
static REMOTE: Lazy<Regex> = lazy_regex!(
    r"^(?:(?:https?|git|ssh)://(?:[^/@\s]+@)?github\.com(?::\d+)?/|(?:[^/@\s:]+@)?github\.com:)(?P<owner>[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,37}[a-zA-Z0-9])?)/(?P<repo>[a-zA-Z0-9_][a-zA-Z0-9._-]*?)(?:\.git)?/?$"
);

/// The main ChangeLog structure that represents a complete changelog document.
///
/// A changelog consists of:
/// - A header with title and description
/// - Multiple sections representing different versions/releases
/// - Links for navigation and references
///
/// # Example
///
/// ```rust,no_run
/// use gen_changelog::ChangeLog;
///
/// let changelog = ChangeLog::builder()
///     .with_header("My Project", &["A description of the project"])
///     .build();
///
/// // Save to CHANGELOG.md
/// changelog
///     .save("CHANGELOG.md")
///     .expect("Failed to save changelog");
/// ```
#[derive(Debug, Clone)]
pub struct ChangeLog {
    /// The changelog header containing title and description
    header: Header,
    /// Collection of version sections in chronological order
    sections: Vec<Section>,
    /// Reference links used throughout the changelog
    links: Vec<Link>,
    pkg_root: PathBuf,
}

impl ChangeLog {
    /// Creates a new ChangeLogBuilder for constructing a ChangeLog.
    ///
    /// This is the preferred way to create a new ChangeLog instance,
    /// as it provides a fluent interface for configuration.
    ///
    /// # Returns
    ///
    /// A new `ChangeLogBuilder` instance with default values.
    ///
    /// # Example
    ///
    /// ```rust
    /// use gen_changelog::ChangeLog;
    ///
    /// let changelog = ChangeLog::builder()
    ///     .with_header("My Project", &["Project description"])
    ///     .build();
    /// ```
    pub fn builder() -> ChangeLogBuilder {
        ChangeLogBuilder::new()
    }

    /// The number of commits left out of the change log because their type is
    /// not recognised, or because they are not conventional commits.
    ///
    /// Always zero when unrecognised commits are listed (see
    /// [`ChangeLogBuilder::with_include_unrecognised_commits`]). Commits in
    /// groups that are recognised but not published, such as `chore`, are not
    /// counted: leaving those out is the configured behaviour.
    pub fn unlisted_commits(&self) -> usize {
        self.sections.iter().map(Section::unlisted_commits).sum()
    }

    /// Writes the changelog to a file named "CHANGELOG.md" in the current
    /// directory.
    ///
    /// This method serializes the entire changelog structure to markdown format
    /// and saves it to the filesystem.
    ///
    /// # Returns
    ///
    /// - `Ok(())` if the file was written successfully
    /// - `Err(Error)` if there was an I/O error during writing
    ///
    /// # Errors
    ///
    /// This function will return an error if:
    /// - The file cannot be created or written to
    /// - There are insufficient permissions to write to the directory
    /// - The disk is full
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// use gen_changelog::ChangeLog;
    ///
    /// let changelog = ChangeLog::builder().build();
    /// changelog
    ///     .save("CHANGELOG.md")
    ///     .expect("Failed to save changelog");
    /// ```
    pub fn save(&self, name: &str) -> Result<(), Error> {
        log::debug!("package root is `{}`", self.pkg_root.display());
        let path = self.pkg_root.join(name);
        log::debug!("path to changelog is `{}`", path.display());
        std::fs::write(path, self.to_string().as_str())?;
        Ok(())
    }
}

impl Display for ChangeLog {
    /// Formats the ChangeLog as a markdown string.
    ///
    /// The output format follows the Keep a Changelog specification:
    /// - Header section with title and description
    /// - Version sections in reverse chronological order
    /// - Reference links at the bottom
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let sections = self
            .sections
            .iter()
            .map(|s| s.to_string())
            .collect::<String>();
        let links = self.links.iter().map(|s| s.to_string()).collect::<String>();
        writeln!(f, "{}\n{}{}", self.header, sections, links)
    }
}

/// Builder pattern implementation for constructing ChangeLog instances.
///
/// The ChangeLogBuilder provides a fluent interface for configuring and
/// building changelog documents. It handles Git repository analysis,
/// version tag processing, and link generation.
///
/// # Example
///
/// ```rust,ignore
/// use git2::Repository;
/// use gen_changelog::{ChangeLog, ChangeLogConfig};
///
/// # fn main()  -> Result<(), Box<dyn std::error::Error>>  {
/// let repo = Repository::open(".")?;
/// let config = ChangeLogConfig::default();
///
/// let changelog = ChangeLog::builder()
///     .with_config(config)
///     .with_header("My Project", &["A great project"])
///     .walk_repository(&repo)?
///     .build();
/// # Ok(())
/// # }
/// ```
pub struct ChangeLogBuilder {
    /// Repository owner (GitHub username or organization)
    owner: String,
    /// Repository name
    repo: String,
    /// Rust Package data used to identify the correct commits for a package
    rust_package: Option<RustPackage>,
    /// Changelog header
    header: Header,
    /// Version sections
    sections: Vec<Section>,
    /// Whether to include summary information
    summary_flag: bool,
    /// Whether to include merge commits
    include_merge_commits: bool,
    /// Whether to list unrecognised and non-conventional commits
    include_unrecognised_commits: bool,
    /// Whether the releases before a package's own tags are written even when
    /// no commit relates to the package
    keep_earlier_releases: bool,
    /// The names of those earlier releases' tags, as the repository gives them
    earlier_releases: HashSet<String>,
    /// The releases that were yanked
    yanked_releases: YankedReleases,
    /// Reference links
    links: Vec<Link>,
    /// What the unreleased link compares with, kept so that the link can be
    /// renamed to the next version.
    unreleased_base: Option<UnreleasedBase>,
    /// Configuration for changelog generation
    config: ChangeLogConfig,
    /// Name of the package being generated for, used to restrict release tags
    /// to that package's `<package>-v*` family (issue #274).
    package_name: Option<String>,
    /// Absolute path to the repository working directory. The changelog output
    /// path is anchored to this so `save` is independent of the current working
    /// directory (issue #284).
    repository_root: Option<PathBuf>,
}

impl Debug for ChangeLogBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChangeLogBuilder")
            .field("owner", &self.owner)
            .field("repo", &self.repo)
            .field("header", &self.header)
            .field("sections", &self.sections)
            .field("links", &self.links)
            .finish()
    }
}

impl ChangeLogBuilder {
    /// Creates a new ChangeLogBuilder with default values.
    ///
    /// All fields are initialized to their default states:
    /// - Empty owner and repo strings
    /// - Default header
    /// - Empty sections and links vectors
    /// - Summary flag set to false
    /// - Default configuration
    pub(crate) fn new() -> ChangeLogBuilder {
        ChangeLogBuilder {
            owner: String::default(),
            repo: String::default(),
            rust_package: None,
            header: Header::default(),
            links: Vec::new(),
            unreleased_base: None,
            sections: Vec::default(),
            summary_flag: bool::default(),
            include_merge_commits: bool::default(),
            include_unrecognised_commits: bool::default(),
            keep_earlier_releases: bool::default(),
            earlier_releases: HashSet::new(),
            yanked_releases: YankedReleases::default(),
            config: ChangeLogConfig::default(),
            package_name: None,
            repository_root: None,
        }
    }

    /// Constructs the final ChangeLog from the builder configuration.
    ///
    /// This method consumes the builder's current state and creates
    /// an immutable ChangeLog instance.
    ///
    /// # Returns
    ///
    /// A new `ChangeLog` instance with the current builder configuration.
    pub fn build(&self) -> ChangeLog {
        // A link definition goes with its heading: a section that has no text
        // has no definition either.
        let written: HashSet<String> = self
            .sections
            .iter()
            .filter(|section| section.is_written())
            .map(Section::anchor)
            .collect();
        let links = self
            .links
            .iter()
            .filter(|link| written.contains(link.anchor()))
            .cloned()
            .collect();

        ChangeLog {
            header: self.header.clone(),
            sections: self.sections.clone(),
            links,
            pkg_root: self.package_root(),
        }
    }

    /// Computes the directory the changelog is written into.
    ///
    /// The package root (`rp.root`) is stored relative to the repository (e.g.
    /// `crates/foo`), so it is anchored to the repository working directory when
    /// known. This keeps `ChangeLog::save` independent of the current working
    /// directory — e.g. a per-crate release hook that runs from the crate
    /// directory still writes to `<repo>/crates/foo/CHANGELOG.md` (issue #284).
    ///
    /// When the repository root is unknown, falls back to the previous
    /// CWD-relative behaviour.
    fn package_root(&self) -> PathBuf {
        let base = self.repository_root.clone().unwrap_or_default();
        match &self.rust_package {
            Some(rp) => base.join(&rp.root),
            None => base,
        }
    }

    /// The templates of the configuration, compiled. A configuration read from
    /// a file or set through `set_advisory_templates` is checked already; one
    /// read with serde alone is checked here.
    fn advisories(&self) -> Result<Option<RegexSet>, Error> {
        for (kind, groups) in self.config.duplicate_types() {
            log::warn!(
                "the type `{kind}` is in the groups {}; its commits go to `{}`",
                groups.join(", "),
                groups.last().map_or("", String::as_str)
            );
        }

        let templates = self.config.advisory_templates();
        check_templates(templates)?;

        Ok(RegexSet::new(templates).ok())
    }

    /// Sets a custom configuration for changelog generation.
    ///
    /// The configuration controls various aspects of changelog generation
    /// including section display limits, grouping rules, and formatting
    /// options.
    ///
    /// # Arguments
    ///
    /// * `config` - The custom ChangeLogConfig to use
    ///
    /// # Returns
    ///
    /// A mutable reference to self for method chaining.
    ///
    /// # Example
    ///
    /// ```rust
    /// use gen_changelog::{ChangeLog, ChangeLogConfig};
    ///
    /// let config = ChangeLogConfig::default();
    /// let builder = ChangeLog::builder().with_config(config);
    /// ```
    pub fn with_config(&mut self, config: ChangeLogConfig) -> &mut Self {
        self.include_merge_commits = config.include_merge_commits();
        self.include_unrecognised_commits = config.include_unrecognised_commits();
        self.config = config;
        log::trace!("current config: {:?}", self.config);
        self
    }

    /// Sets the changelog header with a title and description paragraphs.
    ///
    /// The header appears at the top of the changelog and typically contains
    /// the project name and a brief description.
    ///
    /// # Arguments
    ///
    /// * `title` - The main title for the changelog
    /// * `paragraphs` - Array of description paragraphs
    ///
    /// # Returns
    ///
    /// A mutable reference to self for method chaining.
    ///
    /// # Example
    ///
    /// ```rust
    /// use gen_changelog::ChangeLog;
    ///
    /// let builder = ChangeLog::builder().with_header(
    ///     "My Awesome Project",
    ///     &[
    ///         "This project does amazing things",
    ///         "Version history below",
    ///     ],
    /// );
    /// ```
    pub fn with_header(&mut self, title: &str, paragraphs: &[&str]) -> &mut Self {
        self.header = Header::new(title, paragraphs);
        self
    }

    /// Enables or disables summary information in changelog sections.
    ///
    /// When enabled, sections may include additional summary statistics
    /// or metadata about the changes in that version.
    ///
    /// # Arguments
    ///
    /// * `value` - Whether to include summary information
    ///
    /// # Returns
    ///
    /// A mutable reference to self for method chaining.
    pub fn with_summary_flag(&mut self, value: bool) -> &mut Self {
        self.summary_flag = value;
        self
    }

    /// Add the package root and dependencies to the configuration
    pub fn with_rust_package(&mut self, rust_package: Option<RustPackage>) -> &mut Self {
        self.rust_package = rust_package;
        self
    }

    /// Sets the package name used to restrict release tags to that package's
    /// `<package>-v*` family.
    ///
    /// This is required for [`ReleasePattern::PackagePrefix`] to match: the
    /// captured package segment of each tag is compared against this name so
    /// that only the selected package's release tags become changelog
    /// boundaries, ignoring workspace shadow `v*` tags (issue #274). Has no
    /// effect under the default [`ReleasePattern::Prefix`].
    ///
    /// [`ReleasePattern::PackagePrefix`]: crate::ReleasePattern::PackagePrefix
    /// [`ReleasePattern::Prefix`]: crate::ReleasePattern::Prefix
    pub fn with_package_name(&mut self, name: Option<String>) -> &mut Self {
        self.package_name = name;
        self
    }

    /// Sets the repository working directory that the changelog output path is
    /// anchored to.
    ///
    /// Prefer an absolute path so [`ChangeLog::save`] is independent of the
    /// current working directory (issue #284). When left unset,
    /// [`walk_repository`](Self::walk_repository) populates it from the
    /// repository's working directory; if that is also unavailable the output
    /// path falls back to being relative to the current directory.
    pub fn with_repository_root(&mut self, root: Option<PathBuf>) -> &mut Self {
        self.repository_root = root;
        self
    }

    /// Sets whether merge commits should be included in the changelog.
    ///
    /// Merge commits (commits with two or more parents) are excluded by
    /// default.
    pub fn with_include_merge_commits(&mut self, value: bool) -> &mut Self {
        self.include_merge_commits = value;
        self
    }

    /// Whether the releases before a package's own tags are written even when
    /// no commit relates to the package.
    ///
    /// With a package selected, a release tagged `<prefix><version>` before the
    /// package's first own tag is kept as a release, but it is written only
    /// when a commit in it relates to the package. A package whose directory
    /// was adopted late, so that its earlier commits are elsewhere, has no
    /// such commits; with this set, each of those releases has its heading, the
    /// line `No notable changes.` and its link, so that every version of the
    /// package is in its change log. The default is `false`.
    pub fn with_keep_earlier_releases(&mut self, value: bool) -> &mut Self {
        self.keep_earlier_releases = value;
        self
    }

    /// Sets the releases that were yanked.
    ///
    /// Each of them stays in the change log, and its heading is marked
    /// `[YANKED]`, as Keep a Changelog asks. A version that is not a release of
    /// the repository is reported in the log and has no other effect. By
    /// default no release is yanked.
    pub fn with_yanked_releases(&mut self, yanked_releases: YankedReleases) -> &mut Self {
        self.yanked_releases = yanked_releases;
        self
    }

    /// Sets whether commits with an unrecognised type, and commits that are not
    /// conventional commits, are listed under `Miscellaneous`.
    ///
    /// They are left out by default; see [`ChangeLog::unlisted_commits`].
    pub fn with_include_unrecognised_commits(&mut self, value: bool) -> &mut Self {
        self.include_unrecognised_commits = value;
        self
    }

    /// Analyses a Git repository to populate changelog sections and links.
    ///
    /// This method performs the core changelog generation logic:
    /// 1. Extracts remote repository details (owner/repo)
    /// 2. Identifies and sorts version tags
    /// 3. Creates sections for each version
    /// 4. Generates comparison links between versions
    ///
    /// # Arguments
    ///
    /// * `repository` - A reference to the Git repository to analyze
    ///
    /// # Returns
    ///
    /// - `Ok(&mut Self)` for method chaining if successful
    /// - `Err(Error)` if repository analysis fails
    ///
    /// # Errors
    ///
    /// This method can fail if:
    /// - The repository has no remote origin configured
    /// - The remote URL is not a recognized GitHub format
    /// - Git operations fail (e.g., walking commits, reading tags)
    /// - Repository access permissions are insufficient
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// use git2::Repository;
    /// use gen_changelog::ChangeLog;
    ///
    /// # fn main() -> Result<(), gen_changelog::Error> {
    /// let repo = Repository::open(".")?;
    /// let changelog = ChangeLog::builder()
    ///     .walk_repository(&repo)?
    ///     .build();
    /// # Ok(())
    /// # }
    /// ```
    pub fn walk_repository(&mut self, repository: &Repository) -> Result<&mut Self, Error> {
        // Anchor the output path to the repository so `save` does not depend on
        // the current working directory (issue #284). An explicitly configured
        // root takes precedence.
        if self.repository_root.is_none() {
            if let Some(workdir) = repository.workdir() {
                self.repository_root = Some(workdir.to_path_buf());
            }
        }

        // Links need a GitHub remote. Without one the change log is written
        // without them; only a failure to read the repository is an error.
        match self.get_remote_details(repository) {
            Ok(()) => {}
            Err(
                e @ (Error::UrlNotFound
                | Error::CapturesNotFound
                | Error::OwnerNotFound
                | Error::RepoNotFound),
            ) => {
                log::warn!("no GitHub remote for release links ({e}); links are left out");
                self.owner.clear();
                self.repo.clear();
            }
            Err(e) => return Err(e),
        }

        let version_tags = self.get_version_tags(repository)?;

        let releases: BTreeSet<Version> = version_tags
            .iter()
            .filter_map(|tag| tag.version().cloned())
            .collect();
        for version in self.yanked_releases.unmatched(&releases) {
            log::warn!("yanked version {version} is not a release of this repository");
        }

        let section_limit = match self.config.display_sections() {
            DisplaySections::All => min((version_tags.len() + 1) as u8, u8::MAX),
            DisplaySections::One => 1,
            DisplaySections::Custom(n) => min((version_tags.len() + 1) as u8, *n),
        };

        let mut revwalk = repository.revwalk()?;
        revwalk.set_sorting(git2::Sort::TIME)?;
        let groups_mapping = self.config.groups_mapping();
        let advisories = self.advisories()?;
        check_collapse_patterns(self.config.dependency_collapse())?;

        let mut current_section = Section::new(
            None,
            self.config.headings(),
            self.summary_flag,
            &groups_mapping,
            self.include_merge_commits,
            self.include_unrecognised_commits,
        )
        .with_advisories(&advisories)
        .with_dependency_scopes(self.config.dependency_scopes())
        .with_dependency_collapse(self.config.dependency_collapse())
        .with_entry_prefix(self.config.entry_prefix());

        // Case where no release has been made - no version tags
        if version_tags.is_empty() {
            let setup = WalkSetup::NoReleases;
            current_section.walk_repository(
                &setup,
                repository,
                &mut revwalk,
                &self.rust_package,
            )?;
            self.sections.push(current_section);
            self.set_link(&setup);
        } else {
            // get the unreleased
            let setup = WalkSetup::HeadToRelease(version_tags.first().unwrap());
            current_section.walk_repository(
                &setup,
                repository,
                &mut revwalk,
                &self.rust_package,
            )?;
            self.sections.push(current_section);
            self.set_link(&setup);

            // get the releases
            let mut section_count = 1;
            let mut peekable_tags = version_tags.iter().peekable();
            loop {
                if section_count >= section_limit {
                    break;
                }
                let Some(tag) = peekable_tags.next() else {
                    break;
                };

                let mut section = Section::new(
                    Some(tag.clone()),
                    self.config.headings(),
                    self.summary_flag,
                    &groups_mapping,
                    self.include_merge_commits,
                    self.include_unrecognised_commits,
                )
                .with_advisories(&advisories)
                .with_dependency_scopes(self.config.dependency_scopes())
                .with_dependency_collapse(self.config.dependency_collapse())
                .with_entry_prefix(self.config.entry_prefix());
                if tag
                    .version()
                    .is_some_and(|version| self.yanked_releases.contains(version))
                {
                    section.mark_yanked();
                }

                let next_tag = peekable_tags.peek();

                if let Some(next_tag) = next_tag {
                    let setup = WalkSetup::FromReleaseToRelease(tag, next_tag);
                    section.walk_repository(
                        &setup,
                        repository,
                        &mut revwalk,
                        &self.rust_package,
                    )?;
                    self.set_link(&setup);
                } else {
                    let setup = WalkSetup::ReleaseToStart(tag);
                    section.walk_repository(
                        &setup,
                        repository,
                        &mut revwalk,
                        &self.rust_package,
                    )?;
                    self.set_link(&setup);
                }
                // A release is in the change log whether or not a commit in it
                // relates to the package. The exception is a plain release
                // before the package's own tags, which may not be the
                // package's: it is kept only when asked for.
                if self.keep_earlier_releases || !self.earlier_releases.contains(tag.short_name()) {
                    section.write_when_empty();
                }
                self.sections.push(section);
                section_count += 1;
            }
        }

        Ok(self)
    }

    /// Updates the first (unreleased) section to represent the next version.
    ///
    /// This is typically used when preparing a release to convert the
    /// "Unreleased" section into a specific version section.
    ///
    /// The section's link is renamed to the new version too, and compares the
    /// latest release with the tag the new release will have (the release
    /// prefix, plus the package name in package mode, plus the version). A
    /// value that is not a semantic version leaves the section Unreleased. If
    /// the tag cannot be named (a package release pattern without a package
    /// name) the section is left as it is.
    ///
    /// Call it once, after [`walk_repository`](Self::walk_repository): the link
    /// is renamed from `Unreleased`, so a second call renames the heading but
    /// leaves the link the first call made.
    ///
    /// # Arguments
    ///
    /// * `next_version` - Optional version string to set for the unreleased
    ///   section
    ///
    /// # Returns
    ///
    /// A mutable reference to self for method chaining.
    ///
    /// # Example
    ///
    /// ```rust
    /// use gen_changelog::ChangeLog;
    ///
    /// let version = String::from("1.2.0");
    /// let builder = ChangeLog::builder()
    ///     .update_unreleased_to_next_version(Some(&version));
    /// ```
    pub fn update_unreleased_to_next_version(
        &mut self,
        next_version: Option<&String>,
    ) -> &mut Self {
        if !self.sections.is_empty() {
            if let Some(nv) = next_version {
                // The heading and its link are renamed together or not at all.
                let Some(tag) = self.next_tag_name(nv) else {
                    log::warn!(
                        "cannot name the tag for `{nv}` without a package name; \
                         the unreleased section is left as it is"
                    );
                    return self;
                };

                log::debug!(
                    "Setting unreleased section `{}` to `{nv}`",
                    self.sections[0].header()
                );

                let is_version = self.sections[0].set_version(nv);
                if !is_version {
                    log::warn!(
                        "next version `{nv}` is not a semantic version; \
                         the unreleased section is left as it is"
                    );
                } else if let Some(latest) = self.sections[0]
                    .tag()
                    .and_then(Tag::version)
                    .and_then(|next| self.release_not_before(next))
                {
                    log::warn!(
                        "next version `{nv}` is not greater than the latest release `{latest}`"
                    );
                }

                log::debug!(
                    "Updated unreleased section tag is `{:?}`.",
                    self.sections[0].tag()
                );

                if is_version {
                    self.relink_unreleased(nv, &tag);
                }
            }
        }
        self
    }

    /// The latest release in the change log that `next` does not come after,
    /// by semantic version precedence (build metadata is ignored). A release is
    /// expected to follow the one before it.
    fn release_not_before(&self, next: &semver::Version) -> Option<&semver::Version> {
        self.sections
            .iter()
            .skip(1)
            .filter_map(|section| section.tag().and_then(Tag::version))
            .max_by(|a, b| a.cmp_precedence(b))
            .filter(|latest| next.cmp_precedence(latest).is_le())
    }

    /// Renames the link of the unreleased section to the new version, pointing
    /// at `tag`, the tag the release will have.
    fn relink_unreleased(&mut self, version: &str, tag: &str) {
        let Some(base) = &self.unreleased_base else {
            return;
        };
        let Some(position) = self.links.iter().position(|l| l.anchor() == "Unreleased") else {
            return;
        };

        let repo_url = format!("https://github.com/{}/{}", self.owner, self.repo);
        let url = match base {
            UnreleasedBase::NoRelease => format!("{repo_url}/releases/tag/{tag}"),
            UnreleasedBase::Release(previous) => format!("{repo_url}/compare/{previous}...{tag}"),
        };
        match Link::new(version, &url) {
            Ok(link) => self.links[position] = link,
            Err(e) => log::warn!("could not link the new version {version}: {e}"),
        }
    }

    /// The name of the tag that the release of `version` will have, from the
    /// release pattern and, in package mode, the package name.
    fn next_tag_name(&self, version: &str) -> Option<String> {
        match self.config.release_pattern() {
            ReleasePattern::Prefix(prefix) => Some(format!("{prefix}{version}")),
            ReleasePattern::PackagePrefix(prefix) => self
                .package_name
                .as_ref()
                .map(|package| format!("{package}-{prefix}{version}")),
        }
    }
}

impl ChangeLogBuilder {
    /// Extracts GitHub repository owner and name from the remote origin URL.
    ///
    /// This method reads the Git configuration to find the remote origin URL
    /// and parses it to extract the repository owner and name using the
    /// `REMOTE` regex pattern.
    ///
    /// # Arguments
    ///
    /// * `repository` - The Git repository to analyze
    ///
    /// # Returns
    ///
    /// - `Ok(())` if the remote details were successfully extracted
    /// - `Err(Error)` if extraction fails
    ///
    /// # Errors
    ///
    /// - `Error::UrlNotFound` - No remote origin URL configured
    /// - `Error::CapturesNotFound` - URL doesn't match GitHub format
    /// - `Error::OwnerNotFound` - Owner not captured from URL
    /// - `Error::RepoNotFound` - Repository name not captured from URL
    ///
    /// `walk_repository` treats these four errors as "no links" rather than as
    /// failures.
    fn get_remote_details(&mut self, repository: &Repository) -> Result<(), Error> {
        let config = repository.config()?;
        let url = match config.get_entry("remote.origin.url") {
            Ok(url) => url,
            Err(e) if e.code() == git2::ErrorCode::NotFound => return Err(Error::UrlNotFound),
            Err(e) => return Err(e.into()),
        };
        // git2 0.21: ConfigEntry::value() returns Result<&str, Error>.
        let haystack = url.value().map_err(|_| Error::UrlNotFound)?;

        let captures = REMOTE.captures(haystack);

        let Some(caps) = captures else {
            return Err(Error::CapturesNotFound);
        };

        let Some(owner) = caps.name("owner") else {
            return Err(Error::OwnerNotFound);
        };
        let Some(repo) = caps.name("repo") else {
            return Err(Error::RepoNotFound);
        };

        self.owner = owner.as_str().to_string();
        self.repo = repo.as_str().to_string();

        Ok(())
    }

    /// Creates and stores appropriate links based on the version walk setup.
    ///
    /// Different link types are generated depending on the version range:
    /// - Unreleased: Links to commits on main branch
    /// - Version comparisons: Links to GitHub compare view
    /// - Initial version: Links to release tag
    ///
    /// # Arguments
    ///
    /// * `setup` - The walk setup configuration determining link type
    fn set_link(&mut self, setup: &WalkSetup) {
        if self.owner.is_empty() || self.repo.is_empty() {
            return;
        }

        match setup {
            WalkSetup::NoReleases => {
                let url = format!(
                    "https://github.com/{}/{}/commits/main/",
                    self.owner, self.repo
                );

                let link = Link::new("Unreleased", &url).unwrap();
                self.links.push(link);
                self.unreleased_base = Some(UnreleasedBase::NoRelease);
            }

            WalkSetup::HeadToRelease(tag) => {
                let url = format!(
                    "https://github.com/{}/{}/compare/{}...HEAD",
                    self.owner,
                    self.repo,
                    tag.short_name()
                );
                let link = Link::new("Unreleased", &url).unwrap();
                log::debug!("Head to release link: {link}");
                self.links.push(link);
                self.unreleased_base = Some(UnreleasedBase::Release(tag.short_name().to_string()));
            }

            WalkSetup::FromReleaseToRelease(tag, next_tag) => {
                let tag_version = tag.version().unwrap().to_string();
                let url = format!(
                    "https://github.com/{}/{}/compare/{}...{}",
                    self.owner,
                    self.repo,
                    next_tag.short_name(),
                    tag.short_name()
                );

                let link = Link::new(&tag_version, &url).unwrap();
                self.links.push(link)
            }
            WalkSetup::ReleaseToStart(tag) => {
                let tag_version = tag.version().unwrap().to_string();
                let url = format!(
                    "https://github.com/{}/{}/releases/tag/{}",
                    self.owner,
                    self.repo,
                    tag.short_name()
                );

                let link = Link::new(&tag_version, &url).unwrap();
                self.links.push(link)
            }
        }
    }

    /// The `<prefix><version>` release tags of versions older than the
    /// package's first own tag, in package mode.
    ///
    /// A package that began to be tagged `<package>-<prefix><version>` after
    /// the project had been releasing `<prefix><version>` keeps those earlier
    /// releases. From its first own tag on, a plain tag is another package's
    /// release or shadows the package's own, so it is not used. A package with
    /// no tag of its own has no such point and gets none.
    fn releases_before_the_package_tags_began(
        &self,
        repository: &Repository,
        prefix: &str,
        package_tags: &[Tag],
    ) -> Result<Vec<Tag>, Error> {
        let Some(first_own) = package_tags.iter().filter_map(|t| t.version()).min() else {
            return Ok(Vec::new());
        };

        let plain = ReleasePattern::Prefix(prefix.to_string());
        let mut earlier = self.version_tags_for(repository, &plain)?;
        earlier.retain(|t| t.version().is_some_and(|v| v < first_own));
        Ok(earlier)
    }

    /// Retrieves and processes version tags from the Git repository.
    ///
    /// This method:
    /// 1. Iterates through all repository tags
    /// 2. Identifies which tags represent versions using semantic versioning
    /// 3. Sorts version tags in reverse chronological order (newest first)
    ///
    /// # Arguments
    ///
    /// * `repository` - The Git repository to analyze
    ///
    /// # Returns
    ///
    /// - `Ok(Vec<Tag>)` - Vector of version tags sorted newest to oldest
    /// - `Err(Error)` - If tag processing fails
    fn get_version_tags(&mut self, repository: &Repository) -> Result<Vec<Tag>, Error> {
        let mut version_tags = self.version_tags_for(repository, self.config.release_pattern())?;
        self.earlier_releases.clear();
        if let ReleasePattern::PackagePrefix(prefix) = self.config.release_pattern() {
            let earlier =
                self.releases_before_the_package_tags_began(repository, prefix, &version_tags)?;
            self.earlier_releases
                .extend(earlier.iter().map(|tag| tag.short_name().to_string()));
            version_tags.extend(earlier);
        }
        version_tags.sort_by_key(|k| k.version().unwrap().clone());
        version_tags.reverse();
        log::trace!("Identified {} version tags.", version_tags.len());

        Ok(version_tags)
    }

    /// The tags that `pattern` takes to be releases, in no particular order.
    fn version_tags_for(
        &self,
        repository: &Repository,
        pattern: &ReleasePattern,
    ) -> Result<Vec<Tag>, Error> {
        let mut tags = Vec::new();

        repository.tag_foreach(|id, name| {
            let name = String::from_utf8(name.to_vec()).unwrap_or("invalid utf8".to_string());
            log::trace!("processing {name} as a tag");
            let mut tag_builder = Tag::builder(Some(id), name, repository);
            if let Some(pkg) = &self.package_name {
                tag_builder.set_package(pkg);
            }
            let tag = tag_builder.get_semver(pattern).get_date().build();
            log::trace!(
                "Identified `{}` as version `{:?}`",
                tag.name(),
                if tag.is_version_tag() {
                    tag.version().unwrap().to_string()
                } else {
                    "NOT A VERSION".to_string()
                }
            );
            if tag.is_version_tag() {
                tags.push(tag);
            }
            true
        })?;

        Ok(tags)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use super::*;

    /// Helper function to create a temporary directory for tests
    fn setup_temp_dir() -> TempDir {
        TempDir::new().expect("Failed to create temp directory")
    }

    /// Test the REMOTE regex pattern with various GitHub URL formats
    #[test]
    fn test_remote_regex_patterns() {
        // Test HTTPS URL
        let https_url = "https://github.com/user/repo.git";
        let caps = REMOTE.captures(https_url).unwrap();
        assert_eq!(caps.name("owner").unwrap().as_str(), "user");
        assert_eq!(caps.name("repo").unwrap().as_str(), "repo");

        // Test SSH URL
        let ssh_url = "git@github.com:organization/my-repo.git";
        let caps = REMOTE.captures(ssh_url).unwrap();
        assert_eq!(caps.name("owner").unwrap().as_str(), "organization");
        assert_eq!(caps.name("repo").unwrap().as_str(), "my-repo");

        // Test URL with underscores (not accepted in username)
        let underscore_url = "https://github.com/username/repo_name.git";
        let caps = REMOTE.captures(underscore_url).unwrap();
        assert_eq!(caps.name("owner").unwrap().as_str(), "username");
        assert_eq!(caps.name("repo").unwrap().as_str(), "repo_name");

        // Test invalid URLs
        assert!(
            REMOTE
                .captures("https://gitlab.com/user/repo.git")
                .is_none()
        );
        // The `.git` suffix is optional.
        assert!(REMOTE.captures("https://github.com/user/repo").is_some());
    }

    #[test]
    fn test_changelog_builder_creation() {
        let builder = ChangeLogBuilder::new();

        assert_eq!(builder.owner, "");
        assert_eq!(builder.repo, "");
        assert_eq!(builder.sections.len(), 0);
        assert_eq!(builder.links.len(), 0);
        assert!(!builder.summary_flag);
    }

    #[test]
    fn test_changelog_builder_with_header() {
        let mut builder = ChangeLogBuilder::new();
        builder.with_header(
            "Test Project",
            &["A test project", "With multiple paragraphs"],
        );

        let changelog = builder.build();
        let output = changelog.to_string();
        assert!(output.contains("Test Project"));
    }

    #[test]
    fn test_changelog_builder_with_summary_flag() {
        let mut builder = ChangeLogBuilder::new();
        builder.with_summary_flag(true);

        assert!(builder.summary_flag);

        builder.with_summary_flag(false);
        assert!(!builder.summary_flag);
    }

    #[test]
    fn test_changelog_builder_with_config() {
        let mut builder = ChangeLogBuilder::new();
        let config = ChangeLogConfig::default();

        builder.with_config(config);
        // Test that the config was set (this would require PartialEq on
        // ChangeLogConfig) For now, we just test that the method
        // doesn't panic
    }

    #[test]
    fn test_changelog_display_formatting() {
        let changelog = ChangeLog {
            header: Header::default(),
            sections: Vec::new(),
            links: Vec::new(),
            pkg_root: PathBuf::new(),
        };

        let output = changelog.to_string();
        assert!(!output.is_empty());
        // The exact format depends on Header::default() implementation
    }

    #[test]
    fn test_changelog_save() {
        // `save` writes relative to the current directory when no package root
        // is set, so run inside an isolated temp CWD to avoid writing into the
        // crate directory.
        crate::test_utils::with_isolated_cwd(|temp_path| {
            let changelog = ChangeLog::builder().build();
            let result = changelog.save(DEFAULT_CHANGELOG_FILENAME);

            assert!(result.is_ok());
            assert!(temp_path.join("CHANGELOG.md").exists());

            let content = fs::read_to_string(temp_path.join("CHANGELOG.md")).unwrap();
            assert!(!content.is_empty());
        });
    }

    /// #284: with a package set, `save` must write under the repository root
    /// (`<repo>/<package-root>/<name>`), not relative to the current working
    /// directory — otherwise a per-crate release hook run from the crate dir
    /// writes to the wrong path (or nowhere).
    #[test]
    fn test_save_package_anchored_to_repository_root() {
        let repo = setup_temp_dir();
        let repo_root = repo.path().to_path_buf();
        std::fs::create_dir_all(repo_root.join("crates/foo")).unwrap();

        let mut builder = ChangeLogBuilder::new();
        builder
            .with_header("Foo", &["desc"])
            .with_rust_package(Some(RustPackage {
                name: "foo".to_string(),
                root: "crates/foo".to_string(),
                dependencies: Vec::new(),
            }))
            .with_repository_root(Some(repo_root.clone()));
        let changelog = builder.build();

        // Save from an unrelated working directory.
        crate::test_utils::with_isolated_cwd(|_| {
            changelog.save("CHANGELOG.md").expect("save should succeed");
        });

        let expected = repo_root.join("crates/foo/CHANGELOG.md");
        assert!(
            expected.exists(),
            "expected changelog at {} (anchored to repo root), not relative to CWD",
            expected.display()
        );
    }

    #[test]
    fn test_update_unreleased_to_next_version() {
        // This test would require setting up sections first
        // For now, we test the method doesn't panic when sections is empty
        let mut builder = ChangeLogBuilder::new();
        let version = String::from("1.0.0");

        // This should not panic even with empty sections
        builder.update_unreleased_to_next_version(Some(&version));
        builder.update_unreleased_to_next_version(None);
    }

    #[test]
    fn test_builder_debug_implementation() {
        let builder = ChangeLogBuilder::new();
        let debug_output = format!("{builder:?}");

        assert!(debug_output.contains("ChangeLogBuilder"));
        assert!(debug_output.contains("owner"));
        assert!(debug_output.contains("repo"));
        assert!(debug_output.contains("header"));
        assert!(debug_output.contains("sections"));
        assert!(debug_output.contains("links"));
    }

    #[test]
    fn test_changelog_clone() {
        let changelog = ChangeLog {
            header: Header::default(),
            sections: Vec::new(),
            links: Vec::new(),
            pkg_root: PathBuf::new(),
        };

        let cloned = changelog.clone();
        assert_eq!(changelog.sections.len(), cloned.sections.len());
        assert_eq!(changelog.links.len(), cloned.links.len());
    }

    #[test]
    fn test_error_recovery() {
        // Test that the system can recover from various error conditions
        let mut builder = ChangeLogBuilder::new();

        // Test with invalid configuration
        // Should not panic and should handle gracefully
        builder.with_summary_flag(true);
    }

    #[test]
    fn test_empty_header() {
        let mut builder = ChangeLogBuilder::new();
        builder.with_header("", &[]);

        let changelog = builder.build();
        let output = changelog.to_string();

        // Should handle empty header gracefully
        assert!(!output.is_empty());
    }

    #[test]
    fn test_very_long_header() {
        let mut builder = ChangeLogBuilder::new();
        let long_title = "A".repeat(1000);
        let long_paragraph = "B".repeat(1000);
        let long_paragraphs: Vec<&str> = vec![&long_paragraph; 10];

        builder.with_header(&long_title, &long_paragraphs);
        let changelog = builder.build();

        // Should handle very long content without issues
        assert!(changelog.to_string().len() > 1000);
    }

    #[test]
    fn test_special_characters_in_header() {
        let mut builder = ChangeLogBuilder::new();
        builder.with_header(
            "Project with éspecial & <characters>",
            &["Description with \"quotes\" and 'apostrophes'"],
        );

        let changelog = builder.build();
        let output = changelog.to_string();

        // Should preserve special characters
        assert!(output.contains("éspecial"));
        assert!(output.contains("&"));
        assert!(output.contains("<characters>"));
    }

    #[test]
    fn test_unicode_handling() {
        let mut builder = ChangeLogBuilder::new();
        builder.with_header(
            "🚀 Project",
            &["Description with emoji 🎉 and unicode ñáéíóú"],
        );

        let changelog = builder.build();
        let output = changelog.to_string();

        // Should handle Unicode properly
        assert!(output.contains("🚀"));
        assert!(output.contains("🎉"));
        assert!(output.contains("ñáéíóú"));
    }

    #[test]
    fn test_multiple_config_updates() {
        let mut builder = ChangeLogBuilder::new();

        // Test multiple configuration updates
        let config1 = ChangeLogConfig::default();
        let config2 = ChangeLogConfig::default();

        builder.with_config(config1);
        builder.with_config(config2);

        // Should handle multiple config updates gracefully
    }

    #[test]
    fn test_version_update_edge_cases() {
        let mut builder = ChangeLogBuilder::new();

        // Test with None
        builder.update_unreleased_to_next_version(None);

        // Test with empty string
        let empty_version = String::new();
        builder.update_unreleased_to_next_version(Some(&empty_version));

        // Test with very long version string
        let long_version = "1.0.0-".to_string() + &"a".repeat(1000);
        builder.update_unreleased_to_next_version(Some(&long_version));

        // Should handle all edge cases without panicking
    }

    #[test]
    fn test_large_changelog_formatting() {
        let mut builder = ChangeLogBuilder::new();
        builder.with_header("Large Project", &["A project with many sections"]);

        // A changelog that has only a header is written out.
        let changelog = builder.build();

        let output = changelog.to_string();

        assert!(!output.is_empty());
    }

    // Concurrency tests (if the code needs to be thread-safe)
    use std::{sync::Arc, thread};

    #[test]
    fn test_concurrent_changelog_creation() {
        let handles: Vec<_> = (0..10)
            .map(|i| {
                thread::spawn(move || {
                    let changelog = ChangeLog::builder()
                        .with_header(&format!("Project {i}"), &[&format!("Desc {i}")])
                        .build();
                    changelog.to_string()
                })
            })
            .collect();

        // Wait for all threads and collect results
        let results: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();

        assert_eq!(results.len(), 10);
        for (i, result) in results.iter().enumerate() {
            assert!(result.contains(&format!("Project {i}")));
        }
    }

    #[test]
    fn test_shared_regex_pattern() {
        // Test that the static REMOTE regex can be used from multiple threads
        let url = Arc::new("https://github.com/user/repo.git".to_string());

        let handles: Vec<_> = (0..5)
            .map(|_| {
                let url_clone = Arc::clone(&url);
                thread::spawn(move || REMOTE.captures(&url_clone).is_some())
            })
            .collect();

        let results: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();

        // All threads should successfully match the URL
        assert!(results.iter().all(|&r| r));
    }

    // Documentation tests (these test the examples in the doc comments)
    // These would normally be handled by `cargo test --doc`
    // but we can add explicit tests for documentation examples

    #[test]
    fn test_basic_usage_example() {
        // Test the example from the ChangeLog documentation
        let changelog = super::ChangeLog::builder()
            .with_header("My Project", &["A description of the project"])
            .build();

        let output = changelog.to_string();
        assert!(output.contains("My Project"));
        assert!(output.contains("A description of the project"));
    }

    #[test]
    fn test_builder_example() {
        // Test the example from the builder() method documentation
        let changelog = super::ChangeLog::builder()
            .with_header("My Project", &["Project description"])
            .build();

        assert!(!changelog.to_string().is_empty());
    }

    #[test]
    fn test_header_example() {
        // Test the example from with_header documentation
        let mut builder = super::ChangeLog::builder();
        builder.with_header(
            "My Awesome Project",
            &["This project does amazing things", "Version history below"],
        );

        let changelog = builder.build();
        let output = changelog.to_string();

        assert!(output.contains("My Awesome Project"));
        assert!(output.contains("This project does amazing things"));
        assert!(output.contains("Version history below"));
    }

    /// Builds a temp git repo carrying two version-tag families at different
    /// commits: a crate tag `gen-circleci-orb-v0.1.0` on commit A and a
    /// workspace shadow tag `v0.1.0` on commit B. Mirrors the jerus-org
    /// workspace layout described in issue #274.
    fn fixture_repo_with_shadow_tags() -> (TempDir, Repository) {
        let td = setup_temp_dir();
        let repo = Repository::init(td.path()).expect("init repo");
        {
            let mut cfg = repo.config().expect("config");
            cfg.set_str("user.name", "Test User").unwrap();
            cfg.set_str("user.email", "test@example.com").unwrap();
        }
        // Scope all repo-borrowing objects so they drop before `repo` is moved
        // out on return.
        {
            let sig = repo.signature().expect("signature");
            let tree_id = repo.index().unwrap().write_tree().unwrap();
            let tree = repo.find_tree(tree_id).unwrap();

            // Commit A + crate tag
            let commit_a = repo
                .commit(Some("HEAD"), &sig, &sig, "feat: initial", &tree, &[])
                .unwrap();
            let obj_a = repo.find_object(commit_a, None).unwrap();
            repo.tag_lightweight("gen-circleci-orb-v0.1.0", &obj_a, false)
                .unwrap();

            // Commit B (different commit) + workspace shadow tag
            let parent = repo.find_commit(commit_a).unwrap();
            let commit_b = repo
                .commit(Some("HEAD"), &sig, &sig, "chore: ci", &tree, &[&parent])
                .unwrap();
            let obj_b = repo.find_object(commit_b, None).unwrap();
            repo.tag_lightweight("v0.1.0", &obj_b, false).unwrap();
        }

        (td, repo)
    }

    /// #274: with a package selected, only that package's `<pkg>-v*` tags are
    /// treated as release boundaries; the workspace `v*` shadow tag is ignored.
    #[test]
    fn test_get_version_tags_package_mode_excludes_shadow() {
        let (_td, repo) = fixture_repo_with_shadow_tags();

        let mut config = ChangeLogConfig::default();
        config.set_release_pattern(crate::change_log_config::ReleasePattern::PackagePrefix(
            "v".to_string(),
        ));

        let mut builder = ChangeLogBuilder::new();
        builder
            .with_config(config)
            .with_package_name(Some("gen-circleci-orb".to_string()));

        let tags = builder.get_version_tags(&repo).expect("version tags");

        assert_eq!(
            tags.len(),
            1,
            "expected exactly one release tag, got: {:?}",
            tags.iter().map(|t| t.name()).collect::<Vec<_>>()
        );
        assert!(
            tags[0].name().contains("gen-circleci-orb-v0.1.0"),
            "expected the crate tag, got `{}`",
            tags[0].name()
        );
    }

    /// #274: workspace-level generation (no package) treats only bare `v*` tags
    /// as release boundaries; the crate `<pkg>-v*` tag is ignored.
    #[test]
    fn test_get_version_tags_workspace_mode_excludes_crate_tag() {
        let (_td, repo) = fixture_repo_with_shadow_tags();

        // Default config uses ReleasePattern::Prefix("v").
        let mut builder = ChangeLogBuilder::new();

        let tags = builder.get_version_tags(&repo).expect("version tags");

        assert_eq!(
            tags.len(),
            1,
            "expected exactly one release tag, got: {:?}",
            tags.iter().map(|t| t.name()).collect::<Vec<_>>()
        );
        assert!(
            tags[0].name().ends_with("v0.1.0") && !tags[0].name().contains("gen-circleci-orb"),
            "expected the bare workspace tag, got `{}`",
            tags[0].name()
        );
    }
}

#[cfg(test)]
mod end_to_end_tests {
    //! Commits in a real repository, through `walk_repository`, to the rendered
    //! change log: grouping, ordering, publishing and the summary line.
    use git2::{Repository, Signature, Time};
    use tempfile::TempDir;

    use super::*;
    use crate::EntryPrefix;

    /// A repository with an `origin` remote and one commit per message, in
    /// order, one minute apart. A tag `vX` follows the commit whose message is
    /// `release: X`.
    fn repo_with_history(messages: &[&str]) -> (TempDir, Repository) {
        repo_with_history_and_remote(messages, Some("https://github.com/example/project.git"))
    }

    /// As `repo_with_history`, with the `origin` URL given, or no remote.
    fn repo_with_history_and_remote(
        messages: &[&str],
        remote: Option<&str>,
    ) -> (TempDir, Repository) {
        let entries = messages
            .iter()
            .map(|m| (*m, m.strip_prefix("release: ").map(|v| format!("v{v}"))))
            .collect::<Vec<_>>();
        repo_with_tags(&entries, remote)
    }

    /// A linear history, one commit per entry, each tagged (lightweight) with
    /// the name given, if any.
    fn repo_with_tags(
        entries: &[(&str, Option<String>)],
        remote: Option<&str>,
    ) -> (TempDir, Repository) {
        let td = TempDir::new().expect("temp dir");
        let repo = Repository::init(td.path()).expect("init repo");
        if let Some(url) = remote {
            repo.remote("origin", url).expect("remote");
        }

        {
            let tree_id = repo.index().unwrap().write_tree().unwrap();
            let tree = repo.find_tree(tree_id).unwrap();
            let mut parent: Option<git2::Oid> = None;

            for (n, (message, tag)) in entries.iter().enumerate() {
                let when = Time::new(1_700_000_000 + 60 * n as i64, 0);
                let sig = Signature::new("Test User", "test@example.com", &when).unwrap();
                let parents: Vec<_> = parent
                    .map(|p| repo.find_commit(p).unwrap())
                    .into_iter()
                    .collect();
                let refs: Vec<_> = parents.iter().collect();
                let oid = repo
                    .commit(Some("HEAD"), &sig, &sig, message, &tree, &refs)
                    .unwrap();
                parent = Some(oid);

                if let Some(name) = tag {
                    let obj = repo.find_object(oid, None).unwrap();
                    repo.tag_lightweight(name, &obj, false).unwrap();
                }
            }
        }

        (td, repo)
    }

    /// Every release heading has a date, whether its tag is lightweight or
    /// annotated, and the date is the commit's, not the tagger's.
    #[test]
    fn lightweight_and_annotated_tags_are_both_dated_by_their_commit() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat: first", Some("v1.0.0".to_string())),
                ("feat: second", None),
            ],
            None,
        );
        let head = repo.head().unwrap().peel_to_commit().unwrap();
        let tagger = Signature::new("Test User", "test@example.com", &Time::new(0, 0)).unwrap();
        repo.tag("v1.1.0", head.as_object(), &tagger, "v1.1.0", false)
            .unwrap();

        let md = render(&repo, false);

        assert!(md.contains("## [1.0.0] - 2023-11-14\n"), "{md}");
        assert!(md.contains("## [1.1.0] - 2023-11-14\n"), "{md}");
    }

    fn render(repo: &Repository, summary: bool) -> String {
        ChangeLog::builder()
            .with_summary_flag(summary)
            .walk_repository(repo)
            .expect("walk")
            .build()
            .to_string()
    }

    /// The text of the section whose header contains `needle`, up to the next
    /// section.
    fn section<'a>(md: &'a str, needle: &str) -> &'a str {
        let start = md
            .find(&format!("## [{needle}]"))
            .unwrap_or_else(|| panic!("no section `{needle}` in:\n{md}"));
        let rest = &md[start + 3..];
        let end = rest.find("\n## [").map_or(md.len(), |e| start + 3 + e);
        &md[start..end]
    }

    fn position(haystack: &str, needle: &str) -> usize {
        haystack
            .find(needle)
            .unwrap_or_else(|| panic!("`{needle}` not in:\n{haystack}"))
    }

    #[test]
    fn commits_are_grouped_per_release_in_heading_order() {
        let (_td, repo) = repo_with_history(&[
            "security: close a hole",
            "dependency: update a library",
            "docs: explain things",
            "feat: add a thing",
            "fix: mend a thing",
            "release: 0.1.0",
            "refactor: tidy a thing",
            "feat: add another thing",
        ]);

        let md = render(&repo, false);
        let unreleased = section(&md, "Unreleased");
        let release = section(&md, "0.1.0");

        assert!(position(unreleased, "### Added") < position(unreleased, "### Changed"));
        assert!(unreleased.contains("feat: add another thing"));
        assert!(!unreleased.contains("add a thing\n"), "{unreleased}");

        let (added, fixed, security) = (
            position(release, "### Added"),
            position(release, "### Fixed"),
            position(release, "### Security"),
        );
        assert!(added < fixed && fixed < security, "{release}");
        assert!(release.contains(" - feat: add a thing"), "{release}");
        assert!(
            position(release, "### Security") < position(release, "dependency: update a library"),
            "{release}"
        );
        assert!(
            !release.contains("explain things"),
            "unpublished group: {release}"
        );
        assert!(!release.contains("Breaking Changes"), "{release}");
    }

    /// The `deps` scope does not decide the group: the type does, so a routine
    /// dependency update is not listed under Security.
    #[test]
    fn a_dependency_update_is_grouped_by_its_type() {
        let (_td, repo) = repo_with_history(&[
            "chore(deps): update a dev crate",
            "fix(deps): update a crate",
            "feat(deps): add a crate",
            "release: 0.1.0",
        ]);

        let mut config = ChangeLogConfig::default();
        config.set_dependency_scopes(Vec::<String>::new());
        let md = render_with_config(&repo, config);
        let release = section(&md, "0.1.0");

        assert!(!release.contains("### Security"), "{release}");
        assert!(!release.contains("update a dev crate"), "{release}");
        assert!(
            position(release, "### Added") < position(release, "feat(deps): add a crate"),
            "{release}"
        );
        assert!(
            position(release, "### Fixed") < position(release, "fix(deps): update a crate"),
            "{release}"
        );
    }

    fn render_with_yanked(repo: &Repository, summary: bool, yanked: &[&str]) -> String {
        ChangeLog::builder()
            .with_summary_flag(summary)
            .with_yanked_releases(YankedReleases::new(yanked).expect("versions"))
            .walk_repository(repo)
            .expect("walk")
            .build()
            .to_string()
    }

    fn render_with_config(repo: &Repository, config: ChangeLogConfig) -> String {
        ChangeLog::builder()
            .with_config(config)
            .walk_repository(repo)
            .expect("walk")
            .build()
            .to_string()
    }

    /// The text under `heading`, up to the next heading.
    fn under(md: &str, heading: &str) -> String {
        let start = md
            .find(&format!("### {heading}\n"))
            .unwrap_or_else(|| panic!("no `{heading}` heading in:\n{md}"));
        let rest = &md[start + "### ".len()..];
        rest[..rest.find("### ").unwrap_or(rest.len())].to_string()
    }

    const ADVISORY_HISTORY: [&str; 5] = [
        "feat: add a thing",
        "fix(deps): bump crossbeam-epoch (RUSTSEC-2026-0204)",
        "fix: an ordinary fix",
        "chore: update anyhow to fix CVE-2026-12345",
        "release: 0.1.0",
    ];

    /// Keep a Changelog: `Security` is "in case of vulnerabilities". A commit
    /// that names an advisory is listed there, whatever its type.
    #[test]
    fn a_commit_that_names_an_advisory_is_listed_under_security() {
        let (_td, repo) = repo_with_history(&ADVISORY_HISTORY);

        let md = render(&repo, false);

        let release = section(&md, "0.1.0");
        let security = &release[release.find("### Security").expect("Security heading")..];
        assert!(security.contains("crossbeam-epoch"), "{md}");
        assert!(security.contains("update anyhow"), "{md}");
        assert!(!security.contains("an ordinary fix"), "{md}");
        assert_eq!(1, release.matches("crossbeam-epoch").count(), "{md}");
    }

    #[test]
    fn the_templates_of_the_configuration_decide_what_names_an_advisory() {
        let (_td, repo) = repo_with_history(&ADVISORY_HISTORY);

        let mut config = ChangeLogConfig::default();
        config.set_advisory_templates(Vec::<String>::new()).unwrap();
        let none = render_with_config(&repo, config);
        assert!(!none.contains("### Security"), "{none}");

        let mut config = ChangeLogConfig::default();
        config.set_advisory_templates([r"\bCVE-\d{4}-\d+"]).unwrap();
        let only_cve = render_with_config(&repo, config);
        let security = under(&only_cve, "Security");
        assert!(security.contains("update anyhow"), "{only_cve}");
        assert!(!security.contains("crossbeam-epoch"), "{only_cve}");
    }

    /// A configuration read with serde alone is not checked when it is read, so
    /// the run that uses it stops at the template that is not valid.
    #[test]
    fn a_template_that_is_not_valid_stops_the_walk() {
        let (_td, repo) = repo_with_history(&ADVISORY_HISTORY);
        let config: ChangeLogConfig =
            toml::from_str("advisory-templates = ['RUSTSEC-(']\n").expect("parsed");

        let mut builder = ChangeLog::builder();
        let result = builder.with_config(config).walk_repository(&repo);

        assert!(
            matches!(result, Err(Error::InvalidAdvisoryTemplate(ref t, _)) if t == "RUSTSEC-("),
            "{:?}",
            result.map(|_| ())
        );
    }

    const DEPENDENCY_HISTORY: [&str; 6] = [
        "feat: add a thing",
        "fix(deps): update rust crate clap to 4.6.7",
        "chore(deps): lock file maintenance",
        "fix(deps): bump crossbeam-epoch (RUSTSEC-2026-0204)",
        "fix: an ordinary fix",
        "release: 0.1.0",
    ];

    /// Dependency updates have a group of their own once the configuration
    /// names the scopes that mark them.
    #[test]
    fn dependency_scopes_list_the_updates_under_dependencies() {
        let (_td, repo) = repo_with_history(&DEPENDENCY_HISTORY);

        let mut config = ChangeLogConfig::default();
        config.set_dependency_scopes(["deps"]);
        let md = render_with_config(&repo, config);

        let release = section(&md, "0.1.0");
        assert!(
            under(release, "Dependencies").contains("clap 4.6.7"),
            "{md}"
        );
        assert!(
            under(release, "Dependencies").contains("lock file maintenance"),
            "{md}"
        );
        assert!(
            !under(release, "Dependencies").contains("crossbeam-epoch"),
            "{md}"
        );
        assert!(
            under(release, "Security").contains("crossbeam-epoch"),
            "{md}"
        );
        assert!(!under(release, "Fixed").contains("rust crate clap"), "{md}");
        assert!(under(release, "Fixed").contains("an ordinary fix"), "{md}");
    }

    /// The scopes `deps` and `deps-dev` mark a dependency update by default.
    #[test]
    fn by_default_the_deps_and_deps_dev_updates_are_listed_under_dependencies() {
        let (_td, repo) = repo_with_history(&[
            "fix(deps): update rust crate clap to 4.6.7",
            "build(deps-dev): bump vitest from 1.0.0 to 1.0.1",
            "fix(parser): handle a case",
            "release: 0.1.0",
        ]);

        let md = render_with_config(&repo, ChangeLogConfig::default());

        let release = section(&md, "0.1.0");
        let dependencies = under(release, "Dependencies");
        assert!(dependencies.contains("clap 4.6.7"), "{md}");
        assert!(dependencies.contains("vitest 1.0.1"), "{md}");
        let fixed = under(release, "Fixed");
        assert!(fixed.contains("handle a case"), "{md}");
        assert!(!fixed.contains("clap"), "{md}");
    }

    /// An empty list of scopes chooses no group.
    #[test]
    fn without_scopes_the_updates_stay_where_their_type_puts_them() {
        let (_td, repo) = repo_with_history(&DEPENDENCY_HISTORY);

        let mut config = ChangeLogConfig::default();
        config.set_dependency_scopes(Vec::<String>::new());
        let md = render_with_config(&repo, config);

        assert!(!md.contains("### Dependencies"), "{md}");
        let fixed = &md[md.find("### Fixed").expect("Fixed heading")..];
        assert!(fixed.contains("rust crate clap"), "{md}");
    }

    #[test]
    fn discarding_dependencies_keeps_the_updates_in_their_own_groups() {
        let (_td, repo) = repo_with_history(&DEPENDENCY_HISTORY);

        let mut config = ChangeLogConfig::default();
        config.set_dependency_scopes(["deps"]);
        config.remove_commit_groups(&["dependencies".to_string()]);
        let md = render_with_config(&repo, config);

        assert!(!md.contains("### Dependencies"), "{md}");
        let fixed = &md[md.find("### Fixed").expect("Fixed heading")..];
        assert!(fixed.contains("rust crate clap"), "{md}");
    }

    const LIFECYCLE_HISTORY: [&str; 6] = [
        "feat: add --new",
        "refactor: drop the old flag\n\nRemoved: `--old`, use `--new`",
        "fix: warn about --mid\n\nDeprecated: `--mid` goes in 1.0",
        "feat!: drop the alias\n\nRemoved: `--alias`\n\nBREAKING CHANGE: `--alias` is gone",
        "fix: an ordinary fix",
        "release: 0.1.0",
    ];

    /// A footer lists a commit under the heading of its name, with its text, and
    /// a breaking commit stays under `Breaking Changes`.
    #[test]
    fn by_default_a_removed_or_deprecated_footer_lists_the_commit() {
        let (_td, repo) = repo_with_history(&LIFECYCLE_HISTORY);

        let md = render(&repo, false);

        let release = section(&md, "0.1.0");
        let removed = under(release, "Removed");
        assert!(
            removed.contains(" - refactor: drop the old flag\n   `--old`, use `--new`\n"),
            "{md}"
        );
        assert!(!removed.contains("alias"), "{md}");
        assert!(
            under(release, "Deprecated")
                .contains(" - fix: warn about --mid\n   `--mid` goes in 1.0\n"),
            "{md}"
        );
        assert!(
            under(release, "Breaking Changes")
                .contains("feat!: drop the alias\n   `--alias` is gone"),
            "{md}"
        );
        assert!(!release.contains("### Changed"), "{md}");
        assert!(!under(release, "Fixed").contains("--mid"), "{md}");
        assert!(under(release, "Fixed").contains("an ordinary fix"), "{md}");
    }

    /// A user who discards the group keeps the commit in its own group.
    #[test]
    fn a_removed_group_that_is_discarded_leaves_the_commit_in_its_own_group() {
        let (_td, repo) = repo_with_history(&LIFECYCLE_HISTORY);

        let mut config = ChangeLogConfig::default();
        config.remove_commit_groups(&["removed".to_string()]);
        let md = render_with_config(&repo, config);

        let release = section(&md, "0.1.0");
        assert!(!release.contains("### Removed"), "{md}");
        assert!(
            under(release, "Changed").contains("drop the old flag"),
            "{md}"
        );
    }

    /// The commits are made oldest first, so the newest update of a crate is
    /// the last of the list.
    const COLLAPSE_HISTORY: [&str; 7] = [
        "fix(deps): update rust crate clap to 4.6.6",
        "fix(deps): update rust crate uuid to 1.29.0",
        "chore(deps): lock file maintenance",
        "fix(deps): update rust crate clap to 4.6.7",
        "dependency: bump the toolchain",
        "chore(deps): lock file maintenance",
        "release: 0.1.0",
    ];

    /// The updates of a release are one line, each crate at its newest version.
    #[test]
    fn the_updates_of_a_release_are_listed_once_by_default() {
        let (_td, repo) = repo_with_history(&COLLAPSE_HISTORY);

        let mut config = ChangeLogConfig::default();
        config.set_dependency_scopes(["deps"]);
        let md = render_with_config(&repo, config);

        let release = section(&md, "0.1.0");
        assert!(
            release.contains(
                " - Updated dependencies: lock file maintenance, clap 4.6.7, uuid 1.29.0\n"
            ),
            "{md}"
        );
        assert!(
            release.contains(" - dependency: bump the toolchain\n"),
            "{md}"
        );
        assert!(!release.contains("4.6.6"), "{md}");
    }

    /// An empty list of patterns turns the rule off.
    #[test]
    fn no_patterns_list_every_update() {
        let (_td, repo) = repo_with_history(&COLLAPSE_HISTORY);

        let mut config = ChangeLogConfig::default();
        config.set_dependency_scopes(["deps"]);
        config
            .set_dependency_collapse(Vec::<String>::new())
            .unwrap();
        let md = render_with_config(&repo, config);

        assert!(!md.contains("Updated dependencies"), "{md}");
        assert!(md.contains("clap to 4.6.6"), "{md}");
        assert!(md.contains("clap to 4.6.7"), "{md}");
    }

    /// A configuration read with serde alone is checked when the log is built.
    #[test]
    fn a_pattern_that_is_not_valid_stops_the_walk() {
        let (_td, repo) = repo_with_history(&COLLAPSE_HISTORY);

        let config: ChangeLogConfig =
            toml::from_str(r#"dependency-collapse = ["(?P<name>x)"]"#).unwrap();
        let error = ChangeLog::builder()
            .with_config(config)
            .walk_repository(&repo)
            .expect_err("an error");

        assert!(
            matches!(error, Error::InvalidCollapsePattern(..)),
            "{error}"
        );
    }

    const PREFIX_HISTORY: [&str; 6] = [
        "wip(cli): half done",
        "feat(cli): add a flag",
        "fix: an ordinary fix",
        "fix(cli)!: drop a flag\n\nBREAKING CHANGE: it is gone",
        "Tighten the parser",
        "release: 0.1.0",
    ];

    /// The entries show the prefix the configuration keeps, and the entries
    /// under `Breaking Changes` keep the full subject.
    #[test]
    fn the_entry_prefix_decides_what_an_entry_shows() {
        let (_td, repo) = repo_with_history(&PREFIX_HISTORY);

        for (prefix, added, fixed) in [
            (
                EntryPrefix::Full,
                "feat(cli): add a flag",
                "fix: an ordinary fix",
            ),
            (EntryPrefix::Scope, "cli: add a flag", "an ordinary fix"),
            (EntryPrefix::None, "add a flag", "an ordinary fix"),
        ] {
            let mut config = ChangeLogConfig::default();
            config.set_include_unrecognised_commits(true);
            config.set_entry_prefix(prefix);
            let md = render_with_config(&repo, config);

            let release = section(&md, "0.1.0");
            assert!(
                release.contains(&format!(" - {added}\n")),
                "{prefix:?}: {md}"
            );
            assert!(
                release.contains(&format!(" - {fixed}\n")),
                "{prefix:?}: {md}"
            );
            assert!(
                release.contains(" - fix(cli)!: drop a flag\n"),
                "{prefix:?}: {md}"
            );
            assert!(
                release.contains(" - Tighten the parser\n"),
                "{prefix:?}: {md}"
            );
            assert!(
                release.contains(" - wip(cli): half done\n"),
                "{prefix:?}: {md}"
            );
        }
    }

    /// A user who discards `Security` keeps the commits in their own groups.
    #[test]
    fn discarding_security_keeps_the_commits_in_their_own_groups() {
        let (_td, repo) = repo_with_history(&ADVISORY_HISTORY);

        let mut config = ChangeLogConfig::default();
        config.remove_commit_groups(&["security".to_string()]);
        let md = render_with_config(&repo, config);

        assert!(!md.contains("### Security"), "{md}");
        let fixed = &md[md.find("### Fixed").expect("Fixed heading")..];
        assert!(fixed.contains("crossbeam-epoch"), "{md}");
    }

    /// The heading line of the section for `version`.
    fn heading_of<'a>(md: &'a str, version: &str) -> &'a str {
        md.lines()
            .find(|line| line.starts_with(&format!("## [{version}]")))
            .unwrap_or_else(|| panic!("no heading for `{version}` in:\n{md}"))
    }

    /// Keep a Changelog: a yanked release stays, and its heading is marked
    /// `[YANKED]`. Its link and its commits stay as they are.
    #[test]
    fn a_yanked_release_has_its_heading_marked() {
        let (_td, repo) = repo_with_history(&[
            "feat: add a thing",
            "release: 0.1.0",
            "fix: mend a thing",
            "release: 0.2.0",
            "feat: add another thing",
        ]);

        for summary in [false, true] {
            let md = render_with_yanked(&repo, summary, &["0.1.0"]);

            assert!(
                heading_of(&md, "0.1.0").ends_with(" [YANKED]"),
                "{summary}: {md}"
            );
            assert!(
                !heading_of(&md, "0.2.0").contains("YANKED"),
                "{summary}: {md}"
            );
            assert!(
                !heading_of(&md, "Unreleased").contains("YANKED"),
                "{summary}: {md}"
            );
            assert!(
                section(&md, "0.1.0").contains("feat: add a thing"),
                "{summary}: {md}"
            );
            assert!(md.contains("[0.1.0]: https://"), "{summary}: {md}");
            assert_headings_and_links_match(&md);
        }
    }

    /// Without a list nothing is marked.
    #[test]
    fn no_release_is_marked_without_a_list() {
        let (_td, repo) = repo_with_history(&["feat: add a thing", "release: 0.1.0"]);

        let md = render(&repo, false);

        assert!(!md.contains("YANKED"), "{md}");
    }

    #[test]
    fn breaking_changes_head_every_release_and_do_not_leak() {
        let (_td, repo) = repo_with_history(&[
            "feat: add a thing",
            "fix!: change a default",
            "chore: drop a flag\n\nBREAKING CHANGE: the flag is gone",
            "release: 0.1.0",
            "feat: add another thing",
            "docs!: remove the old guide",
            "release: 0.2.0",
            "fix: mend a thing",
            "refactor(api)!: rename a method",
        ]);

        let md = render(&repo, false);

        let unreleased = section(&md, "Unreleased");
        assert!(position(unreleased, "### Breaking Changes") < position(unreleased, "### Fixed"));
        assert!(unreleased.contains("refactor(api)!: rename a method"));
        assert!(!unreleased.contains("### Changed"), "{unreleased}");

        let second = section(&md, "0.2.0");
        assert!(position(second, "### Breaking Changes") < position(second, "### Added"));
        assert!(second.contains("docs!: remove the old guide"), "{second}");
        assert!(!second.contains("change a default"), "{second}");

        let first = section(&md, "0.1.0");
        assert!(position(first, "### Breaking Changes") < position(first, "### Added"));
        assert!(first.contains(" - fix!: change a default"), "{first}");
        assert!(
            first.contains(" - chore: drop a flag\n   the flag is gone\n"),
            "{first}"
        );
        assert!(!first.contains("### Fixed"), "{first}");
        assert_eq!(1, first.matches("change a default").count());
    }

    #[test]
    fn summary_line_counts_each_group_with_breaking_changes_first() {
        let (_td, repo) = repo_with_history(&[
            "feat: add a thing",
            "fix: mend a thing",
            "fix!: change a default",
            "chore: drop a flag\n\nBREAKING CHANGE: the flag is gone",
            "release: 0.1.0",
        ]);

        let md = render(&repo, true);
        let release = section(&md, "0.1.0");

        assert!(
            release.contains("Summary: Breaking Changes[2], Added[1], Fixed[1]\n"),
            "{release}"
        );
        assert!(position(release, "Summary:") < position(release, "### Breaking Changes"));
    }

    /// The `release:` marker commit has an unrecognised type too, so there are
    /// four commits to list or leave out.
    const UNRECOGNISED: [&str; 5] = [
        "feat: add a thing",
        "wip: tidy whitespace",
        "hotfix: speed up parsing",
        "A plain non-conventional commit",
        "release: 0.1.0",
    ];

    /// Commits with an unrecognised type, and non-conventional commits, are
    /// left out by default and counted so the omission can be reported.
    #[test]
    fn unrecognised_commits_are_left_out_and_counted_by_default() {
        let (_td, repo) = repo_with_history(&UNRECOGNISED);

        let change_log = ChangeLog::builder()
            .walk_repository(&repo)
            .expect("walk")
            .build();
        let md = change_log.to_string();
        let release = section(&md, "0.1.0");

        assert!(release.contains("add a thing"), "{release}");
        assert!(!release.contains("tidy whitespace"), "{release}");
        assert!(!release.contains("plain non-conventional"), "{release}");
        assert!(!release.contains("### Miscellaneous"), "{release}");
        assert_eq!(4, change_log.unlisted_commits());
    }

    /// With the option on they are listed last, under Miscellaneous, and
    /// counted in the summary.
    #[test]
    fn unrecognised_commits_are_listed_under_miscellaneous_when_asked() {
        let (_td, repo) = repo_with_history(&UNRECOGNISED);

        let change_log = ChangeLog::builder()
            .with_summary_flag(true)
            .with_include_unrecognised_commits(true)
            .walk_repository(&repo)
            .expect("walk")
            .build();
        let md = change_log.to_string();
        let release = section(&md, "0.1.0");

        let added = position(release, "### Added");
        let misc = position(release, "### Miscellaneous");
        assert!(added < misc, "{release}");
        for listed in [
            " - wip: tidy whitespace",
            " - hotfix: speed up parsing",
            " - A plain non-conventional commit",
            " - release: 0.1.0",
        ] {
            assert!(release[misc..].contains(listed), "{release}");
        }
        assert!(
            release.contains("Summary: Added[1], Miscellaneous[4]"),
            "{release}"
        );
        assert_eq!(0, change_log.unlisted_commits());
    }

    /// A breaking commit is still listed under Breaking Changes, not
    /// Miscellaneous, whatever its type.
    #[test]
    fn unrecognised_breaking_commits_stay_under_breaking_changes() {
        let (_td, repo) = repo_with_history(&["wip!: drop the old look", "release: 0.1.0"]);

        let md = ChangeLog::builder()
            .with_include_unrecognised_commits(true)
            .walk_repository(&repo)
            .expect("walk")
            .build()
            .to_string();
        let release = section(&md, "0.1.0");

        let breaking = position(release, "### Breaking Changes");
        let misc = position(release, "### Miscellaneous");
        assert!(
            release[breaking..misc].contains(" - wip!: drop the old look"),
            "{release}"
        );
        assert!(!release[misc..].contains("drop the old look"), "{release}");
    }

    /// `perf` is published by default. `style` and `revert` have default groups
    /// too: they are not reported as left out, and appear when published.
    #[test]
    fn perf_is_published_and_style_and_revert_are_recognised() {
        let (_td, repo) = repo_with_history(&[
            "feat: add a thing",
            "perf: speed up parsing",
            "style: tidy whitespace",
            "revert: undo the thing",
            "release: 0.1.0",
        ]);

        let change_log = ChangeLog::builder()
            .walk_repository(&repo)
            .expect("walk")
            .build();
        let md = change_log.to_string();
        let release = section(&md, "0.1.0");
        let added = position(release, "### Added");
        let performance = position(release, "### Performance");
        assert!(added < performance, "{release}");
        assert!(release.contains(" - perf: speed up parsing"), "{release}");
        assert!(!release.contains("tidy whitespace"), "{release}");
        assert!(!release.contains("undo the thing"), "{release}");
        // Only the `release:` marker commit is unrecognised.
        assert_eq!(1, change_log.unlisted_commits());

        let mut config = ChangeLogConfig::default();
        config.add_commit_groups(&["style".to_string(), "reverted".to_string()]);
        let md = ChangeLog::builder()
            .with_config(config)
            .walk_repository(&repo)
            .expect("walk")
            .build()
            .to_string();
        let release = section(&md, "0.1.0");
        assert!(release.contains(" - style: tidy whitespace"), "{release}");
        assert!(release.contains("### Reverted"), "{release}");
        assert!(release.contains(" - revert: undo the thing"), "{release}");
    }

    /// The links point at the tags the sections were built from: in package
    /// mode the `<package>-v*` tags, not a `v<version>` that may not exist.
    #[test]
    fn links_use_the_tags_the_sections_were_built_from_in_package_mode() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat(mypkg): first", Some("v0.1.0".to_string())),
                ("feat(mypkg): second", Some("mypkg-v0.1.0".to_string())),
                ("feat(other): third", Some("other-v0.9.0".to_string())),
                ("fix(mypkg): fourth", Some("mypkg-v0.2.0".to_string())),
                ("fix(mypkg): fifth", None),
            ],
            Some("https://github.com/example/project.git"),
        );
        let mut config = ChangeLogConfig::default();
        config.set_release_pattern(crate::change_log_config::ReleasePattern::PackagePrefix(
            "v".to_string(),
        ));

        let md = ChangeLog::builder()
            .with_config(config)
            .with_package_name(Some("mypkg".to_string()))
            .walk_repository(&repo)
            .expect("walk")
            .build()
            .to_string();

        let base = "https://github.com/example/project";
        for link in [
            format!("[Unreleased]: {base}/compare/mypkg-v0.2.0...HEAD"),
            format!("[0.2.0]: {base}/compare/mypkg-v0.1.0...mypkg-v0.2.0"),
            format!("[0.1.0]: {base}/releases/tag/mypkg-v0.1.0"),
        ] {
            assert!(md.contains(&link), "missing `{link}` in:\n{md}");
        }
        assert!(!md.contains("/v0."), "a link names a `v` tag: {md}");
    }

    /// Without a package the links name the `v<version>` tags, as before.
    #[test]
    fn links_use_the_version_tags_in_workspace_mode() {
        let (_td, repo) = repo_with_history(&[
            "feat: first",
            "release: 0.1.0",
            "fix: second",
            "release: 0.2.0",
            "fix: third",
        ]);

        let md = render(&repo, false);

        let base = "https://github.com/example/project";
        for link in [
            format!("[Unreleased]: {base}/compare/v0.2.0...HEAD"),
            format!("[0.2.0]: {base}/compare/v0.1.0...v0.2.0"),
            format!("[0.1.0]: {base}/releases/tag/v0.1.0"),
        ] {
            assert!(md.contains(&link), "missing `{link}` in:\n{md}");
        }
    }

    /// A release prefix other than `v` is used in the links too.
    #[test]
    fn links_use_the_configured_release_prefix() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat: first", Some("rel0.1.0".to_string())),
                ("fix: second", None),
            ],
            Some("https://github.com/example/project.git"),
        );
        let mut config = ChangeLogConfig::default();
        config.set_release_pattern(crate::change_log_config::ReleasePattern::Prefix(
            "rel".to_string(),
        ));

        let md = ChangeLog::builder()
            .with_config(config)
            .walk_repository(&repo)
            .expect("walk")
            .build()
            .to_string();

        assert!(
            md.contains("[Unreleased]: https://github.com/example/project/compare/rel0.1.0...HEAD"),
            "{md}"
        );
        assert!(
            md.contains("[0.1.0]: https://github.com/example/project/releases/tag/rel0.1.0"),
            "{md}"
        );
    }

    /// The change log for `repo` with the unreleased section renamed to
    /// `next`, as `--next-version` does.
    fn render_with_next_version(
        repo: &Repository,
        config: Option<ChangeLogConfig>,
        package: Option<&str>,
        next: &str,
    ) -> String {
        let next = next.to_string();
        let mut builder = ChangeLog::builder();
        if let Some(config) = config {
            builder.with_config(config);
        }
        builder
            .with_package_name(package.map(str::to_string))
            .walk_repository(repo)
            .expect("walk")
            .update_unreleased_to_next_version(Some(&next))
            .build()
            .to_string()
    }

    /// Every linkable heading has a definition, and every definition has a
    /// heading (Keep a Changelog: versions and sections should be linkable).
    fn assert_headings_and_links_match(md: &str) {
        let headings: Vec<&str> = md
            .lines()
            .filter_map(|l| l.strip_prefix("## ["))
            .filter_map(|l| l.split(']').next())
            .collect();
        let definitions: Vec<&str> = md
            .lines()
            .filter(|l| l.starts_with('[') && l.contains("]: https://"))
            .filter_map(|l| l.strip_prefix('['))
            .filter_map(|l| l.split(']').next())
            .collect();
        for heading in &headings {
            assert!(
                definitions.contains(heading),
                "no link for `{heading}` in:\n{md}"
            );
        }
        for definition in &definitions {
            assert!(
                headings.contains(definition),
                "no heading for `{definition}` in:\n{md}"
            );
        }
    }

    /// The renamed section gets the link the release will have: a comparison
    /// from the previous release to the new tag.
    #[test]
    fn the_next_version_link_replaces_the_unreleased_link_in_workspace_mode() {
        let (_td, repo) = repo_with_history(&[
            "feat: first",
            "release: 0.1.0",
            "fix: second",
            "release: 0.2.0",
            "fix: third",
        ]);

        let md = render_with_next_version(&repo, None, None, "0.3.0");

        let base = "https://github.com/example/project";
        assert!(md.contains("## [0.3.0]"), "{md}");
        for link in [
            format!("[0.3.0]: {base}/compare/v0.2.0...v0.3.0"),
            format!("[0.2.0]: {base}/compare/v0.1.0...v0.2.0"),
            format!("[0.1.0]: {base}/releases/tag/v0.1.0"),
        ] {
            assert!(md.contains(&link), "missing `{link}` in:\n{md}");
        }
        assert!(!md.contains("[Unreleased]:"), "{md}");
        assert_headings_and_links_match(&md);
    }

    /// #388 and #389: a major version of 10 or more, and a pre-release with a
    /// hyphen in it, are releases like any other, in both modes.
    #[test]
    fn releases_with_a_double_digit_major_or_a_hyphenated_pre_release_have_sections() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat: nine", Some("v9.0.0".to_string())),
                ("feat: ten", Some("v10.0.0".to_string())),
                ("feat: eleven rc", Some("v11.0.0-rc-1".to_string())),
                ("feat: eleven", Some("v11.0.0".to_string())),
                ("fix: after", None),
            ],
            Some("https://github.com/example/project.git"),
        );

        let md = render(&repo, false);

        for version in ["11.0.0", "11.0.0-rc-1", "10.0.0", "9.0.0"] {
            assert!(
                md.contains(&format!("## [{version}] - ")),
                "{version}: {md}"
            );
        }
        assert!(
            md.contains("[Unreleased]: https://github.com/example/project/compare/v11.0.0...HEAD"),
            "{md}"
        );
        assert_headings_and_links_match(&md);
    }

    #[test]
    fn package_releases_with_a_double_digit_major_have_sections() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat(mypkg): nine", Some("mypkg-v9.0.0".to_string())),
                (
                    "feat(mypkg): ten rc",
                    Some("mypkg-v10.0.0-rc-1".to_string()),
                ),
                ("feat(mypkg): ten", Some("mypkg-v10.0.0".to_string())),
                ("fix(mypkg): after", None),
            ],
            Some("https://github.com/example/project.git"),
        );
        let mut config = ChangeLogConfig::default();
        config.set_release_pattern(crate::change_log_config::ReleasePattern::PackagePrefix(
            "v".to_string(),
        ));

        let md = ChangeLog::builder()
            .with_config(config)
            .with_package_name(Some("mypkg".to_string()))
            .walk_repository(&repo)
            .expect("walk")
            .build()
            .to_string();

        let order: Vec<usize> = ["## [10.0.0] - ", "## [10.0.0-rc-1] - ", "## [9.0.0] - "]
            .iter()
            .map(|heading| {
                md.find(heading)
                    .unwrap_or_else(|| panic!("{heading}: {md}"))
            })
            .collect();
        assert!(order.is_sorted(), "newest first: {md}");
        assert_headings_and_links_match(&md);
    }

    /// The latest release that the next version must follow, by precedence:
    /// build metadata is ignored, and in package mode only the package's own
    /// releases and the earlier plain ones count.
    #[test]
    fn the_release_a_next_version_does_not_follow() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat(mypkg): first", Some("v0.1.0".to_string())),
                ("feat(mypkg): second", Some("mypkg-v0.2.0".to_string())),
                ("feat(other): third", Some("other-v5.0.0".to_string())),
                ("fix(mypkg): fourth", None),
            ],
            None,
        );
        let mut config = ChangeLogConfig::default();
        config.set_release_pattern(crate::change_log_config::ReleasePattern::PackagePrefix(
            "v".to_string(),
        ));
        let mut builder = ChangeLog::builder();
        builder
            .with_config(config)
            .with_package_name(Some("mypkg".to_string()));
        builder.walk_repository(&repo).expect("walk");

        let not_before = |next: &str| {
            builder
                .release_not_before(&semver::Version::parse(next).unwrap())
                .map(ToString::to_string)
        };

        assert_eq!(Some("0.2.0".to_string()), not_before("0.2.0"));
        assert_eq!(Some("0.2.0".to_string()), not_before("0.1.9"));
        assert_eq!(Some("0.2.0".to_string()), not_before("0.2.0+build.7"));
        assert_eq!(Some("0.2.0".to_string()), not_before("0.2.0-rc.1"));
        assert_eq!(None, not_before("0.2.1"));
        assert_eq!(None, not_before("0.3.0-rc.1"));
        assert_eq!(None, not_before("6.0.0"));
    }

    #[test]
    fn the_next_version_link_names_the_package_tag_in_package_mode() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat(mypkg): first", Some("v0.1.0".to_string())),
                ("feat(mypkg): second", Some("mypkg-v0.1.0".to_string())),
                ("fix(mypkg): third", Some("mypkg-v0.2.0".to_string())),
                ("fix(mypkg): fourth", None),
            ],
            Some("https://github.com/example/project.git"),
        );
        let mut config = ChangeLogConfig::default();
        config.set_release_pattern(crate::change_log_config::ReleasePattern::PackagePrefix(
            "v".to_string(),
        ));

        let md = render_with_next_version(&repo, Some(config), Some("mypkg"), "0.3.0");

        let base = "https://github.com/example/project";
        assert!(
            md.contains(&format!(
                "[0.3.0]: {base}/compare/mypkg-v0.2.0...mypkg-v0.3.0"
            )),
            "{md}"
        );
        assert!(!md.contains("[Unreleased]:"), "{md}");
        assert_headings_and_links_match(&md);
    }

    /// With no release yet, the new section links to the tag the release will
    /// create, as the first release of an existing change log does.
    #[test]
    fn the_next_version_link_points_at_the_new_tag_when_there_is_no_release() {
        let (_td, repo) = repo_with_tags(
            &[("feat: first", None), ("fix: second", None)],
            Some("https://github.com/example/project.git"),
        );

        let md = render_with_next_version(&repo, None, None, "0.1.0");

        assert!(
            md.contains("[0.1.0]: https://github.com/example/project/releases/tag/v0.1.0"),
            "{md}"
        );
        assert!(!md.contains("[Unreleased]:"), "{md}");
        assert_headings_and_links_match(&md);
    }

    #[test]
    fn the_next_version_link_uses_the_configured_release_prefix() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat: first", Some("rel0.1.0".to_string())),
                ("fix: second", None),
            ],
            Some("https://github.com/example/project.git"),
        );
        let mut config = ChangeLogConfig::default();
        config.set_release_pattern(crate::change_log_config::ReleasePattern::Prefix(
            "rel".to_string(),
        ));

        let md = render_with_next_version(&repo, Some(config), None, "0.2.0");

        assert!(
            md.contains("[0.2.0]: https://github.com/example/project/compare/rel0.1.0...rel0.2.0"),
            "{md}"
        );
    }

    /// With no earlier release in package mode the link names the package tag
    /// the release will have, and a package prefix other than `v` is kept.
    #[test]
    fn the_next_version_link_in_package_mode_without_a_release_names_the_package_tag() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat(mypkg): first", Some("v0.1.0".to_string())),
                ("feat(other): second", Some("other-v0.9.0".to_string())),
                ("fix(mypkg): third", None),
            ],
            Some("https://github.com/example/project.git"),
        );
        let mut config = ChangeLogConfig::default();
        config.set_release_pattern(crate::change_log_config::ReleasePattern::PackagePrefix(
            "v".to_string(),
        ));

        let md = render_with_next_version(&repo, Some(config), Some("mypkg"), "0.1.0");

        assert!(
            md.contains("[0.1.0]: https://github.com/example/project/releases/tag/mypkg-v0.1.0"),
            "{md}"
        );
        assert!(!md.contains("[Unreleased]:"), "{md}");
        assert_headings_and_links_match(&md);
    }

    #[test]
    fn the_next_version_link_keeps_a_package_prefix_other_than_v() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat(mypkg): first", Some("mypkg-rel0.1.0".to_string())),
                ("fix(mypkg): second", None),
            ],
            Some("https://github.com/example/project.git"),
        );
        let mut config = ChangeLogConfig::default();
        config.set_release_pattern(crate::change_log_config::ReleasePattern::PackagePrefix(
            "rel".to_string(),
        ));

        let md = render_with_next_version(&repo, Some(config), Some("mypkg"), "0.2.0");

        assert!(
            md.contains(
                "[0.2.0]: https://github.com/example/project/compare/mypkg-rel0.1.0...mypkg-rel0.2.0"
            ),
            "{md}"
        );
    }

    /// A package pattern with no package name cannot name the new tag, so the
    /// section is left Unreleased, with its link, rather than renamed without
    /// one.
    #[test]
    fn the_next_version_is_ignored_when_the_new_tag_cannot_be_named() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat: first", Some("mypkg-v0.1.0".to_string())),
                ("fix: second", None),
            ],
            Some("https://github.com/example/project.git"),
        );
        let mut config = ChangeLogConfig::default();
        config.set_release_pattern(crate::change_log_config::ReleasePattern::PackagePrefix(
            "v".to_string(),
        ));

        let md = render_with_next_version(&repo, Some(config), None, "0.2.0");

        assert!(md.contains("## [Unreleased]"), "{md}");
        assert!(!md.contains("## [0.2.0]"), "{md}");
        assert_headings_and_links_match(&md);
    }

    /// A next version that is not a version leaves the section, and so its
    /// link, as Unreleased.
    #[test]
    fn a_next_version_that_is_not_a_version_keeps_the_unreleased_link() {
        let (_td, repo) = repo_with_history(&["feat: first", "release: 0.1.0", "fix: second"]);

        let md = render_with_next_version(&repo, None, None, "next");

        assert!(md.contains("## [Unreleased]"), "{md}");
        assert!(
            md.contains("[Unreleased]: https://github.com/example/project/compare/v0.1.0...HEAD"),
            "{md}"
        );
        assert_headings_and_links_match(&md);
    }

    #[test]
    fn the_next_version_without_a_remote_writes_no_links() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat: first", Some("v0.1.0".to_string())),
                ("fix: second", None),
            ],
            None,
        );

        let md = render_with_next_version(&repo, None, None, "0.2.0");

        assert!(md.contains("## [0.2.0]"), "{md}");
        assert!(!md.contains("]: https://"), "{md}");
    }

    #[test]
    fn commit_types_are_matched_case_insensitively() {
        let (_td, repo) = repo_with_history(&[
            "FEAT: uppercase type",
            "Fix(core): capitalised type",
            "Chore: tidy things",
            "Feat!: loud break",
            "release: 0.1.0",
        ]);

        let md = render(&repo, false);
        let release = section(&md, "0.1.0");

        assert!(!release.contains("### Unknown"), "{release}");
        // `Chore` is a plain chore, which is unpublished.
        assert!(!release.contains("Chore: tidy things"), "{release}");
        assert!(!release.contains("### Security"), "{release}");
        assert!(release.contains("FEAT: uppercase type"), "{release}");
        assert!(release.contains("Fix(core): capitalised type"), "{release}");
        let breaking = position(release, "### Breaking Changes");
        let added = position(release, "### Added");
        assert!(breaking < added, "{release}");
        assert!(
            release[breaking..added].contains("Feat!: loud break"),
            "{release}"
        );
    }

    #[test]
    fn commits_with_colons_in_the_description_are_not_lost() {
        let (_td, repo) = repo_with_history(&[
            "feat: handle colon: in text",
            "fix(parser): update parse(x): result",
            "fix: handle the feat: keyword",
            "feat!: remove flag: --old is gone",
            "✨ feat(ci): add a flag: --fast",
            ":sparkles: feat!: drop a mode: legacy",
            "release: 0.1.0",
        ]);

        let md = render(&repo, false);
        let release = section(&md, "0.1.0");

        let breaking = position(release, "### Breaking Changes");
        let added = position(release, "### Added");
        let fixed = position(release, "### Fixed");
        assert!(breaking < added && added < fixed, "{release}");
        assert!(
            release[breaking..added].contains(" - :sparkles: feat!: drop a mode: legacy"),
            "{release}"
        );
        assert!(
            release.contains(" - feat!: remove flag: --old is gone"),
            "{release}"
        );
        assert!(
            release.contains(" - feat: handle colon: in text"),
            "{release}"
        );
        assert!(
            release.contains(" - ✨ feat(ci): add a flag: --fast"),
            "{release}"
        );
        assert!(
            release.contains(" - fix(parser): update parse(x): result"),
            "{release}"
        );
        let added_part = &release[added..fixed];
        assert!(
            !added_part.contains("handle the feat: keyword"),
            "{release}"
        );
        assert!(
            release[fixed..].contains(" - fix: handle the feat: keyword"),
            "{release}"
        );
    }

    #[test]
    fn summary_line_is_unchanged_without_breaking_commits() {
        let (_td, repo) = repo_with_history(&["feat: add a thing", "fix: mend a thing"]);

        let md = render(&repo, true);

        assert!(md.contains("Summary: Added[1], Fixed[1]\n"), "{md}");
        assert!(!md.contains("Breaking Changes"), "{md}");
    }

    /// The summary line counts what the section lists, so a group that is not
    /// published is not counted.
    #[test]
    fn summary_line_counts_only_the_groups_the_section_lists() {
        let (_td, repo) = repo_with_history(&[
            "feat: add a thing",
            "docs: tweak the guide",
            "chore: tidy up",
            "fix: mend a thing",
            "release: 0.1.0",
        ]);

        let md = render(&repo, true);
        let release = section(&md, "0.1.0");

        assert!(
            release.contains("Summary: Added[1], Fixed[1]\n"),
            "{release}"
        );
        assert!(!release.contains("Documentation"), "{release}");
        assert!(!release.contains("Chore"), "{release}");
    }

    /// An unrecognised commit is counted under Miscellaneous when it is listed
    /// there, and not counted at all when it is left out.
    #[test]
    fn summary_line_counts_unrecognised_commits_only_when_they_are_listed() {
        let (_td, repo) = repo_with_history(&["feat: add a thing", "wip: tidy", "release: 0.1.0"]);

        let counted = |include: bool| {
            let md = ChangeLog::builder()
                .with_summary_flag(true)
                .with_include_unrecognised_commits(include)
                .walk_repository(&repo)
                .expect("walk")
                .build()
                .to_string();
            section(&md, "0.1.0").to_string()
        };

        let listed = counted(true);
        assert!(
            listed.contains("Summary: Added[1], Miscellaneous[2]\n"),
            "{listed}"
        );
        let left_out = counted(false);
        assert!(left_out.contains("Summary: Added[1]\n"), "{left_out}");
        assert!(!left_out.contains("Unknown"), "{left_out}");
        assert!(!left_out.contains("Miscellaneous"), "{left_out}");
    }

    /// A section with only unlisted commits has no heading, with summaries on.
    #[test]
    fn unreleased_commits_that_are_all_unlisted_have_no_section_with_summaries() {
        let (_td, repo) =
            repo_with_history(&["feat: add a thing", "release: 0.1.0", "docs: tweak"]);

        let md = render(&repo, true);

        assert!(!md.contains("## [Unreleased]"), "{md}");
        assert!(!md.contains("Documentation"), "{md}");
    }

    fn render_result(repo: &Repository) -> Result<String, Error> {
        Ok(ChangeLog::builder()
            .walk_repository(repo)?
            .build()
            .to_string())
    }

    /// The change log is written without comparison links when there is no
    /// recognisable GitHub remote, instead of failing.
    #[rstest::rstest]
    #[case::no_remote(None)]
    #[case::gitlab(Some("https://gitlab.com/example/project.git"))]
    #[case::bitbucket_ssh(Some("git@bitbucket.org:example/project.git"))]
    #[case::local_path(Some("/srv/git/project.git"))]
    #[case::not_a_url(Some("not a url"))]
    fn changelog_is_written_without_links_when_there_is_no_github_remote(
        #[case] remote: Option<&str>,
    ) {
        let (_td, repo) = repo_with_history_and_remote(
            &["feat: add a thing", "release: 0.1.0", "fix: mend a thing"],
            remote,
        );

        let md = render_result(&repo).expect("no remote must not be an error");

        assert!(md.contains("## [Unreleased]"), "{md}");
        assert!(md.contains(" - fix: mend a thing"), "{md}");
        assert!(md.contains("## [0.1.0]"), "{md}");
        assert!(md.contains(" - feat: add a thing"), "{md}");
        assert!(!md.contains("]: http"), "no link block expected: {md}");
    }

    /// Every common spelling of a GitHub remote produces the same links.
    #[rstest::rstest]
    #[case::https_with_git("https://github.com/example/project.git")]
    #[case::https_without_git("https://github.com/example/project")]
    #[case::https_trailing_slash("https://github.com/example/project/")]
    #[case::scp_style("git@github.com:example/project.git")]
    #[case::scp_style_without_git("git@github.com:example/project")]
    #[case::ssh_url("ssh://git@github.com/example/project.git")]
    #[case::https_with_credentials("https://x-access-token:secret@github.com/example/project.git")]
    #[case::plain_http("http://github.com/example/project.git")]
    #[case::git_protocol("git://github.com/example/project.git")]
    #[case::ssh_with_port("ssh://git@github.com:22/example/project.git")]
    #[case::ssh_without_user("ssh://github.com/example/project.git")]
    #[case::scp_without_user("github.com:example/project.git")]
    fn github_remote_spellings_give_the_same_links(#[case] remote: &str) {
        let (_td, repo) =
            repo_with_history_and_remote(&["feat: add a thing", "release: 0.1.0"], Some(remote));

        let md = render_result(&repo).expect("walk");

        assert!(
            md.contains("[0.1.0]: https://github.com/example/project/releases/tag/v0.1.0"),
            "{md}"
        );
        assert!(
            !md.contains("secret"),
            "credentials must not be echoed: {md}"
        );
    }

    #[rstest::rstest]
    #[case::two_character_repo("https://github.com/ab/cd.git", "ab", "cd")]
    #[case::one_character_repo("https://github.com/ab/c", "ab", "c")]
    #[case::dot_in_repo("https://github.com/my-org/my.repo.git", "my-org", "my.repo")]
    #[case::underscore_repo("git@github.com:user/repo_name.git", "user", "repo_name")]
    #[case::repo_ending_in_git_text("https://github.com/o/widget.git.git", "o", "widget.git")]
    fn repo_names_are_not_restricted_to_three_characters(
        #[case] remote: &str,
        #[case] owner: &str,
        #[case] repo: &str,
    ) {
        let (_td, repo_dir) =
            repo_with_history_and_remote(&["feat: x", "release: 0.1.0"], Some(remote));

        let md = render_result(&repo_dir).expect("walk");

        assert!(
            md.contains(&format!(
                "[0.1.0]: https://github.com/{owner}/{repo}/releases/tag/v0.1.0"
            )),
            "{md}"
        );
    }

    /// The change log of `repo` for `package`, from the package's tags.
    fn render_package(repo: &Repository, package: &str) -> String {
        render_package_with_prefix(repo, package, "v")
    }

    fn render_package_with_prefix(repo: &Repository, package: &str, prefix: &str) -> String {
        let mut config = ChangeLogConfig::default();
        config.set_release_pattern(crate::change_log_config::ReleasePattern::PackagePrefix(
            prefix.to_string(),
        ));
        ChangeLog::builder()
            .with_config(config)
            .with_package_name(Some(package.to_string()))
            .walk_repository(repo)
            .expect("walk")
            .build()
            .to_string()
    }

    const BASE: &str = "https://github.com/example/project";

    /// Releases tagged `v<version>` before the package's own tags began stay in
    /// the package's change log, and the first package tag links to the last
    /// of them.
    #[test]
    fn package_mode_keeps_the_releases_tagged_before_the_package_tags_began() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat(mypkg): first", Some("v0.1.0".to_string())),
                ("fix(mypkg): second", Some("v0.2.0".to_string())),
                ("feat(mypkg): third", Some("mypkg-v0.3.0".to_string())),
                ("fix(mypkg): fourth", None),
            ],
            Some("https://github.com/example/project.git"),
        );

        let md = render_package(&repo, "mypkg");

        for version in ["0.3.0", "0.2.0", "0.1.0"] {
            assert!(md.contains(&format!("## [{version}]")), "{md}");
        }
        assert!(md.contains("first"), "{md}");
        assert!(md.contains("second"), "{md}");
        for link in [
            format!("[Unreleased]: {BASE}/compare/mypkg-v0.3.0...HEAD"),
            format!("[0.3.0]: {BASE}/compare/v0.2.0...mypkg-v0.3.0"),
            format!("[0.2.0]: {BASE}/compare/v0.1.0...v0.2.0"),
            format!("[0.1.0]: {BASE}/releases/tag/v0.1.0"),
        ] {
            assert!(md.contains(&link), "missing `{link}` in:\n{md}");
        }
        assert_headings_and_links_match(&md);
    }

    /// From the first package tag on, a `v<version>` tag that shadows the
    /// package's release, or marks another package's release, is not a
    /// boundary.
    #[test]
    fn package_mode_ignores_workspace_tags_from_the_first_package_tag_on() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat(mypkg): first", Some("v0.1.0".to_string())),
                ("feat(mypkg): second", Some("mypkg-v0.2.0".to_string())),
                ("fix(mypkg): third", Some("v0.2.0".to_string())),
                ("feat(other): fourth", Some("v0.3.0".to_string())),
                ("fix(mypkg): fifth", Some("mypkg-v0.4.0".to_string())),
                ("fix(mypkg): sixth", None),
            ],
            Some("https://github.com/example/project.git"),
        );

        let md = render_package(&repo, "mypkg");

        for version in ["0.4.0", "0.2.0", "0.1.0"] {
            assert!(md.contains(&format!("## [{version}]")), "{md}");
        }
        assert!(!md.contains("## [0.3.0]"), "{md}");
        assert!(
            md.contains(&format!(
                "[0.4.0]: {BASE}/compare/mypkg-v0.2.0...mypkg-v0.4.0"
            )),
            "{md}"
        );
        assert!(
            md.contains(&format!("[Unreleased]: {BASE}/compare/mypkg-v0.4.0...HEAD")),
            "{md}"
        );
    }

    /// A package with no tag of its own has no point at which its tags began,
    /// so the workspace tags are not used for it.
    #[test]
    fn package_mode_without_any_package_tag_has_no_releases() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat(mypkg): first", Some("v0.1.0".to_string())),
                ("fix(mypkg): second", None),
            ],
            Some("https://github.com/example/project.git"),
        );

        let md = render_package(&repo, "mypkg");

        assert!(!md.contains("## [0.1.0]"), "{md}");
    }

    /// The release prefix is the configured one, not `v`.
    #[test]
    fn package_mode_keeps_earlier_releases_under_a_custom_prefix() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat(mypkg): first", Some("rel0.1.0".to_string())),
                ("fix(mypkg): second", Some("v0.1.5".to_string())),
                ("feat(mypkg): third", Some("mypkg-rel0.2.0".to_string())),
            ],
            Some("https://github.com/example/project.git"),
        );

        let md = render_package_with_prefix(&repo, "mypkg", "rel");

        assert!(md.contains("## [0.2.0]"), "{md}");
        assert!(md.contains("## [0.1.0]"), "{md}");
        assert!(!md.contains("## [0.1.5]"), "{md}");
        assert!(
            md.contains(&format!(
                "[0.2.0]: {BASE}/compare/rel0.1.0...mypkg-rel0.2.0"
            )),
            "{md}"
        );
    }

    /// A pre-release is the package's first tag: earlier releases are those
    /// below it in version order, and the release it leads to is not one.
    #[test]
    fn package_mode_orders_a_pre_release_first_tag_below_its_release() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat(mypkg): first", Some("v0.1.0".to_string())),
                ("fix(mypkg): second", Some("mypkg-v0.2.0-rc.1".to_string())),
                ("fix(mypkg): third", Some("v0.2.0".to_string())),
            ],
            Some("https://github.com/example/project.git"),
        );

        let md = render_package(&repo, "mypkg");

        assert!(md.contains("## [0.2.0-rc.1]"), "{md}");
        assert!(md.contains("## [0.1.0]"), "{md}");
        assert!(!md.contains("## [0.2.0]"), "{md}");
    }

    /// A release whose commits are all in groups that are not published still
    /// has its section, so that every version is in the history.
    #[test]
    fn a_release_with_only_unpublished_commits_has_a_section() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat: first", Some("v0.1.0".to_string())),
                ("docs: explain the thing", Some("v0.2.0".to_string())),
                ("fix: third", None),
            ],
            Some("https://github.com/example/project.git"),
        );

        let md = render(&repo, false);

        assert!(md.contains("## [0.2.0]"), "{md}");
        assert!(
            section(&md, "0.2.0").contains("No notable changes."),
            "{md}"
        );
        assert!(!md.contains("explain the thing"), "{md}");
        assert_headings_and_links_match(&md);
    }

    /// A release with commits that are not recognised is not lost either.
    #[test]
    fn a_release_with_only_unrecognised_commits_has_a_section() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat: first", Some("v0.1.0".to_string())),
                ("wip: tidy whitespace", Some("v0.2.0".to_string())),
                ("fix: third", None),
            ],
            Some("https://github.com/example/project.git"),
        );

        let md = render(&repo, false);

        assert!(
            section(&md, "0.2.0").contains("No notable changes."),
            "{md}"
        );
        assert_headings_and_links_match(&md);
    }

    /// The placeholder is there in a summary too.
    #[test]
    fn the_placeholder_is_in_a_summary_section_too() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat: first", Some("v0.1.0".to_string())),
                ("docs: explain the thing", Some("v0.2.0".to_string())),
            ],
            Some("https://github.com/example/project.git"),
        );

        let md = render(&repo, true);

        assert!(
            section(&md, "0.2.0").contains("No notable changes."),
            "{md}"
        );
    }

    /// A section with something to list has no placeholder, and the
    /// unreleased section has none either.
    #[test]
    fn the_placeholder_is_only_for_a_release_with_nothing_to_list() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat: first", Some("v0.1.0".to_string())),
                ("docs: explain the thing", None),
            ],
            Some("https://github.com/example/project.git"),
        );

        let md = render(&repo, false);

        assert!(!md.contains("No notable changes."), "{md}");
        assert!(section(&md, "0.1.0").contains("feat: first"), "{md}");
    }

    /// A placeholder is followed by a blank line, as a list is, so that the
    /// next heading has one before it.
    #[test]
    fn the_placeholder_is_followed_by_a_blank_line() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat: first", Some("v0.1.0".to_string())),
                ("docs: explain the thing", Some("v0.2.0".to_string())),
                ("docs: explain another thing", Some("v0.3.0".to_string())),
                ("fix: fourth", None),
            ],
            Some("https://github.com/example/project.git"),
        );

        for summary in [false, true] {
            let md = render(&repo, summary);
            assert!(
                md.contains("No notable changes.\n\n## [0.2.0]"),
                "summary {summary}: {md}"
            );
        }
    }

    /// With `--next-version` the new section is a release, so a release of
    /// only unpublished commits has its heading, which the release hook needs.
    #[test]
    fn the_next_version_has_a_section_when_its_commits_are_all_unpublished() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat: first", Some("v0.1.0".to_string())),
                ("docs: explain the thing", None),
            ],
            Some("https://github.com/example/project.git"),
        );

        let md = render_with_next_version(&repo, None, None, "0.2.0");

        assert!(
            section(&md, "0.2.0").contains("No notable changes."),
            "{md}"
        );
        assert!(
            md.contains(&format!("[0.2.0]: {BASE}/compare/v0.1.0...v0.2.0")),
            "{md}"
        );
        assert_headings_and_links_match(&md);
    }

    /// A release that has no commit of its own is still a release, with its
    /// heading and its link; an unreleased section with nothing in it has
    /// neither.
    #[test]
    fn a_release_with_no_commits_has_its_heading_and_link() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat: first", Some("v0.1.0".to_string())),
                ("fix: second", Some("v0.2.0".to_string())),
            ],
            Some("https://github.com/example/project.git"),
        );
        let head = repo.head().unwrap().peel_to_commit().unwrap();
        repo.tag_lightweight("v0.2.1", head.as_object(), false)
            .unwrap();

        for summary in [false, true] {
            let md = render(&repo, summary);

            assert!(
                section(&md, "0.2.1").contains("No notable changes."),
                "summary {summary}: {md}"
            );
            assert!(md.contains("[0.2.1]: "), "summary {summary}: {md}");
            assert!(!md.contains("Unreleased"), "summary {summary}: {md}");
            assert_headings_and_links_match(&md);
        }
    }

    /// An unreleased section with no commits has no heading, with summaries too.
    #[test]
    fn an_empty_unreleased_section_is_left_out_with_summaries() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat: first", Some("v0.1.0".to_string())),
                ("fix: second", Some("v0.2.0".to_string())),
            ],
            Some("https://github.com/example/project.git"),
        );

        let md = render(&repo, true);

        assert!(md.contains("## [0.2.0]"), "{md}");
        assert!(!md.contains("## [Unreleased]"), "{md}");
    }

    /// The version being released has its section even when nothing in the
    /// history relates to it, as a forced release of a package does.
    #[test]
    fn the_next_version_has_a_section_when_it_has_no_commits() {
        let (_td, repo) = repo_with_tags(
            &[
                ("feat: first", Some("v0.1.0".to_string())),
                ("fix: second", Some("v0.2.0".to_string())),
            ],
            Some("https://github.com/example/project.git"),
        );

        for summary in [false, true] {
            let mut builder = ChangeLog::builder();
            let md = builder
                .with_summary_flag(summary)
                .walk_repository(&repo)
                .expect("walk")
                .update_unreleased_to_next_version(Some(&"0.3.0".to_string()))
                .build()
                .to_string();

            assert!(
                section(&md, "0.3.0").contains("No notable changes."),
                "summary {summary}: {md}"
            );
            assert_headings_and_links_match(&md);
        }
    }
}
