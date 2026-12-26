use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fmt,
    fs::read_to_string,
    path::PathBuf,
};

mod group;
mod group_mgmt;
mod heading_serde;
mod test_config_serialization;

pub(crate) mod heading_mgmt;

use group::Group;
use group_mgmt::GroupMgmt;
use heading_mgmt::HeadingMgmt;
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{self, MapAccess, Unexpected, Visitor, value::MapAccessDeserializer},
    ser::{SerializeMap, SerializeStruct},
};
use titlecase::Titlecase;

use crate::Error;

/// Default groups configuration with their conventional commit types and
/// publish flags
const DEFAULT_GROUPS: [(&str, &[&str; 2], bool); 16] = [
    ("Added", &["feat", "feat"], true),
    ("Fixed", &["fix", "fix"], true),
    ("Changed", &["refactor", "refactor"], true),
    ("Security", &["security", "security"], false),
    ("Dependencies", &["dependency", "dependency"], true),
    ("Build", &["build", "build"], false),
    ("Documentation", &["doc", "docs"], false),
    ("Chore", &["chore", "chore"], false),
    ("Continuous Integration", &["ci", "ci"], false),
    ("Testing", &["test", "test"], false),
    ("Deprecated", &["deprecated", "deprecated"], true),
    ("Removed", &["removed", "removed"], true),
    ("Performance", &["perf", "perf"], true),
    ("Style", &["style", "style"], false),
    ("Reverted", &["revert", "revert"], false),
    ("Miscellaneous", &["misc", "misc"], false),
];

/// The templates that recognise an advisory id, used when the configuration
/// has none of its own.
const DEFAULT_ADVISORY_TEMPLATES: [&str; 3] = [
    r"(?i)\bRUSTSEC-\d{4}-\d{4}\b",
    r"(?i)\bCVE-\d{4}-\d{4,}\b",
    r"(?i)\bGHSA-[0-9a-z]{4}-[0-9a-z]{4}-[0-9a-z]{4}\b",
];

/// The commit scopes that mark a dependency update, used when the configuration
/// has none of its own: `deps` is what Renovate and Dependabot write, and
/// `deps-dev` is Dependabot's for a development dependency.
const DEFAULT_DEPENDENCY_SCOPES: [&str; 2] = ["deps", "deps-dev"];

/// The patterns that recognise a dependency update, used when the configuration
/// has none of its own: Renovate (`update rust crate clap to 4.6.7`), Dependabot
/// (`bump clap from 4.6.6 to 4.6.7`) and a lock file refresh, which has no
/// version. Each allows a gitmoji, as a symbol or a `:shortcode:`, before the type, and the suffix of a squash
/// merge, `(#123)`, of Renovate, `- autoclosed`, or of Dependabot, `in /dir`.
const DEFAULT_DEPENDENCY_COLLAPSE: [&str; 3] = [
    r"(?i)^(?:(?:[^\x00-\x7F\p{L}\p{N}]+|:[a-z0-9_+-]+:)\s)*\w+(?:\([^)]*\))?!?: update (?:[a-z]+ ){1,2}(?P<crate>\S+) to v?(?P<version>\S+?)(?:\s+-\s+autoclosed)?(?:\s+\(#\d+\))?$",
    r"(?i)^(?:(?:[^\x00-\x7F\p{L}\p{N}]+|:[a-z0-9_+-]+:)\s)*\w+(?:\([^)]*\))?!?: bump (?P<crate>\S+) from \S+ to v?(?P<version>\S+?)(?:\s+in\s+\S+)?(?:\s+\(#\d+\))?$",
    r"(?i)^(?:(?:[^\x00-\x7F\p{L}\p{N}]+|:[a-z0-9_+-]+:)\s)*\w+(?:\([^)]*\))?!?: (?P<crate>lock file maintenance)(?:\s+\(#\d+\))?$",
];

/// The conventional commit types of the default `Security` group.
const SECURITY_TYPES: [&str; 1] = ["security"];

/// The conventional commit types of the default `Dependencies` group.
const DEPENDENCY_TYPES: [&str; 1] = ["dependency"];

/// The groups a `Deprecated:` or `Removed:` footer lists a commit under, each
/// with the type of its name.
const LIFECYCLE_GROUPS: [(&str, &str); 2] = [("Deprecated", "deprecated"), ("Removed", "removed")];

/// Default configuration file name
const DEFAULT_CONFIG_FILE: &str = "gen-changelog.toml";

/// Documentation comment for groups section in generated TOML
const GROUPS_COMMENT: &str = r#"# Group tables define the third-level headings used to organize commits in the changelog.
# Each group has the following properties:
#   - name: Display name for the group (should match the table name)
#   - publish: Controls whether this group appears in the published changelog
#   - cc-types: Array of conventional commit types that belong to this group
#
# To add a new group:
#   1. Copy an existing group table
#   2. Update the table name (e.g., [groups.MyGroup])
#   3. Set the name field to match the table name
#   4. Add the appropriate conventional commit types to cc-types
#
# Example:
# [groups.MyGroup]
# name = "MyGroup"
# publish = true
# cc-types = ["mygroup"]
# 
# Note: Each commit type should only belong to one group.
"#;

/// Documentation comment for headings section in generated TOML
const HEADINGS_COMMENT: &str = r"# Defines the display order of groups in the changelog.
# Groups are listed with their priority values (lower numbers appear first).
# Only groups that should be displayed need to be included here.
";

/// Documentation comment for display-sections in generated TOML
const DISPLAY_SECTIONS_COMMENT: &str = r#"# Controls the number of changelog sections to display.
# Each section represents a second-level heading and can be either:
#   - "unreleased" for pending changes
#   - A version number for released versions
# This setting limits the changelog to show only the most recent releases.
# Write it as "all", "one" or a number of sections, for example
# display-sections = 3
# The table form that `gen-changelog config --save` writes is also read.
"#;

/// Documentation comment for include-merge-commits in generated TOML
const INCLUDE_MERGE_COMMITS_COMMENT: &str = r#"# Controls whether merge commits are included in the changelog.
# Merge commits (commits with two or more parents) are excluded by default
# because they typically duplicate their constituent commits.
# Set to true to include merge commits in the generated changelog.
"#;

/// Documentation comment for include-unrecognised-commits in generated TOML
const INCLUDE_UNRECOGNISED_COMMITS_COMMENT: &str = r#"# Controls whether commits with an unrecognised type (one that no group lists
# in cc-types, for example `wip:`), and commits that are not conventional commits, are listed.
# They are left out by default. Set to true to list them under Miscellaneous.
"#;

/// What an entry of the change log shows of the `type(scope):` prefix of its
/// commit.
///
/// In a configuration file the setting is `entry-prefix`, written as `"full"`,
/// `"scope"` or `"none"`.
///
/// # Examples
///
/// ```rust
/// use gen_changelog::{ChangeLogConfig, EntryPrefix};
///
/// let mut config = ChangeLogConfig::default();
/// assert_eq!(EntryPrefix::Full, config.entry_prefix());
///
/// config.set_entry_prefix(EntryPrefix::Scope);
/// assert_eq!(EntryPrefix::Scope, config.entry_prefix());
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EntryPrefix {
    /// The subject as written, `fix(cli): add a flag`.
    #[default]
    Full,
    /// The scope without the type, `cli: add a flag`.
    Scope,
    /// The description only, `add a flag`.
    None,
}

/// Documentation comment for entry-prefix in generated TOML
const ENTRY_PREFIX_COMMENT: &str = r#"# What an entry shows of the `type(scope):` prefix of its commit.
# "full" is the subject as written, `fix(cli): add a flag`; "scope" keeps the
# scope, `cli: add a flag`; "none" is the description only, `add a flag`.
# Entries under Breaking Changes and Miscellaneous always keep the full subject.
"#;

/// Configures how many changelog sections to display in the generated output.
///
/// Each section typically represents a version or release, with the
/// "unreleased" section containing commits since the last release.
///
/// In a configuration file the setting is written as `"all"`, `"one"` or a
/// number of sections (`1` is the same as `"one"`). The table that
/// `config --save` writes (`[display-sections]` with a `variant`) is also read.
///
/// # Examples
///
/// ```rust, ignore
/// // Show all available sections
/// let all = DisplaySections::All;
///
/// // Show only the most recent section
/// let one = DisplaySections::One;
///
/// // Show exactly 5 sections
/// let custom = DisplaySections::Custom(5);
/// ```
#[derive(Debug, Default, Serialize, Clone)]
#[serde(rename_all = "kebab-case")]
#[serde(tag = "variant", content = "data")]
pub(crate) enum DisplaySections {
    #[default]
    /// Display all available sections (releases and unreleased changes)
    All,
    /// Display only the most recent section (latest release or unreleased if no
    /// releases)
    One,
    /// Display the specified number of sections, or all sections if fewer are
    /// available
    Custom(u8),
}

/// The table form of [`DisplaySections`], as written by `config --save`.
#[derive(Deserialize)]
#[serde(remote = "DisplaySections")]
#[serde(rename_all = "kebab-case")]
#[serde(tag = "variant", content = "data")]
enum DisplaySectionsTable {
    All,
    One,
    Custom(u8),
}

impl<'de> Deserialize<'de> for DisplaySections {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(DisplaySectionsVisitor)
    }
}

struct DisplaySectionsVisitor;

impl<'de> Visitor<'de> for DisplaySectionsVisitor {
    type Value = DisplaySections;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(
            r#""all", "one", a number of sections from 1 to 255, or a table with a `variant`"#,
        )
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
        match value.to_ascii_lowercase().as_str() {
            "all" => Ok(DisplaySections::All),
            "one" => Ok(DisplaySections::One),
            _ => Err(E::invalid_value(Unexpected::Str(value), &self)),
        }
    }

    fn visit_u64<E: de::Error>(self, value: u64) -> Result<Self::Value, E> {
        match u8::try_from(value) {
            Ok(1) => Ok(DisplaySections::One),
            Ok(n) if n > 1 => Ok(DisplaySections::Custom(n)),
            _ => Err(E::invalid_value(Unexpected::Unsigned(value), &self)),
        }
    }

    fn visit_i64<E: de::Error>(self, value: i64) -> Result<Self::Value, E> {
        match u64::try_from(value) {
            Ok(n) => self.visit_u64(n),
            Err(_) => Err(E::invalid_value(Unexpected::Signed(value), &self)),
        }
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
        DisplaySectionsTable::deserialize(MapAccessDeserializer::new(map))
    }
}

/// Defines patterns for identifying Git tags as release tags.
///
/// This is used to filter which tags should be considered as releases
/// when generating the changelog from Git history.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "kebab-case")]
pub enum ReleasePattern {
    /// Match tags with the specified prefix (e.g., "v" matches "v1.0.0")
    Prefix(String),
    /// Match tags with a package-specific prefix (e.g., "pkg-v" matches
    /// "pkg-v1.0.0")
    PackagePrefix(String),
}

/// Main configuration structure for changelog generation.
///
/// This struct controls all aspects of changelog generation including:
/// - Which commit types are grouped together
/// - The display order of groups in the changelog
/// - How many changelog sections to show
/// - How to identify release tags
///
/// # Configuration File Format
///
/// The configuration is typically stored in a TOML file with the following
/// structure:
///
/// ```toml
/// display-sections = "all"
///
/// [groups.Added]
/// name = "Added"
/// publish = true
/// cc-types = ["feat"]
///
/// [headings]
/// 10 = "Added"
/// 20 = "Fixed"
/// ```
///
/// # Examples
///
/// ```rust, ignore
/// use gen_changelog::ChangeLogConfig;
///
/// # fn main() -> Result<(), gen_changelog::Error> {
/// // Load config from default file or use defaults
/// let config = ChangeLogConfig::from_file_or_default()?;
///
/// // Load config from specific file
/// let config = ChangeLogConfig::from_file("custom-config.toml")?;
///
/// // Create default config
/// let config = ChangeLogConfig::default();
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
#[serde(rename_all = "kebab-case")]
pub struct ChangeLogConfig {
    /// Groups that organize conventional commit types under specific headings.
    ///
    /// Each group maps one or more conventional commit types (like "feat",
    /// "fix") to a display heading (like "Added", "Fixed") and controls
    /// whether that group should be published in the changelog.
    groups: HashMap<String, Group>,

    /// Ordered list of headings to display in the changelog.
    ///
    /// The BTreeMap key represents the display priority (lower numbers first),
    /// and the value is the heading name. Only groups marked for publishing
    /// and included in this map will appear in the final changelog.
    #[serde(with = "heading_serde")]
    headings: BTreeMap<u8, String>,

    /// Controls how many changelog sections to include in the output.
    ///
    /// This affects whether the changelog shows all releases, just the latest,
    /// or a specific number of recent releases.
    display_sections: DisplaySections,

    /// Controls whether merge commits are included in the changelog.
    ///
    /// Merge commits (commits with two or more parents) are excluded by default
    /// because they typically duplicate their constituent commits.
    include_merge_commits: bool,

    /// Controls whether commits with an unrecognised type, and commits that are
    /// not conventional commits, are listed under `Miscellaneous`.
    ///
    /// They are left out by default.
    include_unrecognised_commits: bool,

    /// Regular expressions that recognise an advisory id, such as
    /// `RUSTSEC-2026-0001`, in the subject or body of a commit.
    ///
    /// A commit that matches one is listed under `Security` when that group is
    /// published, whatever its type. The list replaces the default one, so an
    /// empty list turns the rule off.
    advisory_templates: Vec<String>,

    /// Commit scopes that mark a dependency update, such as `deps`, matched in
    /// any case.
    ///
    /// A commit whose scope is in the list is listed under `Dependencies` when
    /// that group is published, whatever its type. The list is `deps` and
    /// `deps-dev` by default, and replaces the default one, so an empty list
    /// chooses no group.
    dependency_scopes: Vec<String>,

    /// Regular expressions that recognise a dependency update in the subject of
    /// a commit listed under `Dependencies`, so that the updates of a release
    /// are listed once, at their newest version.
    ///
    /// Each has a group named `crate`, and may have one named `version`. The
    /// list replaces the default one, so an empty list turns the rule off.
    dependency_collapse: Vec<String>,

    /// What an entry shows of the `type(scope):` prefix of its commit.
    ///
    /// The subject as written by default. Entries under `Breaking Changes` and
    /// `Miscellaneous` always keep it.
    entry_prefix: EntryPrefix,

    /// Pattern used to identify Git tags as release tags.
    ///
    /// This field is not serialized to/from configuration files and uses
    /// a default prefix of "v" for version tags.
    #[serde(skip)]
    release_pattern: ReleasePattern,
}

/// The groups of a configuration in the order a reader meets them in the change
/// log: those of the headings, in the order of the headings, then the others by
/// name. A heading with no group is left out.
struct OrderedGroups<'a> {
    groups: &'a HashMap<String, Group>,
    headings: &'a BTreeMap<u8, String>,
}

impl Serialize for OrderedGroups<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut written: HashSet<&str> = HashSet::new();
        let mut ordered: Vec<(&String, &Group)> = Vec::with_capacity(self.groups.len());
        for heading in self.headings.values() {
            if let Some((name, group)) = self.groups.get_key_value(heading) {
                if written.insert(name) {
                    ordered.push((name, group));
                }
            }
        }
        let mut rest: Vec<(&String, &Group)> = self
            .groups
            .iter()
            .filter(|(name, _)| !written.contains(name.as_str()))
            .collect();
        rest.sort_by(|a, b| a.0.cmp(b.0));
        ordered.extend(rest);

        let mut map = serializer.serialize_map(Some(ordered.len()))?;
        for (name, group) in ordered {
            map.serialize_entry(name, group)?;
        }
        map.end()
    }
}

/// The headings as the file writes them: each name with its place.
struct HeadingsView<'a>(&'a BTreeMap<u8, String>);

impl Serialize for HeadingsView<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        heading_serde::serialize(self.0, serializer)
    }
}

impl Serialize for ChangeLogConfig {
    /// Writes the settings under the names the file reads, with the group tables
    /// in the order of the headings, so that saving a configuration twice gives
    /// the same text. Every field is named here, so a field added to the
    /// configuration without a place in the file does not compile.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let Self {
            groups,
            headings,
            display_sections,
            include_merge_commits,
            include_unrecognised_commits,
            advisory_templates,
            dependency_scopes,
            dependency_collapse,
            entry_prefix,
            // not part of the file: the command line sets it
            release_pattern: _,
        } = self;

        let mut file = serializer.serialize_struct("ChangeLogConfig", 9)?;
        file.serialize_field("groups", &OrderedGroups { groups, headings })?;
        file.serialize_field("headings", &HeadingsView(headings))?;
        file.serialize_field("display-sections", display_sections)?;
        file.serialize_field("include-merge-commits", include_merge_commits)?;
        file.serialize_field("include-unrecognised-commits", include_unrecognised_commits)?;
        file.serialize_field("advisory-templates", advisory_templates)?;
        file.serialize_field("dependency-scopes", dependency_scopes)?;
        file.serialize_field("dependency-collapse", dependency_collapse)?;
        file.serialize_field("entry-prefix", entry_prefix)?;
        file.end()
    }
}

/// Fails on the first pattern that is not a valid regular expression or has no
/// group named `crate`.
pub(crate) fn check_collapse_patterns(patterns: &[String]) -> Result<(), Error> {
    for pattern in patterns {
        let re = lazy_regex::regex::Regex::new(pattern)
            .map_err(|e| Error::InvalidCollapsePattern(pattern.clone(), e.to_string()))?;
        if !re.capture_names().flatten().any(|n| n == "crate") {
            return Err(Error::InvalidCollapsePattern(
                pattern.clone(),
                "it has no group named `crate`".to_string(),
            ));
        }
    }

    Ok(())
}

/// Fails on the first template that is not a valid regular expression.
pub(crate) fn check_templates(templates: &[String]) -> Result<(), Error> {
    for template in templates {
        lazy_regex::regex::Regex::new(template)
            .map_err(|e| Error::InvalidAdvisoryTemplate(template.clone(), e.to_string()))?;
    }

    Ok(())
}

impl Default for ChangeLogConfig {
    /// Creates a default configuration with standard conventional commit
    /// groups.
    ///
    /// The default configuration includes:
    /// - 16 predefined groups for common conventional commit types
    /// - Only "Added", "Fixed", "Changed", "Performance", "Security" and
    ///   "Dependencies" groups are published by default
    /// - Display all sections
    /// - Use "v" prefix for release tag identification
    fn default() -> Self {
        let mut groups = HashMap::new();
        let mut groups_mapping = BTreeMap::new();

        // Initialize default groups from the constant array
        for g in DEFAULT_GROUPS {
            let group = Group::new_with_name_types_and_publish_flag(g.0, g.1, g.2);
            groups.add_group(group);
            for key in g.1 {
                groups_mapping.insert(key.to_string(), g.0.to_string());
            }
        }
        log::trace!("default groups {groups:?}");
        log::trace!("default groups mapping: {groups_mapping:?}");

        let publish_groups: Vec<&Group> = groups
            .iter()
            .filter(|item| item.1.publish())
            .map(|item| item.1)
            .collect();

        log::trace!("{} groups to publish in change log", publish_groups.len());

        // Set up default headings for the most common groups
        let mut headings = BTreeMap::new();
        headings.add_heading("Added");
        headings.add_heading("Fixed");
        headings.add_heading("Changed");
        headings.add_heading("Performance");
        headings.add_heading("Security");
        headings.add_heading("Dependencies");
        headings.add_heading("Deprecated");
        headings.add_heading("Removed");

        log::trace!("default headings to publish {headings:?}");

        let release_pattern = ReleasePattern::Prefix(String::from("v"));

        Self {
            groups,
            headings,
            display_sections: DisplaySections::default(),
            include_merge_commits: false,
            include_unrecognised_commits: false,
            advisory_templates: DEFAULT_ADVISORY_TEMPLATES
                .iter()
                .map(ToString::to_string)
                .collect(),
            dependency_scopes: DEFAULT_DEPENDENCY_SCOPES
                .iter()
                .map(ToString::to_string)
                .collect(),
            dependency_collapse: DEFAULT_DEPENDENCY_COLLAPSE
                .iter()
                .map(ToString::to_string)
                .collect(),
            entry_prefix: EntryPrefix::Full,
            release_pattern,
        }
    }
}

impl ChangeLogConfig {
    /// Loads configuration from the default config file, or returns default
    /// config if file doesn't exist.
    ///
    /// This method first checks if the default configuration file
    /// (`gen-changelog.toml`) exists in the current directory. If it does,
    /// it loads the configuration from that file. Otherwise, it returns the
    /// default configuration.
    ///
    /// # Returns
    ///
    /// * `Ok(ChangeLogConfig)` - The loaded or default configuration
    /// * `Err(Error)` - If the file exists but cannot be read or parsed
    ///
    /// # Examples
    ///
    /// ```rust
    /// use gen_changelog::ChangeLogConfig;
    ///
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let config = ChangeLogConfig::from_file_or_default()?;
    ///
    /// # Ok(())
    /// # }
    /// ```
    pub fn from_file_or_default() -> Result<Self, Error> {
        let file = PathBuf::new().join(DEFAULT_CONFIG_FILE);
        if file.exists() && file.is_file() {
            Ok(ChangeLogConfig::from_file(file)?)
        } else {
            Ok(ChangeLogConfig::default())
        }
    }

    /// Loads configuration from a specified file path.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the TOML configuration file
    ///
    /// # Returns
    ///
    /// * `Ok(ChangeLogConfig)` - The loaded configuration
    /// * `Err(Error)` - If the file cannot be read or the TOML cannot be parsed
    ///
    /// # Examples
    ///
    /// ```rust, ignore
    /// use std::path::PathBuf;
    /// use gen_changelog::ChangeLogConfig;
    ///
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let config = ChangeLogConfig::from_file("my-config.toml")?;
    /// let config = ChangeLogConfig::from_file(PathBuf::new().join("configs/changelog.toml"))?;
    ///
    /// # Ok(())
    /// # }
    /// ```
    pub fn from_file<P: Into<PathBuf>>(path: P) -> Result<Self, Error> {
        let file = read_to_string(path.into())?;
        let config = toml::from_str::<ChangeLogConfig>(&file)?;
        check_templates(&config.advisory_templates)?;
        check_collapse_patterns(&config.dependency_collapse)?;

        Ok(config)
    }

    /// Returns a reference to the ordered headings that will be displayed in
    /// the changelog.
    ///
    /// The returned BTreeMap has priority values as keys (lower numbers =
    /// higher priority) and heading names as values. Only headings in this
    /// map will appear in the generated changelog.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use gen_changelog::ChangeLogConfig;
    ///
    /// let config = ChangeLogConfig::default();
    /// for (priority, heading) in config.headings() {
    ///     println!("Priority {}: {}", priority, heading);
    /// }
    /// ```
    pub fn headings(&self) -> &BTreeMap<u8, String> {
        &self.headings
    }

    /// Returns a mapping of conventional commit types to their corresponding
    /// group names.
    ///
    /// This creates a new BTreeMap where each key is a conventional commit type
    /// (like "feat", "fix") and each value is the group name it belongs to
    /// (like "Added", "Fixed").
    ///
    /// # Returns
    ///
    /// A BTreeMap mapping commit types to group names
    ///
    /// # Examples
    ///
    /// ```rust
    /// use gen_changelog::ChangeLogConfig;
    ///
    /// let config = ChangeLogConfig::default();
    /// let mapping = config.groups_mapping();
    /// assert_eq!(mapping.get("feat"), Some(&"Added".to_string()));
    /// assert_eq!(mapping.get("fix"), Some(&"Fixed".to_string()));
    /// ```
    pub fn groups_mapping(&self) -> BTreeMap<String, String> {
        let mut groups_mapping = BTreeMap::new();
        for g in self.groups_by_name() {
            for key in g.cc_types() {
                groups_mapping.insert(key.to_lowercase(), g.name().to_string());
            }
        }
        groups_mapping
    }

    /// The groups in the order of their names, so that what a type in two
    /// groups maps to does not depend on the order of a hash map.
    fn groups_by_name(&self) -> Vec<&Group> {
        let mut groups: Vec<&Group> = self.groups.values().collect();
        groups.sort_by(|a, b| a.name().cmp(b.name()));
        groups
    }

    /// The types that more than one group lists, each with the names of its
    /// groups. The mapping sends such a type to the group whose name sorts
    /// last.
    pub(crate) fn duplicate_types(&self) -> Vec<(String, Vec<String>)> {
        let mut owners: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for g in self.groups_by_name() {
            for key in g.cc_types() {
                let names = owners.entry(key.to_lowercase()).or_default();
                if !names.iter().any(|n| n == g.name()) {
                    names.push(g.name().to_string());
                }
            }
        }

        owners
            .into_iter()
            .filter(|(_, names)| names.len() > 1)
            .collect()
    }

    /// Saves the configuration to a file or prints it to stdout.
    ///
    /// The saved configuration includes helpful comments explaining each
    /// section. If no filename is provided, the configuration is printed to
    /// stdout.
    ///
    /// # Arguments
    ///
    /// * `file` - Optional filename to save to. If `None`, prints to stdout.
    ///
    /// # Returns
    ///
    /// * `Ok(())` - Configuration saved successfully
    /// * `Err(Error)` - Failed to serialize configuration or write file
    ///
    /// # Examples
    ///
    /// ```rust,no_run
    /// use gen_changelog::ChangeLogConfig;
    ///
    /// # #[allow(non_snake_case)]
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let config = ChangeLogConfig::default();
    ///
    /// // Save to file
    /// config.save(Some("my-config.toml"))?;
    ///
    /// // Print to stdout
    /// config.save(None)?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn save(&self, file: Option<&str>) -> Result<(), Error> {
        let mut toml_string = toml::to_string_pretty(self)?;

        // Add helpful comments to different sections
        if let Some(idx) = toml_string.find("[groups.") {
            toml_string.insert_str(idx, GROUPS_COMMENT);
        }
        if let Some(idx) = toml_string.find("[headings]") {
            toml_string.insert_str(idx, HEADINGS_COMMENT)
        }
        if let Some(idx) = toml_string.find("[display-sections]") {
            toml_string.insert_str(idx, DISPLAY_SECTIONS_COMMENT)
        } else if let Some(idx) = toml_string.find("display-sections") {
            toml_string.insert_str(idx, DISPLAY_SECTIONS_COMMENT)
        }
        if let Some(idx) = toml_string.find("include-merge-commits") {
            toml_string.insert_str(idx, INCLUDE_MERGE_COMMITS_COMMENT)
        }
        if let Some(idx) = toml_string.find("include-unrecognised-commits") {
            toml_string.insert_str(idx, INCLUDE_UNRECOGNISED_COMMITS_COMMENT)
        }
        if let Some(idx) = toml_string.find("entry-prefix") {
            toml_string.insert_str(idx, ENTRY_PREFIX_COMMENT)
        }

        if let Some(f) = file {
            std::fs::write(f, toml_string)?;
        } else {
            println!("{toml_string}")
        }
        Ok(())
    }
}

impl ChangeLogConfig {
    /// Adds multiple groups to the published groups list and updates headings.
    ///
    /// Each group name is converted to title case before processing.
    ///
    /// # Arguments
    ///
    /// * `groups` - Slice of group names to add to published list
    ///
    /// # Returns
    ///
    /// A mutable reference to self for method chaining
    ///
    /// # Examples
    ///
    /// ```rust
    /// use gen_changelog::ChangeLogConfig;
    ///
    /// let mut config = ChangeLogConfig::default();
    /// config.add_commit_groups(&[
    ///     "testing".to_string(),
    ///     "build".to_string(),
    /// ]);
    /// ```
    pub fn add_commit_groups(&mut self, groups: &[String]) -> &mut Self {
        for g in groups {
            self.publish_group(&g.titlecase());
        }
        self
    }

    /// Sets a specific group to be published in the changelog.
    ///
    /// This method updates the group's publish flag and adds the group to the
    /// headings list if it's not already there.
    ///
    /// # Arguments
    ///
    /// * `group_name` - Name of the group to publish
    ///
    /// # Returns
    ///
    /// A mutable reference to self for method chaining
    ///
    /// # Examples
    ///
    /// ```rust
    /// use gen_changelog::ChangeLogConfig;
    ///
    /// let mut config = ChangeLogConfig::default();
    /// config.publish_group("Testing");
    /// ```
    pub fn publish_group(&mut self, group_name: &str) -> &mut Self {
        self.groups.set_to_publish(group_name);
        self.headings.add_heading(group_name);
        log::trace!("headings to publish: `{:?}`", self.headings);
        self
    }

    /// Returns `true` when the configuration has a group with this name.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use gen_changelog::ChangeLogConfig;
    ///
    /// let config = ChangeLogConfig::default();
    /// assert!(config.has_group("Added"));
    /// assert!(!config.has_group("Nonexistent"));
    /// ```
    pub fn has_group(&self, group_name: &str) -> bool {
        self.groups.values().any(|g| g.name() == group_name)
    }

    /// Publishes the `Security` group, which is published by default.
    ///
    /// Security changes are listed in the change log without the configuration
    /// asking for them. A configuration without a `Security` group gets the
    /// default one, holding the default types (`security`, `dependency`) that
    /// the configuration does not already map to another group. When every one
    /// of them is mapped elsewhere, the configuration's own mapping stands and
    /// no group is added. The group is found by its name, not by the key of its
    /// table in the configuration file.
    ///
    /// The command line calls this for every run, before it applies
    /// `--remove-groups`, so the user can still discard the group. A library
    /// user who builds a configuration directly must call it to get the same
    /// default.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use gen_changelog::ChangeLogConfig;
    ///
    /// let mut config = ChangeLogConfig::default();
    /// config.publish_security();
    /// assert!(config.has_group("Security"));
    /// ```
    pub fn publish_security(&mut self) -> &mut Self {
        if let Some(group) = self.groups.values_mut().find(|g| g.name() == "Security") {
            group.set_publish();
            self.headings.add_heading("Security");
            return self;
        }

        let mapped = self.groups_mapping();
        let types: Vec<&str> = SECURITY_TYPES
            .iter()
            .copied()
            .filter(|t| !mapped.contains_key(*t))
            .collect();
        if types.is_empty() {
            return self;
        }

        self.add_group(Group::new_with_name_types_and_publish_flag(
            "Security", &types, true,
        ))
    }

    /// Publishes the `Dependencies` group, which is published by default.
    ///
    /// A configuration file written before the group existed has none. It gets
    /// the default one, holding the `dependency` type unless the file maps that
    /// type to another group, when `dependency-scopes` asks for the group or
    /// the type is free for it. The scopes ask for it by default, so a file
    /// without the key gets the group, with no types when the file maps
    /// `dependency` elsewhere, and the commits with those scopes are listed
    /// there. Only a configuration with `dependency-scopes = []` whose
    /// `dependency` type is mapped elsewhere gets nothing, so its output does
    /// not change. The group is found by its name.
    ///
    /// The command line calls this for every run, before it applies
    /// `--remove-groups`, so the user can still discard the group.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use gen_changelog::ChangeLogConfig;
    ///
    /// let mut config = ChangeLogConfig::default();
    /// config.publish_dependencies();
    /// assert!(config.has_group("Dependencies"));
    /// ```
    pub fn publish_dependencies(&mut self) -> &mut Self {
        if let Some(group) = self
            .groups
            .values_mut()
            .find(|g| g.name() == "Dependencies")
        {
            group.set_publish();
            self.headings.add_heading("Dependencies");
            return self;
        }

        let mapped = self.groups_mapping();
        let types: Vec<&str> = DEPENDENCY_TYPES
            .iter()
            .copied()
            .filter(|t| !mapped.contains_key(*t))
            .collect();
        if types.is_empty() && self.dependency_scopes.is_empty() {
            return self;
        }

        self.add_group(Group::new_with_name_types_and_publish_flag(
            "Dependencies",
            &types,
            true,
        ))
    }

    /// Publishes the `Deprecated` and `Removed` groups, which are published by
    /// default.
    ///
    /// A `Deprecated:` or `Removed:` footer lists a commit under the group of
    /// that name, whatever its type. A configuration file written before the
    /// groups existed has neither, and gets the default ones, each holding the
    /// type of its name (`deprecated`, `removed`) unless the file maps that type
    /// to another group. The group is added even then, empty, so that the footer
    /// has a group to list the commit under. The groups are found by their
    /// names.
    ///
    /// The command line calls this for every run, before it applies
    /// `--remove-groups`, so the user can still discard a group.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use gen_changelog::ChangeLogConfig;
    ///
    /// let mut config = ChangeLogConfig::default();
    /// config.publish_lifecycle();
    /// assert!(config.has_group("Deprecated"));
    /// assert!(config.has_group("Removed"));
    /// ```
    pub fn publish_lifecycle(&mut self) -> &mut Self {
        for (name, type_name) in LIFECYCLE_GROUPS {
            if let Some(group) = self.groups.values_mut().find(|g| g.name() == name) {
                group.set_publish();
                self.headings.add_heading(name);
                continue;
            }

            let types: Vec<&str> = if self.groups_mapping().contains_key(type_name) {
                Vec::new()
            } else {
                vec![type_name]
            };
            self.add_group(Group::new_with_name_types_and_publish_flag(
                name, &types, true,
            ));
        }

        self
    }

    /// Removes multiple groups from the published groups list.
    ///
    /// Each group name is converted to title case before processing.
    ///
    /// # Arguments
    ///
    /// * `groups` - Slice of group names to remove from published list
    ///
    /// # Returns
    ///
    /// A mutable reference to self for method chaining
    ///
    /// # Examples
    ///
    /// ```rust
    /// use gen_changelog::ChangeLogConfig;
    ///
    /// let mut config = ChangeLogConfig::default();
    /// config.remove_commit_groups(&[
    ///     "chore".to_string(),
    ///     "ci".to_string(),
    /// ]);
    /// ```
    pub fn remove_commit_groups(&mut self, groups: &[String]) -> &mut Self {
        for g in groups {
            self.unpublish_group(&g.titlecase());
        }
        self
    }

    /// Sets a specific group not to be published in the changelog.
    ///
    /// This method updates the group's publish flag and removes the group from
    /// the headings list.
    ///
    /// # Arguments
    ///
    /// * `group_name` - Name of the group to unpublish
    ///
    /// # Returns
    ///
    /// A mutable reference to self for method chaining
    ///
    /// # Examples
    ///
    /// ```rust
    /// use gen_changelog::ChangeLogConfig;
    ///
    /// let mut config = ChangeLogConfig::default();
    /// config.unpublish_group("Added");
    /// ```
    pub fn unpublish_group(&mut self, group_name: &str) -> &mut Self {
        self.groups.unset_to_publish(group_name);
        self.headings.remove_heading(group_name);
        self
    }

    /// Adds a new group to the configuration.
    ///
    /// If the group is marked for publishing, its name is automatically added
    /// to the headings list.
    ///
    /// # Arguments
    ///
    /// * `group` - The group to add
    ///
    /// # Returns
    ///
    /// A mutable reference to self for method chaining
    pub fn add_group(&mut self, group: Group) -> &mut Self {
        if group.publish() {
            let name = group.name().to_string();
            self.headings.add_heading(&name);
        }

        self.groups.add_group(group);
        self
    }

    /// Returns a reference to the release pattern configuration.
    ///
    /// The release pattern determines which Git tags are considered release
    /// tags when generating the changelog.
    pub fn release_pattern(&self) -> &ReleasePattern {
        &self.release_pattern
    }

    /// Sets the release pattern used to identify Git tags as release tags.
    ///
    /// The default is [`ReleasePattern::Prefix`] with a `"v"` prefix (matching
    /// bare workspace tags such as `v1.0.0`). Selecting
    /// [`ReleasePattern::PackagePrefix`] restricts release boundaries to a
    /// single package's `<package>-v*` tags, which — combined with
    /// [`ChangeLogBuilder::with_package_name`](crate::ChangeLogBuilder) — lets a
    /// per-crate changelog ignore the workspace shadow `v*` tags.
    ///
    /// # Arguments
    ///
    /// * `pattern` - The release pattern to use
    ///
    /// # Returns
    ///
    /// A mutable reference to self for method chaining
    pub fn set_release_pattern(&mut self, pattern: ReleasePattern) -> &mut Self {
        self.release_pattern = pattern;
        self
    }

    /// Returns a reference to the display sections configuration.
    ///
    /// This determines how many changelog sections will be included in the
    /// generated output.
    pub(crate) fn display_sections(&self) -> &DisplaySections {
        &self.display_sections
    }

    /// Sets the number of changelog sections to display.
    ///
    /// # Arguments
    ///
    /// * `value` - Optional number of sections to display. If `None`, no change
    ///   is made.
    ///   - `Some(1)` sets to `DisplaySections::One`
    ///   - `Some(n)` where n > 1 sets to `DisplaySections::Custom(n)`
    ///
    /// # Returns
    ///
    /// A mutable reference to self for method chaining
    ///
    /// # Examples
    ///
    /// ```rust
    /// use gen_changelog::ChangeLogConfig;
    ///
    /// let mut config = ChangeLogConfig::default();
    ///
    /// // Show only the latest section
    /// config.set_display_sections(Some(1));
    ///
    /// // Show 5 most recent sections
    /// config.set_display_sections(Some(5));
    ///
    /// // No change
    /// config.set_display_sections(None);
    /// ```
    pub fn set_display_sections(&mut self, value: Option<u8>) -> &mut Self {
        if let Some(n) = value {
            match n {
                1 => self.display_sections = DisplaySections::One,
                _ => self.display_sections = DisplaySections::Custom(n),
            }
        }
        log::debug!("Display sections `{:#?}`", self.display_sections);
        self
    }

    /// Returns whether merge commits should be included in the changelog.
    ///
    /// Merge commits (commits with two or more parents) are excluded by default
    /// because they typically duplicate their constituent commits.
    pub fn include_merge_commits(&self) -> bool {
        self.include_merge_commits
    }

    /// Returns whether commits with an unrecognised type, and commits that are
    /// not conventional commits, are listed under `Miscellaneous`.
    ///
    /// They are left out by default.
    pub fn include_unrecognised_commits(&self) -> bool {
        self.include_unrecognised_commits
    }

    /// Sets whether commits with an unrecognised type, and commits that are not
    /// conventional commits, are listed under `Miscellaneous`.
    pub fn set_include_unrecognised_commits(&mut self, value: bool) -> &mut Self {
        self.include_unrecognised_commits = value;
        log::debug!(
            "Include unrecognised commits: `{}`",
            self.include_unrecognised_commits
        );
        self
    }

    /// What an entry shows of the `type(scope):` prefix of its commit.
    pub fn entry_prefix(&self) -> EntryPrefix {
        self.entry_prefix
    }

    /// Sets what an entry shows of the `type(scope):` prefix of its commit.
    /// Entries under `Breaking Changes` and `Miscellaneous` always keep the
    /// full subject.
    pub fn set_entry_prefix(&mut self, prefix: EntryPrefix) -> &mut Self {
        self.entry_prefix = prefix;
        self
    }

    /// The patterns that recognise a dependency update to collapse.
    pub fn dependency_collapse(&self) -> &[String] {
        &self.dependency_collapse
    }

    /// Replaces the patterns that recognise a dependency update. Each must be a
    /// regular expression with a group named `crate`; one named `version` is
    /// optional. An empty list turns the collapse off.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidCollapsePattern`] names a pattern that is not valid; the
    /// patterns are then left as they were.
    pub fn set_dependency_collapse<I, S>(&mut self, patterns: I) -> Result<&mut Self, Error>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let patterns: Vec<String> = patterns.into_iter().map(Into::into).collect();
        check_collapse_patterns(&patterns)?;
        self.dependency_collapse = patterns;

        Ok(self)
    }

    /// The commit scopes that mark a dependency update.
    pub fn dependency_scopes(&self) -> &[String] {
        &self.dependency_scopes
    }

    /// Replaces the commit scopes that mark a dependency update, `deps` and
    /// `deps-dev` by default. A commit with one of these scopes is listed under
    /// `Dependencies`, whatever its type. An empty list chooses no group.
    pub fn set_dependency_scopes<I, S>(&mut self, scopes: I) -> &mut Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.dependency_scopes = scopes.into_iter().map(Into::into).collect();

        self
    }

    /// The regular expressions that recognise an advisory id in a commit.
    pub fn advisory_templates(&self) -> &[String] {
        &self.advisory_templates
    }

    /// Replaces the regular expressions that recognise an advisory id in the
    /// subject or body of a commit.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidAdvisoryTemplate`] names a template that is not a valid
    /// regular expression; the templates are then left as they were.
    pub fn set_advisory_templates<I, S>(&mut self, templates: I) -> Result<&mut Self, Error>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let templates: Vec<String> = templates.into_iter().map(Into::into).collect();
        check_templates(&templates)?;
        self.advisory_templates = templates;

        Ok(self)
    }

    /// Sets whether merge commits should be included in the changelog.
    ///
    /// # Arguments
    ///
    /// * `value` - Whether to include merge commits
    ///
    /// # Returns
    ///
    /// A mutable reference to self for method chaining
    pub fn set_include_merge_commits(&mut self, value: bool) -> &mut Self {
        self.include_merge_commits = value;
        log::debug!("Include merge commits: `{}`", self.include_merge_commits);
        self
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use super::*;
    use crate::test_utils::get_test_logger;

    // Helper function to create a temporary test file
    fn create_temp_config_file(content: &str) -> (TempDir, PathBuf) {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let file_path = temp_dir.path().join("test-config.toml");
        fs::write(&file_path, content).expect("Failed to write temp file");
        (temp_dir, file_path)
    }

    #[test]
    fn test_display_sections_default() {
        let sections = DisplaySections::default();
        assert!(matches!(sections, DisplaySections::All));
    }

    #[test]
    fn test_display_sections_serialization() {
        // Test All variant
        // let all_sections = DisplaySections::All;
        // let serialized = toml::to_string(&all_sections).unwrap();
        // let deserialized: DisplaySections = toml::from_str(&serialized).unwrap();
        // assert!(matches!(deserialized, DisplaySections::All));

        // Test One variant
        let one_section = DisplaySections::One;
        let serialized = toml::to_string(&one_section).unwrap();
        let deserialized: DisplaySections = toml::from_str(&serialized).unwrap();
        assert!(matches!(deserialized, DisplaySections::One));

        // Test Custom variant
        let custom_sections = DisplaySections::Custom(5);
        let serialized = toml::to_string(&custom_sections).unwrap();
        let deserialized: DisplaySections = toml::from_str(&serialized).unwrap();
        if let DisplaySections::Custom(n) = deserialized {
            assert_eq!(n, 5);
        } else {
            panic!("Expected Custom variant");
        }
    }

    #[test]
    fn test_release_pattern_serialization() {
        // Test Prefix variant
        let prefix_pattern = ReleasePattern::Prefix("v".to_string());
        let serialized = toml::to_string(&prefix_pattern).unwrap();
        let deserialized: ReleasePattern = toml::from_str(&serialized).unwrap();
        if let ReleasePattern::Prefix(prefix) = deserialized {
            assert_eq!(prefix, "v");
        } else {
            panic!("Expected Prefix variant");
        }

        // Test PackagePrefix variant
        let package_pattern = ReleasePattern::PackagePrefix("pkg-v".to_string());
        let serialized = toml::to_string(&package_pattern).unwrap();
        let deserialized: ReleasePattern = toml::from_str(&serialized).unwrap();
        if let ReleasePattern::PackagePrefix(prefix) = deserialized {
            assert_eq!(prefix, "pkg-v");
        } else {
            panic!("Expected PackagePrefix variant");
        }
    }

    #[test]
    fn test_change_log_config_default() {
        let config = ChangeLogConfig::default();

        // Check that default groups are created
        assert!(!config.groups.is_empty());

        // Check that default headings are set
        assert!(!config.headings.is_empty());
        assert!(config.headings.values().any(|h| h == "Added"));
        assert!(config.headings.values().any(|h| h == "Fixed"));
        assert!(config.headings.values().any(|h| h == "Changed"));
        assert!(config.headings.values().any(|h| h == "Security"));

        // Check display sections default
        assert!(matches!(config.display_sections, DisplaySections::All));

        // Check release pattern default
        if let ReleasePattern::Prefix(prefix) = &config.release_pattern {
            assert_eq!(prefix, "v");
        } else {
            panic!("Expected Prefix variant with 'v'");
        }
    }

    #[test]
    fn test_from_file_or_default_no_file() {
        get_test_logger();
        // Run in an empty temp CWD so no default config file is present, rather
        // than renaming the crate's default config in place.
        crate::test_utils::with_isolated_cwd(|_| {
            // When no config file exists, should return default config
            let result = ChangeLogConfig::from_file_or_default();
            assert!(result.is_ok());

            let config = result.unwrap();
            log::debug!("{config:#?}");
            assert!(matches!(config.display_sections, DisplaySections::All));
        });
    }

    #[test]
    fn test_from_file_or_default_with_file() {
        get_test_logger();
        let toml_content = r#"
[display-sections]
variant = "one"

[groups.TestGroup]
name = "TestGroup"
publish = true
cc-types = ["test"]

[headings]
"TestGroup" = 10
"#;

        // Create the default config file inside an isolated temp CWD so
        // `from_file_or_default` reads it there instead of the crate directory.
        crate::test_utils::with_isolated_cwd(|temp_path| {
            let default_config_path = temp_path.join(DEFAULT_CONFIG_FILE);
            fs::write(&default_config_path, toml_content).expect("Failed to write default config");

            let result = ChangeLogConfig::from_file_or_default();
            log::debug!("{result:?}");

            assert!(result.is_ok());
            let config = result.unwrap();
            assert!(matches!(config.display_sections, DisplaySections::One));
        });
    }

    #[test]
    fn test_from_file_success() {
        let toml_content = r#"
[display-sections]
variant = "custom"
data = 3

[groups.Custom]
name = "Custom"
publish = false
cc-types = ["custom"]

[headings]
"Custom" = 15
"#;

        get_test_logger();
        let (_temp_dir, file_path) = create_temp_config_file(toml_content);

        let result = ChangeLogConfig::from_file(file_path);
        log::debug!("{result:?}");
        assert!(result.is_ok());

        let config = result.unwrap();
        if let DisplaySections::Custom(n) = config.display_sections {
            assert_eq!(n, 3);
        } else {
            panic!("Expected Custom display sections");
        }
    }

    #[test]
    fn test_from_file_invalid_toml() {
        let invalid_toml = "invalid toml content [";
        let (_temp_dir, file_path) = create_temp_config_file(invalid_toml);

        let result = ChangeLogConfig::from_file(file_path);
        assert!(result.is_err());
    }

    #[test]
    fn test_from_file_nonexistent() {
        let result = ChangeLogConfig::from_file("nonexistent-file.toml");
        assert!(result.is_err());
    }

    #[test]
    fn test_headings_getter() {
        let config = ChangeLogConfig::default();
        let headings = config.headings();

        assert!(!headings.is_empty());
        assert!(headings.values().any(|h| h == "Added"));
    }

    #[test]
    fn test_groups_mapping() {
        let config = ChangeLogConfig::default();
        let mapping = config.groups_mapping();

        assert!(!mapping.is_empty());
        // Check some expected mappings from DEFAULT_GROUPS
        assert!(mapping.contains_key("feat"));
        assert!(mapping.contains_key("fix"));
        assert!(mapping.contains_key("refactor"));
    }

    #[test]
    fn test_save_to_file() {
        let config = ChangeLogConfig::default();
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let file_path = temp_dir.path().join("output-config.toml");

        let result = config.save(Some(file_path.to_str().unwrap()));
        assert!(result.is_ok());

        // Verify file was created and contains expected content
        assert!(file_path.exists());
        let content = fs::read_to_string(&file_path).expect("Failed to read saved file");

        // Check that comments are included
        assert!(content.contains("# Group tables define the third-level headings"));
        assert!(content.contains("# Defines the display order of groups"));
    }

    #[test]
    fn test_save_to_stdout() {
        let config = ChangeLogConfig::default();

        // This test just ensures the method doesn't panic when saving to stdout
        // In a real scenario, you might want to capture stdout to verify output
        let result = config.save(None);
        assert!(result.is_ok());
    }

    #[test]
    fn test_add_commit_groups() {
        let mut config = ChangeLogConfig::default();
        let initial_heading_count = config.headings.len();

        let groups_to_add = vec!["testing".to_string(), "build".to_string()];
        config.add_commit_groups(&groups_to_add);

        // Should have added groups (though they might already exist)
        // The exact count depends on whether these groups were already published
        assert!(config.headings.len() >= initial_heading_count);
    }

    #[test]
    fn test_publish_group() {
        let mut config = ChangeLogConfig::default();
        let initial_heading_count = config.headings.len();

        // Add a group that's likely not already published
        config.publish_group("CustomGroup");

        // Should have one more heading
        assert!(config.headings.len() >= initial_heading_count);
        assert!(config.headings.values().any(|h| h == "CustomGroup"));
    }

    #[test]
    fn test_remove_commit_groups() {
        let mut config = ChangeLogConfig::default();

        // First add some groups
        config.add_commit_groups(&["Testing".to_string(), "Build".to_string()]);
        let after_add_count = config.headings.len();

        // Then remove them
        config.remove_commit_groups(&["testing".to_string(), "build".to_string()]);

        // Should have fewer headings (unless they weren't added initially)
        assert!(config.headings.len() <= after_add_count);
    }

    #[test]
    fn test_unpublish_group() {
        let mut config = ChangeLogConfig::default();

        // Unpublish a group that should be there by default
        let initial_count = config.headings.len();
        config.unpublish_group("Added");

        // Should have one fewer heading
        assert!(config.headings.len() < initial_count);
        assert!(!config.headings.values().any(|h| h == "Added"));
    }

    #[test]
    fn test_add_group_published() {
        let mut config = ChangeLogConfig::default();
        let initial_count = config.headings.len();

        // Create a mock group (you'll need to adjust this based on your Group
        // implementation) This is a placeholder - adjust according to your
        // actual Group struct
        let mock_group = Group::new_with_name_types_and_publish_flag(
            "MockGroup",
            &["mock"],
            true, // published
        );

        config.add_group(mock_group);

        // Should have added the heading since the group is published
        assert!(config.headings.len() > initial_count);
        assert!(config.headings.values().any(|h| h == "MockGroup"));
    }

    #[test]
    fn test_add_group_unpublished() {
        let mut config = ChangeLogConfig::default();
        let initial_count = config.headings.len();

        // Create a mock unpublished group
        let mock_group = Group::new_with_name_types_and_publish_flag(
            "UnpublishedGroup",
            &["unpub"],
            false, // not published
        );

        config.add_group(mock_group);

        // Should not have added the heading since the group is not published
        assert_eq!(config.headings.len(), initial_count);
        assert!(!config.headings.values().any(|h| h == "UnpublishedGroup"));
    }

    #[test]
    fn test_release_pattern_getter() {
        let config = ChangeLogConfig::default();
        let pattern = config.release_pattern();

        if let ReleasePattern::Prefix(prefix) = pattern {
            assert_eq!(prefix, "v");
        } else {
            panic!("Expected Prefix variant");
        }
    }

    #[test]
    fn test_display_sections_getter() {
        let config = ChangeLogConfig::default();
        let sections = config.display_sections();

        assert!(matches!(sections, DisplaySections::All));
    }

    #[test]
    fn test_set_display_sections_one() {
        let mut config = ChangeLogConfig::default();

        config.set_display_sections(Some(1));

        assert!(matches!(config.display_sections, DisplaySections::One));
    }

    #[test]
    fn test_set_display_sections_custom() {
        let mut config = ChangeLogConfig::default();

        config.set_display_sections(Some(5));

        if let DisplaySections::Custom(n) = config.display_sections {
            assert_eq!(n, 5);
        } else {
            panic!("Expected Custom variant");
        }
    }

    #[test]
    fn test_set_display_sections_none() {
        let mut config = ChangeLogConfig::default();

        config.set_display_sections(None);

        // Should remain unchanged
        assert!(matches!(config.display_sections, DisplaySections::All));
    }

    #[test]
    fn test_method_chaining() {
        let mut config = ChangeLogConfig::default();

        // Test that methods return &mut Self for chaining
        config
            .add_commit_groups(&["Testing".to_string()])
            .publish_group("Build")
            .set_display_sections(Some(3))
            .unpublish_group("Added");

        // Verify the chained operations worked
        if let DisplaySections::Custom(n) = config.display_sections {
            assert_eq!(n, 3);
        } else {
            panic!("Expected Custom variant");
        }

        assert!(!config.headings.values().any(|h| h == "Added"));
    }

    #[test]
    fn test_config_serialization_roundtrip() {
        let original_config = ChangeLogConfig::default();

        // Serialize to TOML
        let toml_string = toml::to_string(&original_config).expect("Failed to serialize");

        // Deserialize back
        let deserialized_config: ChangeLogConfig =
            toml::from_str(&toml_string).expect("Failed to deserialize");

        // Compare key properties (you might need to implement PartialEq or compare
        // manually)
        assert_eq!(
            original_config.headings.len(),
            deserialized_config.headings.len()
        );
        assert!(matches!(
            deserialized_config.display_sections,
            DisplaySections::All
        ));
    }

    #[test]
    fn the_default_advisory_templates_recognise_the_common_ids() {
        let config = ChangeLogConfig::default();
        let set = lazy_regex::regex::RegexSet::new(config.advisory_templates()).unwrap();

        for id in [
            "fix: bump x (RUSTSEC-2026-0204)",
            "fix: close CVE-2026-12345",
            "fix: close CVE-2026-1234",
            "fix: GHSA-abcd-1234-wxyz",
            "fix: GHSA-ABCD-1234-WXYZ",
            "fix: patch cve-2026-12345",
            "fix: close rustsec-2026-0204",
        ] {
            assert!(set.is_match(id), "{id}");
        }
        for text in [
            "fix: bump x",
            "fix: RUSTSEC-26-1",
            "fix: XRUSTSEC-2026-0204",
            "fix: CVE-2026-123",
            "fix: GHSA-abcd-1234",
        ] {
            assert!(!set.is_match(text), "{text}");
        }
    }

    #[test]
    fn the_templates_of_a_file_replace_the_defaults() {
        let (_dir, path) = create_temp_config_file("advisory-templates = ['OSV-\\d+']\n");

        let config = ChangeLogConfig::from_file(path).unwrap();

        assert_eq!(config.advisory_templates(), ["OSV-\\d+"]);
    }

    #[test]
    fn an_empty_list_of_templates_is_kept() {
        let (_dir, path) = create_temp_config_file("advisory-templates = []\n");

        let config = ChangeLogConfig::from_file(path).unwrap();

        assert!(config.advisory_templates().is_empty());
    }

    #[test]
    fn a_file_without_templates_has_the_defaults() {
        let (_dir, path) = create_temp_config_file("include-merge-commits = true\n");

        let config = ChangeLogConfig::from_file(path).unwrap();

        assert_eq!(config.advisory_templates().len(), 3);
    }

    #[test]
    fn a_template_that_is_not_a_regular_expression_is_an_error() {
        let (_dir, path) = create_temp_config_file("advisory-templates = ['RUSTSEC-(']\n");

        let error = ChangeLogConfig::from_file(path).unwrap_err();

        assert!(matches!(error, Error::InvalidAdvisoryTemplate(ref t, _) if t == "RUSTSEC-("));
        assert!(error.to_string().contains("RUSTSEC-("), "{error}");
    }

    #[test]
    fn the_templates_are_set_and_a_bad_one_changes_nothing() {
        let mut config = ChangeLogConfig::default();

        config.set_advisory_templates(["A-\\d+", "B-\\d+"]).unwrap();
        assert_eq!(config.advisory_templates(), ["A-\\d+", "B-\\d+"]);

        let error = config.set_advisory_templates(["C-\\d+", "("]).unwrap_err();
        assert!(matches!(error, Error::InvalidAdvisoryTemplate(ref t, _) if t == "("));
        assert_eq!(config.advisory_templates(), ["A-\\d+", "B-\\d+"]);
    }

    #[test]
    fn the_templates_survive_a_round_trip_through_a_file() {
        let mut config = ChangeLogConfig::default();
        config.set_advisory_templates(["OSV-\\d+"]).unwrap();

        let text = toml::to_string(&config).unwrap();

        assert!(text.contains("advisory-templates"), "{text}");
        let back: ChangeLogConfig = toml::from_str(&text).unwrap();
        assert_eq!(back.advisory_templates(), ["OSV-\\d+"]);
    }

    #[test]
    fn test_default_groups_configuration() {
        let config = ChangeLogConfig::default();
        let mapping = config.groups_mapping();

        // Verify some key mappings from DEFAULT_GROUPS
        assert_eq!(mapping.get("feat"), Some(&"Added".to_string()));
        assert_eq!(mapping.get("fix"), Some(&"Fixed".to_string()));
        assert_eq!(mapping.get("refactor"), Some(&"Changed".to_string()));
        assert_eq!(mapping.get("security"), Some(&"Security".to_string()));
        assert_eq!(mapping.get("build"), Some(&"Build".to_string()));
        assert_eq!(mapping.get("doc"), Some(&"Documentation".to_string()));
        assert_eq!(mapping.get("docs"), Some(&"Documentation".to_string()));
        assert_eq!(mapping.get("chore"), Some(&"Chore".to_string()));
        assert_eq!(
            mapping.get("ci"),
            Some(&"Continuous Integration".to_string())
        );
        assert_eq!(mapping.get("test"), Some(&"Testing".to_string()));
    }

    #[test]
    fn test_include_merge_commits_default() {
        let config = ChangeLogConfig::default();
        assert!(!config.include_merge_commits());
    }

    #[test]
    fn test_set_include_merge_commits() {
        let mut config = ChangeLogConfig::default();
        config.set_include_merge_commits(true);
        assert!(config.include_merge_commits());

        config.set_include_merge_commits(false);
        assert!(!config.include_merge_commits());
    }

    #[test]
    fn test_include_merge_commits_serialization_roundtrip() {
        // Default (false)
        let config = ChangeLogConfig::default();
        let toml_string = toml::to_string(&config).expect("Failed to serialize");
        let deserialized: ChangeLogConfig =
            toml::from_str(&toml_string).expect("Failed to deserialize");
        assert!(!deserialized.include_merge_commits());

        // Set to true
        let mut config = ChangeLogConfig::default();
        config.set_include_merge_commits(true);
        let toml_string = toml::to_string(&config).expect("Failed to serialize");
        let deserialized: ChangeLogConfig =
            toml::from_str(&toml_string).expect("Failed to deserialize");
        assert!(deserialized.include_merge_commits());
    }

    #[test]
    fn test_include_unrecognised_commits() {
        let mut config = ChangeLogConfig::default();
        assert!(!config.include_unrecognised_commits());

        config.set_include_unrecognised_commits(true);
        let toml_string = toml::to_string(&config).expect("Failed to serialize");
        assert!(toml_string.contains("include-unrecognised-commits = true"));
        let deserialized: ChangeLogConfig =
            toml::from_str(&toml_string).expect("Failed to deserialize");
        assert!(deserialized.include_unrecognised_commits());

        // A file written before the option existed leaves it off.
        let old = toml::to_string(&ChangeLogConfig::default())
            .unwrap()
            .replace("include-unrecognised-commits = false\n", "");
        let config: ChangeLogConfig = toml::from_str(&old).expect("Failed to deserialize");
        assert!(!config.include_unrecognised_commits());
    }

    #[test]
    fn test_include_merge_commits_missing_from_toml() {
        // Existing config files without include-merge-commits should default to false
        let toml_content = r#"
[groups.Added]
name = "Added"
publish = true
cc-types = ["feat"]

[headings]
"Added" = 10
"#;

        let config: ChangeLogConfig = toml::from_str(toml_content).expect("Failed to deserialize");
        assert!(!config.include_merge_commits());
    }

    /// Every type named by the Conventional Commits specification (the Angular
    /// convention it points to), `@commitlint/config-conventional`, and Keep a
    /// Changelog's change types has a default group.
    #[test]
    fn test_default_groups_cover_the_standard_types() {
        let mapping = ChangeLogConfig::default().groups_mapping();
        for kind in [
            "feat",
            "fix",
            "build",
            "chore",
            "ci",
            "docs",
            "style",
            "refactor",
            "perf",
            "test",
            "revert",
            "deprecated",
            "removed",
            "security",
        ] {
            assert!(mapping.contains_key(kind), "no default group for `{kind}`");
        }
        assert_eq!(Some(&"Performance".to_string()), mapping.get("perf"));
        assert_eq!(Some(&"Style".to_string()), mapping.get("style"));
        assert_eq!(Some(&"Reverted".to_string()), mapping.get("revert"));
    }

    #[test]
    fn test_groups_mapping_keys_are_lowercase() {
        let toml_content = r#"
[groups.Speed]
name = "Speed"
publish = true
cc-types = ["Perf", "WIP"]

[headings]
"Speed" = 10
"#;

        let config: ChangeLogConfig = toml::from_str(toml_content).expect("Failed to deserialize");
        let mapping = config.groups_mapping();
        assert_eq!(Some(&"Speed".to_string()), mapping.get("perf"));
        assert_eq!(Some(&"Speed".to_string()), mapping.get("wip"));
        assert!(!mapping.contains_key("Perf"));
    }

    #[test]
    fn test_invalid_toml_fields() {
        // Test that unknown fields are rejected due to serde(deny_unknown_fields)
        let invalid_toml = r#"
display-sections = "all"
unknown-field = "should-fail"

[groups.Added]
name = "Added"
publish = true
cc-types = ["feat"]
"#;

        let result: Result<ChangeLogConfig, _> = toml::from_str(invalid_toml);
        assert!(result.is_err());
    }

    #[test]
    fn test_kebab_case_serialization() {
        // Test that fields use kebab-case in serialization
        let config = ChangeLogConfig::default();
        let toml_string = toml::to_string(&config).expect("Failed to serialize");

        // Should use kebab-case, not snake_case
        assert!(toml_string.contains("display-sections"));
        assert!(!toml_string.contains("display_sections"));
    }

    #[test]
    fn test_groups_mapping_consistency() {
        let config = ChangeLogConfig::default();
        let mapping = config.groups_mapping();

        // Each commit type should map to exactly one group
        let mut seen_types = std::collections::HashSet::new();
        for commit_type in mapping.keys() {
            assert!(
                !seen_types.contains(commit_type),
                "Commit type '{commit_type}' appears in multiple groups"
            );
            seen_types.insert(commit_type.clone());
        }

        // Should have mappings for all default commit types
        assert!(!mapping.is_empty());
    }

    #[test]
    fn test_headings_ordering() {
        let config = ChangeLogConfig::default();
        let headings = config.headings();

        // BTreeMap should maintain order by keys
        let mut previous_key = 0u8;
        for key in headings.keys() {
            assert!(
                *key >= previous_key,
                "Headings should be ordered by priority"
            );
            previous_key = *key;
        }
    }

    // Integration test that combines multiple operations
    #[test]
    fn test_full_workflow() {
        let mut config = ChangeLogConfig::default();

        // Add some custom groups
        config.add_commit_groups(&["Performance".to_string(), "Refactoring".to_string()]);

        // Remove a default group
        config.unpublish_group("Security");

        // Set display sections
        config.set_display_sections(Some(2));

        // Verify final state
        assert!(!config.headings.values().any(|h| h == "Security"));

        if let DisplaySections::Custom(n) = config.display_sections {
            assert_eq!(n, 2);
        } else {
            panic!("Expected Custom display sections");
        }

        // Save and reload to test persistence
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let file_path = temp_dir.path().join("workflow-test.toml");

        config
            .save(Some(file_path.to_str().unwrap()))
            .expect("Failed to save");
        let reloaded_config = ChangeLogConfig::from_file(&file_path).expect("Failed to load");

        // Verify the reloaded config matches
        assert!(!reloaded_config.headings.values().any(|h| h == "Security"));
        if let DisplaySections::Custom(n) = reloaded_config.display_sections {
            assert_eq!(n, 2);
        } else {
            panic!("Expected Custom display sections in reloaded config");
        }
    }

    #[derive(Deserialize)]
    struct Setting {
        #[serde(rename = "display-sections")]
        value: DisplaySections,
    }

    fn setting(toml_text: &str) -> Result<DisplaySections, toml::de::Error> {
        toml::from_str::<Setting>(toml_text).map(|s| s.value)
    }

    #[test]
    fn display_sections_accepts_the_simple_forms() {
        assert!(matches!(
            setting(r#"display-sections = "all""#),
            Ok(DisplaySections::All)
        ));
        assert!(matches!(
            setting(r#"display-sections = "All""#),
            Ok(DisplaySections::All)
        ));
        assert!(matches!(
            setting(r#"display-sections = "one""#),
            Ok(DisplaySections::One)
        ));
        assert!(matches!(
            setting("display-sections = 1"),
            Ok(DisplaySections::One)
        ));
        assert!(matches!(
            setting("display-sections = 5"),
            Ok(DisplaySections::Custom(5))
        ));
    }

    #[test]
    fn display_sections_still_accepts_the_table_the_tool_writes() {
        assert!(matches!(
            setting("[display-sections]\nvariant = \"all\""),
            Ok(DisplaySections::All)
        ));
        assert!(matches!(
            setting("[display-sections]\nvariant = \"one\""),
            Ok(DisplaySections::One)
        ));
        assert!(matches!(
            setting("[display-sections]\nvariant = \"custom\"\ndata = 3"),
            Ok(DisplaySections::Custom(3))
        ));
    }

    #[test]
    fn display_sections_rejects_other_values_and_says_what_is_accepted() {
        for bad in [
            r#"display-sections = "most""#,
            "display-sections = 0",
            "display-sections = 256",
            "display-sections = -1",
            "display-sections = true",
        ] {
            let message = setting(bad).expect_err(bad).to_string();
            assert!(
                message.contains("\"all\"") && message.contains("\"one\""),
                "`{bad}` gave an error that does not say what is accepted: {message}"
            );
        }
    }

    /// A configuration that has no `Security` group, with `feat` mapped to Added.
    fn without_security() -> ChangeLogConfig {
        let mut config = ChangeLogConfig::default();
        config.groups.remove("Security");
        config.headings.retain(|_, h| h != "Security");
        config
    }

    #[test]
    fn publish_security_publishes_the_group_the_configuration_has() {
        let mut config = ChangeLogConfig::default();
        config.unpublish_group("Security");

        config.publish_security();

        assert!(config.headings.values().any(|h| h == "Security"));
    }

    #[test]
    fn publish_security_adds_the_default_group_when_it_is_missing() {
        let mut config = without_security();
        assert!(!config.has_group("Security"));

        config.publish_security();

        assert!(config.has_group("Security"));
        assert!(config.headings.values().any(|h| h == "Security"));
        let mapping = config.groups_mapping();
        assert_eq!(mapping.get("security"), Some(&"Security".to_string()));
        assert_eq!(mapping.get("dependency"), Some(&"Dependencies".to_string()));
    }

    /// A type in two groups goes to the group whose name sorts last, whatever
    /// the order the groups were read in, so a run does not depend on a hash
    /// seed.
    #[test]
    fn a_type_in_two_groups_goes_to_the_same_group_every_time() {
        for _ in 0..64 {
            let mut config = ChangeLogConfig::default();
            config.add_group(Group::new_with_name_types_and_publish_flag(
                "Changed",
                &["refactor", "chore"],
                true,
            ));

            let mapping = config.groups_mapping();

            assert_eq!(mapping.get("chore"), Some(&"Chore".to_string()));
            assert_eq!(mapping.get("refactor"), Some(&"Changed".to_string()));
        }
    }

    #[test]
    fn a_type_in_one_group_is_not_reported_as_a_duplicate() {
        assert!(ChangeLogConfig::default().duplicate_types().is_empty());
    }

    #[test]
    fn a_type_in_two_groups_is_reported_with_both_groups() {
        let mut config = ChangeLogConfig::default();
        config.add_group(Group::new_with_name_types_and_publish_flag(
            "Changed",
            &["refactor", "chore"],
            true,
        ));

        assert_eq!(
            vec![(
                "chore".to_string(),
                vec!["Changed".to_string(), "Chore".to_string()]
            )],
            config.duplicate_types()
        );
    }

    #[test]
    fn publish_security_keeps_types_the_configuration_maps_elsewhere() {
        let mut config = without_security();
        config.add_group(Group::new_with_name_types_and_publish_flag(
            "Dependencies",
            &["dependency"],
            true,
        ));

        config.publish_security();

        let mapping = config.groups_mapping();
        assert_eq!(mapping.get("dependency"), Some(&"Dependencies".to_string()));
        assert_eq!(mapping.get("security"), Some(&"Security".to_string()));
    }

    #[test]
    fn publish_security_adds_nothing_when_every_security_type_is_mapped_elsewhere() {
        let mut config = without_security();
        config.add_group(Group::new_with_name_types_and_publish_flag(
            "Hardening",
            &["security", "dependency"],
            true,
        ));

        config.publish_security();

        assert!(!config.has_group("Security"));
    }

    #[test]
    fn publish_security_finds_the_group_by_its_name_not_its_table_key() {
        let mut config = without_security();
        config.groups.insert(
            "security".to_string(),
            Group::new_with_name_types_and_publish_flag(
                "Security",
                &["security", "dependency"],
                false,
            ),
        );
        assert!(config.has_group("Security"));

        config.publish_security();

        assert!(config.groups["security"].publish());
        assert!(config.headings.values().any(|h| h == "Security"));
    }

    fn without_dependencies() -> ChangeLogConfig {
        let mut config = ChangeLogConfig::default();
        config.groups.retain(|_, g| g.name() != "Dependencies");
        config.headings.remove_heading("Dependencies");
        config
    }

    #[test]
    fn the_dependency_type_is_in_the_dependencies_group_not_security() {
        let config = ChangeLogConfig::default();
        let mapping = config.groups_mapping();

        assert_eq!(mapping.get("dependency"), Some(&"Dependencies".to_string()));
        assert_eq!(mapping.get("security"), Some(&"Security".to_string()));
        assert!(config.has_group("Dependencies"));
        assert!(config.headings.contains("Dependencies"));
    }

    #[test]
    fn the_default_scopes_are_deps_and_deps_dev() {
        assert_eq!(
            ChangeLogConfig::default().dependency_scopes(),
            ["deps", "deps-dev"]
        );
    }

    #[test]
    fn the_scopes_are_set_and_survive_a_round_trip_through_a_file() {
        let mut config = ChangeLogConfig::default();
        config.set_dependency_scopes(["deps", "deps-dev"]);
        assert_eq!(config.dependency_scopes(), ["deps", "deps-dev"]);

        let (_dir, file) = create_temp_config_file(&toml::to_string(&config).unwrap());
        let back = ChangeLogConfig::from_file(&file).unwrap();

        assert_eq!(back.dependency_scopes(), ["deps", "deps-dev"]);
    }

    #[test]
    fn a_file_without_the_key_has_the_default_scopes() {
        let (_dir, file) = create_temp_config_file("include-merge-commits = false\n");

        let config = ChangeLogConfig::from_file(&file).unwrap();

        assert_eq!(config.dependency_scopes(), ["deps", "deps-dev"]);
    }

    #[test]
    fn an_empty_list_of_scopes_in_a_file_turns_the_rule_off() {
        let (_dir, file) = create_temp_config_file("dependency-scopes = []\n");

        let config = ChangeLogConfig::from_file(&file).unwrap();

        assert!(config.dependency_scopes().is_empty());
    }

    #[test]
    fn publish_dependencies_publishes_the_group_the_configuration_has() {
        let mut config = ChangeLogConfig::default();
        config.remove_commit_groups(&["dependencies".to_string()]);
        assert!(!config.headings.contains("Dependencies"));

        config.publish_dependencies();

        assert!(config.headings.contains("Dependencies"));
    }

    #[test]
    fn publish_dependencies_adds_the_default_group_when_it_is_missing() {
        let mut config = without_dependencies();

        config.publish_dependencies();

        assert!(config.has_group("Dependencies"));
        assert!(config.headings.contains("Dependencies"));
        assert_eq!(
            config.groups_mapping().get("dependency"),
            Some(&"Dependencies".to_string())
        );
    }

    /// A configuration file that keeps the `dependency` type under `Security`
    /// keeps it there; the scope rule still gets its group.
    #[test]
    fn publish_dependencies_keeps_the_dependency_type_where_the_file_put_it() {
        let mut config = without_dependencies();
        config.add_group(Group::new_with_name_types_and_publish_flag(
            "Security",
            &["security", "dependency"],
            true,
        ));
        config.set_dependency_scopes(["deps"]);

        config.publish_dependencies();

        assert!(config.has_group("Dependencies"));
        assert!(config.headings.contains("Dependencies"));
        assert_eq!(
            config.groups_mapping().get("dependency"),
            Some(&"Security".to_string())
        );
    }

    #[test]
    fn publish_dependencies_adds_no_empty_group_when_no_scope_is_set() {
        let mut config = without_dependencies();
        config.set_dependency_scopes(Vec::<String>::new());
        config.add_group(Group::new_with_name_types_and_publish_flag(
            "Security",
            &["security", "dependency"],
            true,
        ));

        config.publish_dependencies();

        assert!(!config.has_group("Dependencies"));
    }

    #[test]
    fn publish_security_in_a_file_without_security_adds_only_the_security_type() {
        let mut config = ChangeLogConfig::default();
        config.groups.retain(|_, g| g.name() != "Security");

        config.publish_security();

        assert_eq!(
            config.groups_mapping().get("security"),
            Some(&"Security".to_string())
        );
        assert_eq!(
            config.groups_mapping().get("dependency"),
            Some(&"Dependencies".to_string())
        );
    }

    fn collapse_matches(pattern: &str, title: &str) -> Option<(String, Option<String>)> {
        let re = lazy_regex::regex::Regex::new(pattern).unwrap();
        let caps = re.captures(title)?;
        Some((
            caps.name("crate")?.as_str().to_string(),
            caps.name("version").map(|v| v.as_str().to_string()),
        ))
    }

    #[test]
    fn the_default_collapse_patterns_recognise_the_common_updates() {
        let config = ChangeLogConfig::default();
        let found = |title: &str| {
            config
                .dependency_collapse()
                .iter()
                .find_map(|p| collapse_matches(p, title))
        };

        let clap = Some(("clap".to_string(), Some("4.6.7".to_string())));
        assert_eq!(found("fix(deps): update rust crate clap to 4.6.7"), clap);
        assert_eq!(found("chore(deps): Update rust crate clap to v4.6.7"), clap);
        assert_eq!(found("build(deps): bump clap from 4.6.6 to 4.6.7"), clap);
        assert_eq!(
            found("fix(deps): update dependency lodash to v4"),
            Some(("lodash".to_string(), Some("4".to_string())))
        );
        assert_eq!(
            found("fix(deps): lock file maintenance"),
            Some(("lock file maintenance".to_string(), None))
        );
        assert_eq!(found("⬆️ fix(deps): update rust crate clap to 4.6.7"), clap);
        assert_eq!(
            found(":arrow_up: fix(deps): update rust crate clap to 4.6.7"),
            clap
        );
        assert_eq!(
            found("fix(deps): update rust crate clap to v4.6.7 (#123)"),
            clap
        );
        assert_eq!(
            found("fix(deps): update rust crate clap to 4.6.7 - autoclosed"),
            clap
        );
        assert_eq!(
            found("build(deps): bump clap from 4.6.6 to 4.6.7 in /crates/x"),
            clap
        );
        assert_eq!(
            found("build(deps): bump clap from 4.6.6 to 4.6.7 in /crates/x (#9)"),
            clap
        );
        assert_eq!(
            found("🔒 chore(deps): lock file maintenance (#9)"),
            Some(("lock file maintenance".to_string(), None))
        );
        assert_eq!(found("fix: update the parser"), None);
        assert_eq!(found("feat(deps): add a thing"), None);
    }

    #[test]
    fn a_file_without_collapse_patterns_has_the_defaults() {
        let (_dir, file) = create_temp_config_file("include-merge-commits = false\n");

        let config = ChangeLogConfig::from_file(&file).unwrap();

        assert_eq!(config.dependency_collapse().len(), 3);
    }

    #[test]
    fn the_collapse_patterns_of_a_file_replace_the_defaults() {
        let (_dir, file) = create_temp_config_file(
            "dependency-collapse = ['^bump (?P<crate>\\S+) (?P<version>\\S+)$']\n",
        );

        let config = ChangeLogConfig::from_file(&file).unwrap();

        assert_eq!(config.dependency_collapse().len(), 1);
    }

    #[test]
    fn an_empty_list_of_collapse_patterns_is_kept() {
        let (_dir, file) = create_temp_config_file("dependency-collapse = []\n");

        let config = ChangeLogConfig::from_file(&file).unwrap();

        assert!(config.dependency_collapse().is_empty());
    }

    #[test]
    fn a_collapse_pattern_that_is_not_valid_is_an_error() {
        for bad in ["(", r"^update (\S+) to (\S+)$", r"^update (?P<name>\S+)$"] {
            let (_dir, file) =
                create_temp_config_file(&format!("dependency-collapse = ['{bad}']\n"));

            let error = ChangeLogConfig::from_file(&file).unwrap_err();

            assert!(
                matches!(&error, Error::InvalidCollapsePattern(p, _) if p == bad),
                "{bad}: {error}"
            );
        }
    }

    #[test]
    fn the_collapse_patterns_are_set_and_a_bad_one_changes_nothing() {
        let mut config = ChangeLogConfig::default();
        config
            .set_dependency_collapse([r"^bump (?P<crate>\S+)$"])
            .unwrap();
        assert_eq!(config.dependency_collapse(), [r"^bump (?P<crate>\S+)$"]);

        let error = config
            .set_dependency_collapse([r"^ok (?P<crate>\S+)$", "("])
            .unwrap_err();

        assert!(matches!(error, Error::InvalidCollapsePattern(p, _) if p == "("));
        assert_eq!(config.dependency_collapse(), [r"^bump (?P<crate>\S+)$"]);
    }

    #[test]
    fn the_collapse_patterns_survive_a_round_trip_through_a_file() {
        let mut config = ChangeLogConfig::default();
        config
            .set_dependency_collapse([r"^bump (?P<crate>\S+)$"])
            .unwrap();

        let (_dir, file) = create_temp_config_file(&toml::to_string(&config).unwrap());
        let back = ChangeLogConfig::from_file(&file).unwrap();

        assert_eq!(back.dependency_collapse(), [r"^bump (?P<crate>\S+)$"]);
    }

    #[test]
    fn the_entry_prefix_is_full_by_default() {
        assert_eq!(EntryPrefix::Full, ChangeLogConfig::default().entry_prefix());
    }

    #[test]
    fn a_file_without_the_key_has_the_full_prefix() {
        let (_dir, file) = create_temp_config_file("include-merge-commits = false\n");

        let config = ChangeLogConfig::from_file(&file).unwrap();

        assert_eq!(EntryPrefix::Full, config.entry_prefix());
    }

    #[test]
    fn the_entry_prefix_is_read_from_a_file_and_survives_a_round_trip() {
        for (text, prefix) in [
            ("full", EntryPrefix::Full),
            ("scope", EntryPrefix::Scope),
            ("none", EntryPrefix::None),
        ] {
            let (_dir, file) = create_temp_config_file(&format!("entry-prefix = \"{text}\"\n"));
            let config = ChangeLogConfig::from_file(&file).unwrap();
            assert_eq!(prefix, config.entry_prefix(), "{text}");

            let saved = toml::to_string(&config).unwrap();
            assert!(
                saved.contains(&format!("entry-prefix = \"{text}\"")),
                "{saved}"
            );
        }
    }

    #[test]
    fn a_value_that_is_not_an_entry_prefix_names_the_allowed_values() {
        let (_dir, file) = create_temp_config_file("entry-prefix = \"short\"\n");

        let error = ChangeLogConfig::from_file(&file).unwrap_err().to_string();

        assert!(error.contains("short"), "{error}");
        assert!(
            error.contains("`full`") && error.contains("`scope`") && error.contains("`none`"),
            "{error}"
        );
    }

    #[test]
    fn the_entry_prefix_is_set() {
        let mut config = ChangeLogConfig::default();

        config.set_entry_prefix(EntryPrefix::None);

        assert_eq!(EntryPrefix::None, config.entry_prefix());
    }

    /// The names of the `[groups.<Name>]` tables, in the order they are written.
    fn group_tables(text: &str) -> Vec<String> {
        lazy_regex::regex!(r#"(?m)^\[groups\.(?:"([^"]+)"|([^\]]+))\]$"#)
            .captures_iter(text)
            .map(|c| c.get(1).or_else(|| c.get(2)).unwrap().as_str().to_string())
            .collect()
    }

    #[test]
    fn the_group_tables_follow_the_headings_then_the_other_groups_by_name() {
        let text = toml::to_string(&ChangeLogConfig::default()).unwrap();

        assert_eq!(
            [
                "Added",
                "Fixed",
                "Changed",
                "Performance",
                "Security",
                "Dependencies",
                "Deprecated",
                "Removed",
                "Build",
                "Chore",
                "Continuous Integration",
                "Documentation",
                "Miscellaneous",
                "Reverted",
                "Style",
                "Testing",
            ],
            group_tables(&text).as_slice()
        );
    }

    #[test]
    fn saving_a_configuration_gives_the_same_text_every_time() {
        let first = toml::to_string_pretty(&ChangeLogConfig::default()).unwrap();

        for _ in 0..20 {
            // a new configuration has a new hash map, in a new order
            assert_eq!(
                first,
                toml::to_string_pretty(&ChangeLogConfig::default()).unwrap()
            );
        }
    }

    #[test]
    fn the_order_of_the_headings_decides_the_order_of_the_tables() {
        let mut config = ChangeLogConfig::default();
        config.headings.clear();
        config.headings.add_heading("Testing");
        config.headings.add_heading("Ghost");
        config.headings.add_heading("Added");

        let tables = group_tables(&toml::to_string(&config).unwrap());

        // a heading with no group has no table, and the other groups follow by name
        assert_eq!(["Testing", "Added", "Build", "Changed"], tables[..4]);
        assert!(!tables.iter().any(|t| t == "Ghost"), "{tables:?}");
        assert_eq!(16, tables.len(), "{tables:?}");
    }

    /// Every setting is written and read back, so that a field added to the
    /// configuration without a place in the file is noticed.
    #[test]
    fn a_configuration_with_every_setting_changed_survives_a_round_trip() {
        let mut config = ChangeLogConfig::default();
        config.set_include_merge_commits(true);
        config.set_include_unrecognised_commits(true);
        config.set_display_sections(Some(3));
        config.set_advisory_templates([r"\bOSV-\d+"]).unwrap();
        config.set_dependency_scopes(["bumps"]);
        config
            .set_dependency_collapse([r"^bump (?P<crate>\S+)$"])
            .unwrap();
        config.set_entry_prefix(EntryPrefix::Scope);
        config.remove_commit_groups(&["style".to_string()]);
        config.add_commit_groups(&["testing".to_string()]);

        let (_dir, file) = create_temp_config_file(&toml::to_string(&config).unwrap());
        let back = ChangeLogConfig::from_file(&file).unwrap();

        // every setting is changed from its default, so a setting that is not
        // written or not read leaves the two texts different
        assert_eq!(
            toml::to_string(&config).unwrap(),
            toml::to_string(&back).unwrap()
        );
        assert_eq!(["bumps"], back.dependency_scopes());
        assert_eq!(EntryPrefix::Scope, back.entry_prefix());
        assert!(back.include_merge_commits());
    }

    #[test]
    fn the_release_pattern_is_not_written_to_the_file() {
        let mut config = ChangeLogConfig::default();
        config.set_release_pattern(ReleasePattern::Prefix("other-v".to_string()));

        let text = toml::to_string(&config).unwrap();

        assert_eq!(toml::to_string(&ChangeLogConfig::default()).unwrap(), text);
        assert!(!text.contains("release-pattern"), "{text}");
    }

    #[test]
    fn the_types_of_a_group_are_written_in_order() {
        let mut config = ChangeLogConfig::default();
        config.add_group(
            Group::builder()
                .set_name("Mixed")
                .insert_cc_types(&["zeta", "alpha", "mu", "beta"])
                .build(),
        );

        let text = toml::to_string_pretty(&config).unwrap();

        assert!(
            text.contains(
                "cc-types = [\n    \"alpha\",\n    \"beta\",\n    \"mu\",\n    \"zeta\",\n]"
            ),
            "{text}"
        );
    }

    #[test]
    fn the_default_configuration_publishes_deprecated_and_removed() {
        let config = ChangeLogConfig::default();

        for name in ["Deprecated", "Removed"] {
            assert!(config.has_group(name), "{name}");
            assert!(
                config.headings().values().any(|h| h == name),
                "{name} is not a heading: {:?}",
                config.headings()
            );
        }
        assert_eq!(
            Some(&"Deprecated".to_string()),
            config.groups_mapping().get("deprecated")
        );
        assert_eq!(
            Some(&"Removed".to_string()),
            config.groups_mapping().get("removed")
        );
    }

    #[test]
    fn publish_lifecycle_publishes_groups_that_are_there_but_unpublished() {
        let mut config = ChangeLogConfig::default();
        config.remove_commit_groups(&["deprecated".to_string(), "removed".to_string()]);
        assert!(!config.headings().values().any(|h| h == "Removed"));

        config.publish_lifecycle();

        let headings: Vec<&String> = config.headings().values().collect();
        assert!(
            headings.contains(&&"Deprecated".to_string()),
            "{headings:?}"
        );
        assert!(headings.contains(&&"Removed".to_string()), "{headings:?}");
    }

    /// A configuration as an older version saved it: no `Deprecated` or
    /// `Removed` group, and no heading for either.
    fn before_the_lifecycle_groups() -> ChangeLogConfig {
        let mut config = ChangeLogConfig::default();
        config
            .groups
            .retain(|_, g| !matches!(g.name(), "Deprecated" | "Removed"));
        config
            .headings
            .retain(|_, h| !matches!(h.as_str(), "Deprecated" | "Removed"));

        let (_dir, file) = create_temp_config_file(&toml::to_string(&config).unwrap());
        ChangeLogConfig::from_file(&file).unwrap()
    }

    #[test]
    fn publish_lifecycle_adds_the_groups_a_file_written_before_them_lacks() {
        let mut config = before_the_lifecycle_groups();
        assert!(!config.has_group("Removed"));

        config.publish_lifecycle();

        assert!(config.has_group("Deprecated") && config.has_group("Removed"));
        assert!(config.headings().values().any(|h| h == "Deprecated"));
        assert!(config.headings().values().any(|h| h == "Removed"));
        assert_eq!(
            Some(&"Removed".to_string()),
            config.groups_mapping().get("removed")
        );
    }

    #[test]
    fn publish_lifecycle_adds_a_group_with_no_type_when_the_type_is_mapped_elsewhere() {
        let mut config = before_the_lifecycle_groups();
        config.add_group(
            Group::builder()
                .set_name("Gone")
                .insert_cc_type("removed")
                .build(),
        );

        config.publish_lifecycle();

        assert!(config.has_group("Removed"));
        assert!(config.headings().values().any(|h| h == "Removed"));
        assert_eq!(
            Some(&"Gone".to_string()),
            config.groups_mapping().get("removed"),
            "the type stays where the file put it"
        );
    }

    #[test]
    fn publish_lifecycle_twice_changes_nothing() {
        let mut config = ChangeLogConfig::default();
        config.publish_lifecycle();
        let once = toml::to_string(&config).unwrap();

        config.publish_lifecycle();

        assert_eq!(once, toml::to_string(&config).unwrap());
    }
}
