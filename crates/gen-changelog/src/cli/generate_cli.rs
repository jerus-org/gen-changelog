use std::path::PathBuf;

use clap::Parser;
use gen_changelog::{
    ChangeLog, ChangeLogConfig, DEFAULT_CHANGELOG_FILENAME, EntryPrefix, Error, ReleasePattern,
    RustPackages, YankedReleases,
};
use git2::Repository;

/// Accepts only a semantic version, such as `1.2.3` or `1.3.0-rc.1`.
fn parse_next_version(value: &str) -> Result<String, String> {
    match semver::Version::parse(value) {
        Ok(_) => Ok(value.to_string()),
        Err(e) => Err(format!(
            "`{value}` is not a semantic version ({e}); write it as `1.2.3`, without a prefix such as `v`"
        )),
    }
}

#[derive(Parser, Debug)]
pub(crate) struct GenerateCli {
    /// The next version number for unreleased changes
    #[arg(short, long, value_parser = parse_next_version)]
    next_version: Option<String>,
    /// The number of level 2 headings (releases) to show in the change log (default: all)
    #[arg(short, long)]
    releases: Option<u8>,
    /// Path to a configuration file
    #[arg(short, long)]
    config_file: Option<String>,
    /// Path to the repository
    #[arg(long, default_value = ".")]
    repository_dir: String,
    /// Add a line to each release that counts the commits listed under each heading
    #[arg(short, long)]
    display_summaries: bool,
    /// Add a commit group by name; repeat for each group
    #[arg(long)]
    add_groups: Vec<String>,
    /// Remove a commit group by name; repeat for each group
    #[arg(long)]
    remove_groups: Vec<String>,
    /// Generate the change log for one package of a workspace
    #[arg(short, long)]
    package: Option<String>,
    /// Do not write the change log file
    #[arg(short = 'S', long)]
    no_save: bool,
    /// Print the change log to standard output
    #[arg(short, long)]
    show: bool,
    /// Name of the change log file
    #[arg(long, default_value = DEFAULT_CHANGELOG_FILENAME)]
    name: String,
    /// Include merge commits in the change log
    #[arg(long)]
    include_merge_commits: bool,
    /// List commits with an unrecognised type, and commits that are not
    /// conventional commits, under Miscellaneous
    #[arg(long)]
    include_unrecognised_commits: bool,
    /// What an entry shows of the `type(scope):` prefix of its commit: `full`,
    /// `scope` or `none` (default: full)
    ///
    /// Breaking Changes and Miscellaneous always keep the full subject. When the
    /// option is not given, the value of `entry-prefix` in the configuration
    /// file is used, and `full` when there is none.
    #[arg(long, value_enum)]
    entry_prefix: Option<EntryPrefixArg>,
    /// With a package, write the releases before its own tags even if no
    /// commit relates to it
    #[arg(long)]
    keep_earlier_releases: bool,
    /// Path to a file listing the yanked versions (default: yanked.toml, read when
    /// it is in the current directory)
    #[arg(long)]
    yanked_file: Option<String>,
}

impl GenerateCli {
    pub(crate) fn run(&self) -> Result<(), Error> {
        log::debug!("Arguments to apply: {self:#?}");
        let repo_dir = PathBuf::new().join(&self.repository_dir);
        log::debug!("{}", repo_dir.display());
        let repository = Repository::open(&repo_dir)
            .unwrap_or_else(|_| panic!("unable to open the repository at {}", repo_dir.display()));

        // Anchor output to an absolute repository path so the changelog is
        // written to the right place regardless of the working directory the
        // command runs from (e.g. a crate dir under a release hook) — issue
        // #284. Fall back to the given path if it cannot be canonicalised.
        let repo_root = repo_dir.canonicalize().unwrap_or_else(|_| repo_dir.clone());

        let rust_package = if self.package.is_some() {
            let packages = RustPackages::new(&repo_dir)?;
            log::debug!("{packages:?}");
            if let Some(p) = &self.package {
                packages.packages_by_name.get(p).cloned()
            } else {
                None
            }
        } else {
            None
        };

        let mut config = self.make_config()?;

        // When targeting a specific package, treat only that package's
        // `<package>-v*` tags as release boundaries so the workspace shadow
        // `v*` tags do not produce duplicate/empty sections (issue #274).
        if self.package.is_some() {
            config.set_release_pattern(ReleasePattern::PackagePrefix("v".to_string()));
        }

        let yanked_releases = if let Some(file) = &self.yanked_file {
            YankedReleases::from_file(file)?
        } else {
            YankedReleases::from_file_or_default()?
        };

        let mut change_log_builder = ChangeLog::builder();
        let change_log = change_log_builder
            .with_config(config)
            .with_summary_flag(self.display_summaries)
            .with_keep_earlier_releases(self.keep_earlier_releases)
            .with_yanked_releases(yanked_releases)
            .with_rust_package(rust_package)
            .with_package_name(self.package.clone())
            .with_repository_root(Some(repo_root))
            .walk_repository(&repository)?
            .update_unreleased_to_next_version(self.next_version.as_ref())
            .build();

        let unlisted = change_log.unlisted_commits();
        if unlisted > 0 {
            eprintln!(
                "note: {unlisted} commit(s) left out of the change log because their type is not recognised or they are not conventional commits; list them with --include-unrecognised-commits or `include-unrecognised-commits = true` in the configuration"
            );
        }

        if !self.no_save {
            // Propagate save failures instead of silently exiting 0 (issue #284).
            change_log.save(&self.name)?;
        }
        if self.show {
            println!("{change_log}");
        }
        Ok(())
    }

    fn make_config(&self) -> Result<ChangeLogConfig, gen_changelog::Error> {
        let mut config = if let Some(cfg) = &self.config_file {
            ChangeLogConfig::from_file(cfg)?
        } else {
            ChangeLogConfig::from_file_or_default()?
        };
        log::debug!("initial config to build on: {config:?}");

        config.publish_security();
        config.publish_dependencies();
        config.publish_lifecycle();
        config.set_display_sections(self.releases);
        config.add_commit_groups(&self.add_groups);
        config.remove_commit_groups(&self.remove_groups);
        config.set_include_merge_commits(self.include_merge_commits);
        if self.include_unrecognised_commits {
            config.set_include_unrecognised_commits(true);
        }
        if let Some(prefix) = self.entry_prefix {
            config.set_entry_prefix(prefix.into());
        }

        log::debug!("{config:#?}");
        Ok(config)
    }
}

/// The values of `--entry-prefix`.
#[derive(Debug, Clone, Copy, clap::ValueEnum)]
enum EntryPrefixArg {
    /// the subject as written: `fix(cli): add a flag`
    Full,
    /// the scope without the type: `cli: add a flag`
    Scope,
    /// the description only: `add a flag`
    None,
}

impl From<EntryPrefixArg> for EntryPrefix {
    fn from(arg: EntryPrefixArg) -> Self {
        match arg {
            EntryPrefixArg::Full => EntryPrefix::Full,
            EntryPrefixArg::Scope => EntryPrefix::Scope,
            EntryPrefixArg::None => EntryPrefix::None,
        }
    }
}
