## Gen-changelog Library Documentation

The `gen-changelog` library provides comprehensive changelog generation from Git repositories using [conventional commit](https://www.conventionalcommits.org/en/v1.0.0/) messages. The library centres around the `ChangeLogConfig` and `ChangeLog` structs for configuring and constructing changelog documents.

### Installation

Add the library to your program's `Cargo.toml` using `cargo add`:

```bash
$ cargo add gen-changelog
```

Or by configuring the dependencies manually in `Cargo.toml`:

```toml
[dependencies]
gen-changelog = "0.3.0"
```

### Core Components

#### ChangeLog

The main struct for generating and managing changelog documents.

##### Creating a ChangeLog

Use the builder pattern to create a changelog:

```rust,no_run

use gen_changelog::{ChangeLog, ChangeLogConfig, Error};
use git2::Repository;

fn main() -> Result<(), Error> {
    let repo = Repository::open(".")?;
    let config = ChangeLogConfig::from_file_or_default()?;

    let changelog = ChangeLog::builder()
        .with_config(config)
        .with_header("My Project Changelog", &[
            "All notable changes to this project will be documented in this file."
        ])
        .walk_repository(&repo)?
        .build();
    Ok(())
}
```

##### Methods

- `builder()` - Creates a new `ChangeLogBuilder` instance
- `save(name: &str)` - Writes the changelog to the named file, for example `"CHANGELOG.md"`

#### ChangeLogBuilder

Builder struct for constructing `ChangeLog` instances with custom configurations.

##### Configuration Methods

- `with_config(config: ChangeLogConfig)` - Sets a custom configuration
- `with_header(title: &str, paragraphs: &[&str])` - Sets the changelog header
- `with_summary_flag(value: bool)` - Enables/disables commit summaries
- `walk_repository(repository: &Repository)` - Processes Git repository for changes
- `update_unreleased_to_next_version(next_version: Option<&String>)` - Updates unreleased section to specific version
- `build()` - Constructs the final `ChangeLog` instance

#### ChangeLogConfig

Configuration struct that controls how the changelog is generated and formatted.

##### Creating Configuration

```rust,no_run
use gen_changelog::{ChangeLogConfig, Error};

fn main() -> Result<(), Error> {

    // Load from default config file or use defaults
    let config = ChangeLogConfig::from_file_or_default()?;

    // Load from specific file
    let config = ChangeLogConfig::from_file("my-config.toml")?;

    // Use default configuration
    let config = ChangeLogConfig::default();
    
    Ok(())
}
```

##### Configuration Methods

###### Group Management
- `add_commit_groups(groups: &[String])` - Adds groups to be published
- `remove_commit_groups(groups: &[String])` - Removes groups from publishing
- `publish_group(group_name: &str)` - Adds a specific group to the published headings
- `unpublish_group(group_name: &str)` - Removes a specific group from the published headings
- `add_group(group: Group)` - Adds a new group definition

###### Display Configuration
- `set_display_sections(value: Option<u8>)` - Sets number of changelog sections to display
- `display_sections()` - Gets current display sections setting
- `release_pattern()` - Gets the pattern used to identify release tags

###### Data Access
- `headings()` - Returns ordered list of headings to publish
- `groups_mapping()` - Returns mapping of conventional commit types to groups

###### Persistence
- `save(file: Option<&str>)` - Saves configuration to file or prints to stdout

### Default Configuration

The library provides sensible defaults for conventional commit types:

#### Default Groups

| Group                  | Commit Types         | Published |
| ---------------------- | -------------------- | --------- |
| Added                  | feat                 | ✓         |
| Fixed                  | fix                  | ✓         |
| Changed                | refactor             | ✓         |
| Security               | security             | ✗         |
| Dependencies           | dependency           | ✓         |
| Build                  | build                | ✗         |
| Documentation          | doc, docs            | ✗         |
| Chore                  | chore                | ✗         |
| Continuous Integration | ci                   | ✗         |
| Testing                | test                 | ✗         |
| Deprecated             | deprecated           | ✓         |
| Removed                | removed              | ✓         |
| Performance            | perf                 | ✓         |
| Style                  | style                | ✗         |
| Reverted               | revert               | ✗         |
| Miscellaneous          | misc                 | ✗         |

By default, only `Added`, `Fixed`, `Changed`, `Performance`, `Security` and `Dependencies` groups are published in the changelog.

### Breaking Changes

Readers consult a change log mainly to learn what will break when they upgrade, so breaking changes are always listed, and always first. This is built in and is not a configurable group.

- **What counts as breaking** ([Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/#specification)): a `!` immediately before the colon in the type or scope prefix (`feat(api)!: ...`), or a `BREAKING CHANGE:` footer. `BREAKING-CHANGE:` is accepted as a synonym.
- **Where they appear**: under a `### Breaking Changes` heading at the top of the release section they were made in, ahead of every other heading. A commit listed there is not repeated under its own group.
- **Always published**: a breaking commit is listed whatever its type, including types in groups that are not published (`docs!`, `chore!`, `ci!`), and whatever the `headings` and `publish` settings say. No configuration hides or reorders it.
- **Description**: for a `!` commit the commit description explains the change. For a footer, the footer's description is listed indented under the entry, through any continuation lines to the next blank line or footer.
- **Summary line**: when summary counts are on, `Breaking Changes` is counted first, and its commits are not counted again under their own group. Only groups the release lists are counted, and `Dependencies` counts its commits, not the one line that stands for the updates.
- **No breaking commits**: the heading does not appear.

### Commit Types

- **Case**: commit types are matched case-insensitively, as Conventional Commits requires (`FEAT:`, `Feat:` and `feat:` are the same type), and so are the `cc-types` in the configuration. The commit is shown as written. Any capitalised word followed by `: ` is read as a type, so a title such as `Note: ...` is conventional with an unrecognised type, and `Note!: ...` is breaking.
- **Unrecognised types**: a commit whose type has no group (for example `wip:`), and a commit that is not a Conventional Commit, is left out of the change log by default. The command line reports how many were left out. To list them, under a `### Miscellaneous` heading after the other groups and counted in the summary, set `include-unrecognised-commits = true` in the configuration file or pass `--include-unrecognised-commits`. In the library, use `ChangeLogBuilder::with_include_unrecognised_commits` and `ChangeLog::unlisted_commits`. A breaking commit is always listed under Breaking Changes. Types that have a group but are not published, such as `chore`, `docs` and `style`, are configured to be left out and are not affected: publish their group to list them.
- **Advisory ids**: a commit whose subject or body names an advisory, such as `RUSTSEC-2026-0204`, is listed under `Security` when that group is published, whatever its type. It lists the commits that fix an advisory and the commits that accept one, so write the reason for accepting it in a `Security:` footer, which is printed under the entry, or in the subject. A `Security:` footer lists a commit under `Security` on its own, whatever its type, even with no reason. The footer has to be in the footer block, not a line of prose in the middle of a paragraph. The footer block is the first line of a paragraph, or a line in a paragraph that starts with a footer. A footer typed directly under a line of prose, with no blank line before it, is not in it. `advisory-templates` in the configuration file lists the regular expressions that recognise an id, and replaces the defaults (`RUSTSEC`, `CVE` and `GHSA` ids, in any case); an empty list turns the rule off. The group must be named `Security`. In the library, use `ChangeLogConfig::set_advisory_templates`, which returns `Error::InvalidAdvisoryTemplate` for a template that is not a regular expression. A breaking commit stays under Breaking Changes.
- **Dependency updates**: `dependency-scopes` in the configuration file lists the commit scopes that mark a dependency update, `deps` and `deps-dev` by default, and a commit with one of them is listed under `Dependencies` whatever its type. An empty list chooses no group. A breaking commit stays under Breaking Changes, and a commit that names an advisory or has a `Security:` footer goes under `Security` first. In the library, use `ChangeLogConfig::set_dependency_scopes`; the command line calls `ChangeLogConfig::publish_dependencies` as well, which adds the `Dependencies` group to a configuration file written before it existed, and a library user who builds a configuration from such a file must call it to get the same. The updates under `Dependencies` are listed once per crate, at the version of its newest commit, by the patterns of `dependency-collapse`, which recognise Renovate and Dependabot by default: use `ChangeLogConfig::set_dependency_collapse`, which returns `Error::InvalidCollapsePattern` for a pattern that is not a regular expression or has no group named `crate`, and an empty list turns the rule off.
- **Deprecations and removals**: a `Removed:` or `Deprecated:` footer lists a commit under `Removed` or `Deprecated` whatever its type, so a `refactor` that drops a flag can say so, and its text is printed under the entry. Both groups are published by default and a group that is not published leaves the commit in its own group. A breaking commit stays under Breaking Changes, so a removal that is a breaking change is listed once, with its `BREAKING CHANGE:` description; a commit that names an advisory or has a `Security:` footer goes under `Security` first, a commit with a dependency scope stays under `Dependencies`, and `Removed:` comes before `Deprecated:`. The footer has to be in the footer block, not a line of prose in the middle of a paragraph. The footer block is the first line of a paragraph, or a line in a paragraph that starts with a footer. The groups are published on every run, so a configuration file cannot keep them unpublished; use `--remove-groups`. The command line calls `ChangeLogConfig::publish_lifecycle`, which adds the two groups to a configuration file written before they existed, and a library user who builds a configuration from such a file must call it to get the same.
- **Entry prefix**: `entry-prefix` in the configuration file, or `--entry-prefix` on the command line, is `full` (the subject as written, the default), `scope` (`cli: add a flag`) or `none` (`add a flag`). Entries under Breaking Changes and Miscellaneous keep the full subject. In the library, use `ChangeLogConfig::set_entry_prefix` with an `EntryPrefix`.

### Configuration File

The library looks for a `gen-changelog.toml` configuration file. Example structure:

```toml
## Controls the number of changelog sections to display: "all", "one" or a
## number of sections, for example 3.
display-sections = "all"

## Defines the display order of groups in the changelog: each published group
## and its position, lowest first.
[headings]
Added = 1
Fixed = 2
Changed = 3
Security = 4

## Group tables define the third-level headings used to organize commits.
[groups.Added]
name = "Added"
publish = true
cc-types = ["feat"]

[groups.Fixed]
name = "Fixed"
publish = true
cc-types = ["fix"]

## ... additional groups
```

### Error Handling

The library uses a custom `Error` type for error handling. Common error scenarios include:

- Configuration file parsing errors
- Git repository access issues
- File I/O operations
- Invalid remote URL patterns

### Usage Examples

#### Basic Usage

```rust
use gen_changelog::{ChangeLog, ChangeLogConfig};
use git2::Repository;

fn generate_changelog() -> Result<(), Box<dyn std::error::Error>> {
    let repo = Repository::open(".")?;
    let config = ChangeLogConfig::from_file_or_default()?;
    
    let changelog = ChangeLog::builder()
        .with_config(config)
        .with_header("Changelog", &[
            "All notable changes to this project will be documented in this file.",
            "The format is based on Keep a Changelog."
        ])
        .walk_repository(&repo)?
        .build();
    
    changelog.save("CHANGELOG.md")?;
    Ok(())
}
```

#### Custom Configuration

```rust
use gen_changelog::{ChangeLog, ChangeLogConfig};
use git2::Repository;

fn generate_custom_changelog() -> Result<(), Box<dyn std::error::Error>> {
    let repo = Repository::open(".")?;
    let mut config = ChangeLogConfig::from_file_or_default()?;
    
    // Add custom groups to be published
    config.add_commit_groups(&["Documentation".to_string(), "Testing".to_string()]);
    
    // Limit to last 5 releases
    config.set_display_sections(Some(5));
    
    let changelog = ChangeLog::builder()
        .with_config(config)
        .with_summary_flag(true)
        .walk_repository(&repo)?
        .build();
    
    changelog.save("CHANGELOG.md")?;
    Ok(())
}
```

#### Release Preparation

```rust
use gen_changelog::{ChangeLog, ChangeLogConfig};
use git2::Repository;

fn prepare_release(version: &str) -> Result<(), Box<dyn std::error::Error>> {
    let repo = Repository::open(".")?;
    let config = ChangeLogConfig::from_file_or_default()?;
    
    let changelog = ChangeLog::builder()
        .with_config(config)
        .walk_repository(&repo)?
        .update_unreleased_to_next_version(Some(&version.to_string()))
        .build();
    
    changelog.save("CHANGELOG.md")?;
    Ok(())
}
```

### Requirements

- Git repository with conventional commit messages
- A GitHub remote named `origin` for comparison and release links. It may be an `https://github.com/owner/repo` URL (with or without `.git`), `git@github.com:owner/repo.git` or `ssh://git@github.com/owner/repo.git`. Without one, the change log is still written, without links.

The library automatically detects GitHub repositories and generates appropriate comparison and release links in the changelog output. The links name the same tags the sections were built from, for example `v1.2.3`, or `mypkg-v1.2.3` when a package is selected.