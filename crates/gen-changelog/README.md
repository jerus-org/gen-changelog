![Gen-changelog — Generate a change log based on the git commits compatible with keep-a-changelog and using conventional commits to categorise commits][splash]

[splash]: https://raw.githubusercontent.com/jerus-org/gen-changelog/main/assets/splash2.svg

[![Rust 1.87+][version-badge]][version-url]
[![circleci-badge]][circleci-url]
[![Crates.io][crates-badge]][crates-url]
[![Docs][docs-badge]][docs-url]
[![MIT licensed][mit-badge]][mit-url]
[![APACHE licensed][apache-badge]][apache-url]
[![BuyMeaCoffee][bmac-badge]][bmac-url]
[![GitHubSponsors][ghub-badge]][ghub-url]

[crates-badge]: https://img.shields.io/crates/v/gen-changelog.svg
[crates-url]: https://crates.io/crates/gen-changlog
[mit-badge]: https://img.shields.io/badge/license-MIT-blue.svg
[mit-url]: https://github.com/jerusdp/gen-changelog/blob/main/LICENSE-MIT
[apache-badge]: https://img.shields.io/badge/license-APACHE-blue.svg
[apache-url]: https://github.com/jerusdp/gen-changelog/blob/main/LICENSE-APACHE
[circleci-badge]: https://dl.circleci.com/status-badge/img/gh/jerus-org/gen-changelog/tree/main.svg?style=svg
[circleci-url]: https://dl.circleci.com/status-badge/redirect/gh/jerus-org/gen-changelog/tree/main
[version-badge]: https://img.shields.io/badge/rust-1.87+-orange.svg
[version-url]: https://www.rust-lang.org
[docs-badge]:  https://docs.rs/gen-changelog/badge.svg
[docs-url]:  https://docs.rs/gen-changelog
[bmac-badge]: https://badgen.net/badge/icon/buymeacoffee?color=yellow&icon=buymeacoffee&label
[bmac-url]: https://buymeacoffee.com/jerusdp
[ghub-badge]: https://img.shields.io/badge/sponsor-30363D?logo=GitHub-Sponsors&logoColor=#white
[ghub-url]: https://github.com/sponsors/jerusdp

**Gen-changelog** is a release tool that generates changelogs in the [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) format. It analyses a repository's commit history and uses conventional commit types to categorise and filter commits for inclusion in the changelog.

## Main Features

- **Commit Categorization**: Uses [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) specification to automatically categorise commits and filter them for changelog inclusion
- **Summary Counts**: Displays a count for each group a release lists, so the counts match the commits in each group. The updates under Dependencies are one line, which stands for all the commits counted. Commits in a group that is not published are not counted; uncategorised commits are counted under Miscellaneous when `--include-unrecognised-commits` lists them
- **Detailed Commit Summaries**: Shows commit details for Added, Fixed, Changed, Performance, and Security categories
- **Breaking Changes First**: Commits marked breaking (`!` or a `BREAKING CHANGE:` footer) are always listed first, under their own heading, whatever their type or the publish settings
- **Security Group**: Lists commits of the `security` type under Security, which is published by default. Commits of the `dependency` type are listed under Dependencies, also published by default. A commit with a scope in `dependency-scopes`, which is `deps` and `deps-dev` unless the configuration says otherwise, is listed under Dependencies whatever its type, so a `chore(deps)` update is not a Security change; `dependency-scopes = []` chooses no group. A commit that names an advisory id (`RUSTSEC`, `CVE` or `GHSA`, or a format of your own in `advisory-templates`) is listed there too, whatever its type, whether the commit fixes the advisory or accepts it. The updates under Dependencies are listed once per release, each crate at its newest version, as `dependency-collapse` says.
- **Deprecated and Removed Groups**: A `Removed:` or `Deprecated:` footer lists a commit of any type under Removed or Deprecated, which are published by default, with the text of the footer under the entry. A breaking commit stays under Breaking Changes only.
- **Yanked Releases**: Marks the headings of yanked releases `[YANKED]`, from a file of versions that a person or a tool writes
- **Entry Prefix**: Shows the subject of a commit as written, without its type (`cli: add a flag`) or with the description only (`add a flag`), as `entry-prefix` says. Entries under Breaking Changes and Miscellaneous keep the full subject.
- **Flexible Configuration**: Configurable mapping of commit types to headings, customizable heading display options, and optional commit summary counts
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
- **Summary line**: when summary counts are on, `Breaking Changes` is counted first, and its commits are not counted again under their own group.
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

The library automatically detects GitHub repositories and generates appropriate comparison and release links in the changelog output. The links name the same tags the sections were built from, for example `v1.2.3`, or `mypkg-v1.2.3` when a package is selected.## Gen-changelog CLI

A command-line tool that generates changelogs from git commits using conventional commit messages and keep-a-changelog formatting.

### Installation

Install gen-changelog using Cargo:

```bash
cargo install gen-changelog
```

### Overview

Gen-changelog CLI automatically generates changelogs by analysing your git commit history. It uses conventional commit patterns to categorize changes and outputs them in a format compatible with [Keep a Changelog](https://keepachangelog.com/).

```bash
gen-changelog --help
```

```
Generate a change log based on the git commits compatible
with keep-a-changelog and using conventional commits to categorise commits.

Usage: gen-changelog [OPTIONS] [COMMAND]

Commands:
  generate  Generate Changelog
  config    Configuration management
  help      Print this message or the help of the given subcommand(s)

Options:
  -v, --verbose...  Increase logging verbosity
  -q, --quiet...    Decrease logging verbosity
  -h, --help        Print help
  -V, --version     Print version
```

### Commands

#### `generate` - Generate Changelog

Creates a changelog file based on your repository's commit history.

```bash
gen-changelog generate [OPTIONS]
```

##### Options

| Option                              | Description                                                                                                | Default                 |
| ----------------------------------- | ---------------------------------------------------------------------------------------------------------- | ----------------------- |
| `-n, --next-version <NEXT_VERSION>` | Version number for unreleased changes                                                                      | -                       |
| `-r, --releases <RELEASES>`         | Number of releases (level 2 headings) to include                                                           | All                     |
| `-c, --config-file <CONFIG_FILE>`   | Path to a configuration file                                                                               | -                       |
| `--repository-dir <REPOSITORY_DIR>` | Path to the git repository                                                                                 | `.` (current directory) |
| `-d, --display-summaries`           | Show commit summaries in output                                                                            | -                       |
| `--add-groups <ADD_GROUPS>`         | Include an additional commit group by name; repeat for each group                                          | -                       |
| `--remove-groups <REMOVE_GROUPS>`   | Exclude a commit group by name; repeat for each group                                                      | -                       |
| `-p, --package <PACKAGE>`           | Generate the change log for one package of a workspace                                                     | -                       |
| `-S, --no-save`                     | Do not write the change log file                                                                           | -                       |
| `-s, --show`                        | Print the change log to standard output                                                                    | -                       |
| `--name <NAME>`                     | Name of the change log file                                                                                | `CHANGELOG.md`          |
| `--include-merge-commits`           | Include merge commits in the change log                                                                    | -                       |
| `--include-unrecognised-commits`    | List commits with an unrecognised type, and commits that are not conventional commits, under Miscellaneous | -                       |
| `--entry-prefix <ENTRY_PREFIX>`     | What an entry shows of the `type(scope):` prefix: `full`, `scope` or `none`                                | `full`                  |
| `--keep-earlier-releases`           | With a package, write the releases before its own tags even if no commit relates to it                     | -                       |
| `--yanked-file <YANKED_FILE>`       | List of yanked versions to mark in the change log; `yanked.toml` is read when it is there                  | `yanked.toml`           |

The next version is a semantic version without a prefix, such as `1.2.3` or `1.3.0-rc.1`; any other value is rejected with an error and nothing is written. When the next version is not greater than the latest release in the change log, the change log is still generated and a warning is printed.

##### Examples

Generate a changelog for the current repository:
```bash
gen-changelog generate
```

Generate with a specific next version:
```bash
gen-changelog generate --next-version "2.1.0"
```

Limit to the last 3 releases and show commit summaries:
```bash
gen-changelog generate --releases 3 --display-summaries
```

#### `config` - Configuration Management

Manage configuration settings for gen-changelog.

```bash
gen-changelog config [OPTIONS]
```

##### Options

| Option              | Description                        | Default              |
| ------------------- | ---------------------------------- | -------------------- |
| `-s, --save`        | Save current configuration to file | -                    |
| `-f, --file <FILE>` | Configuration file name            | `gen-changelog.toml` |
| `-p, --show`        | Display current configuration      | -                    |

##### Examples

Show the current configuration:
```bash
gen-changelog config --show
```

Save configuration to the default file:
```bash
gen-changelog config --save
```

Save configuration to a custom file:
```bash
gen-changelog config --save --file my-config.toml
```

### Configuration File

Gen-changelog CLI uses a TOML configuration file to customize its behaviour. The default configuration file is `gen-changelog.toml` in your project root.

To generate a configuration file with default settings and helpful comments:

```bash
gen-changelog config --save
```

Saving the same configuration twice writes the same file, so a saved file compares cleanly in a diff. The `[groups.<Name>]` tables follow the order of `[headings]`, then the remaining groups come by name, and the types of a group are sorted.

### How It Works

1. **Analyses Git History**: Scans your repository's commit messages
2. **Applies Conventional Commits**: Categorizes commits based on conventional commit patterns (feat, fix, chore, etc.)
3. **Groups Changes**: Organizes commits by type and version
4. **Generates Changelog**: Outputs formatted changelog following [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) standard

### Conventional Commit Support

gen-changelog recognizes the types named by the Conventional Commits specification, `@commitlint/config-conventional` and Keep a Changelog, each with a default group:

- **feat**: New features (`Added`)
- **fix**: Bug fixes (`Fixed`)
- **refactor**: Code refactoring (`Changed`)
- **security**: Security fixes (`Security`)
- **dependency**: Dependency updates (`Dependencies`, published by default)
- **perf**: Performance improvements (`Performance`, published by default)
- **style**: Code style changes (`Style`)
- **revert**: Reverted changes (`Reverted`)
- **docs**, **doc**: Documentation changes (`Documentation`)
- **test**: Test additions or changes (`Testing`)
- **build**: Build system changes (`Build`)
- **ci**: Continuous integration changes (`Continuous Integration`)
- **chore**: Maintenance tasks (`Chore`)
- **deprecated**, **removed**: Deprecations and removals (`Deprecated`, `Removed`, published by default). A `Deprecated:` or `Removed:` footer lists a commit of any type under them too, as below.
- **misc**: Anything else (`Miscellaneous`)

Types are case-insensitive. Only `Added`, `Fixed`, `Changed`, `Performance`, `Security`, `Dependencies`, `Deprecated` and `Removed` are published by default; publish another group to list its commits (`--add-groups` takes the group name, for example `--add-groups reverted`, not the commit type), or add a group of your own for a type that is not listed here. Commits whose type no group lists are left out unless `include-unrecognised-commits` is set. The groups of the `[groups]` table decide where a type goes, `chore` included: add `chore` to the `cc-types` of a published group, and take it out of `Chore`, to list chores there. A `chore` that no group has goes to `Chore`. A type that two groups list goes to the group whose name sorts last, and the run warns about it, so keep each type in one group.

Every release has its section, and its link. A release with nothing to list, because its commits are all left out (their groups are not published or their types are not recognised) or because it has no commits, or none that relate to the package, has the line `No notable changes.` An unreleased section with nothing to list has neither a heading nor a link.

`Security` is published without any entry in the configuration: a configuration with no `Security` group gets the default one, for the `security` type if it does not already map it elsewhere. Use `--remove-groups security` to leave it out.

`Dependencies` is published the same way, for the `dependency` type. A configuration file written before the group existed keeps its `dependency` type where the file puts it, and gets the group because the scopes below are set by default. Use `--remove-groups dependencies` to leave it out.

The `dependency-scopes` of the configuration file name the commit scopes that mark a dependency update, matched in any case: with `dependency-scopes = ["deps"]`, `fix(deps): update rust crate clap to 4.6.7` and `chore(deps): lock file maintenance` are listed under `Dependencies` whatever their type. The list is `deps` and `deps-dev` by default, which are the scopes Renovate and Dependabot write, so the updates are listed under `Dependencies` without a line of configuration. A list in the file replaces the default one, and `dependency-scopes = []` chooses no group: the updates stay where their type puts them. A commit whose scope is `deps` but is not an update, such as `fix(deps): handle the deps module`, is listed there too, so name your own scopes, or set the empty list, for a project with such a module. A commit is placed by the first rule that applies: a breaking commit stays under Breaking Changes; a commit that names an advisory, or has a `Security:` footer, goes under `Security`; any other commit with a dependency scope goes under `Dependencies`; a commit with a `Removed:` footer goes under `Removed`, and one with a `Deprecated:` footer under `Deprecated`; then the type of the commit decides. Scope names are trimmed, and a blank one is ignored. When `Dependencies` is not published (`--remove-groups dependencies`) the commit stays in its own group.

The updates under `Dependencies` are listed once per release, because Renovate and Dependabot open a pull request for each new version of a crate. With `dependency-scopes = ["deps"]`, a release with `fix(deps): update rust crate clap to 4.6.6`, `fix(deps): update rust crate uuid to 1.29.0` and `fix(deps): update rust crate clap to 4.6.7` has one entry, `Updated dependencies: clap 4.6.7, uuid 1.29.0`: each crate once, at the version of its newest commit, which is the first in the order of the commits and so not always the highest version. The `dependency-collapse` of the configuration file lists the regular expressions that recognise an update in the subject of a commit. Each has a group named `crate`, and may have one named `version`; the first that matches decides, and a subject that matches none is listed as it is. The defaults recognise Renovate (`update rust crate clap to 4.6.7`), Dependabot (`bump clap from 4.6.6 to 4.6.7`) and `lock file maintenance`, in any case, with a gitmoji, as a symbol or a `:shortcode:`, before the type and the suffix of a squash merge (`(#123)`), of Renovate (`- autoclosed`) or of Dependabot (`in /dir`). A pattern reads the subject as it is listed, gitmoji included, and a match with an empty `crate` is ignored. A list in the file replaces the defaults, and an empty list lists every update. A release with only one crate keeps the subject of its newest commit. With summary counts on, `Dependencies` still counts the commits, so the line stands for all of them. Only the entries under `Dependencies` are combined, so a breaking update, or one that names an advisory, keeps its own entry, and the intermediate versions stay in the git history.

An entry is the subject of its commit as written, so it keeps its type and scope under a heading that already names the type: `fix(cli): add a flag` under `Fixed`. The `entry-prefix` of the configuration file, or `--entry-prefix` on the command line, chooses what an entry shows: `full`, the default, is the subject as written; `scope` drops the type and keeps the scope, `cli: add a flag`; `none` shows the description only, `add a flag`. The option on the command line overrides the file, and a value that is not one of the three stops the run with an error that names them. A gitmoji stays, and a commit that is not a Conventional Commit is listed as it is. The entries under Breaking Changes and Miscellaneous always keep the full subject, because those headings do not name a type: the `!` is the point of a breaking entry, and the type is the only hint of what an unrecognised commit such as `wip(cli): half done` was. The reason of a `Security:` footer prints under its entry whatever the setting, and the patterns of `dependency-collapse` still read the subject as written, so a setting of `none` does not change what they recognise. Under `none` two entries of a release can read the same when only their scope told them apart, and `scope` keeps that.

A commit that names an advisory, in its subject or its body, or that has a `Security:` footer, is listed under `Security` whatever its type, as the commits that fix an advisory and the commits that accept one are what a reader of that section looks for: `fix(deps): bump crossbeam-epoch (RUSTSEC-2026-0204)` and `chore: update anyhow to fix CVE-2026-12345` are fixes, `chore(deny): accept RUSTSEC-2026-0001, dev-dependency only` is an accepted risk, and a commit that is not a Conventional Commit is listed the same way. An entry shows the subject of the commit, and under `Security` it also shows the reason of a `Security:` footer, in the way a breaking change shows its description. Write the reason for accepting an advisory there, or in the subject:

```text
chore(deny): accept RUSTSEC-2026-0001

Security: dev dependency only, not reachable from the tool
```

The token is matched in any case, as git trailers are, and has to be followed by a space or the end of the line. It has to be in the footer block: the first line of a paragraph, or a line in a paragraph that starts with a footer, so a line of prose such as `Security: all good` in the middle of a paragraph is not a footer. The reason runs from the footer's line to the next blank line or footer, a `BREAKING CHANGE:` footer included, and only the first `Security:` footer is shown. It is shown only for a commit listed under `Security`, so it is not shown for a breaking commit, which is listed under Breaking Changes with its breaking description; the rest of the body is not printed. A `Security:` footer is enough on its own: the author says the commit belongs under `Security`, with or without a reason and with or without an advisory id. A commit that does not say why is still listed, and the reader cannot tell why it was accepted.

A `Removed:` or `Deprecated:` footer does the same for `Removed` and `Deprecated`, so a `refactor` that drops a flag, or a `feat` that adds its replacement, can say what is going or gone without a type of its own:

```text
refactor(cli): drop the old flag

Removed: `--old`, use `--new`
```

```text
feat(cli): add --new

Deprecated: `--old` goes in 1.0
```

The two groups are published on every run, so a configuration file cannot keep them unpublished: `--remove-groups removed` discards one, and the commit then stays in its own group. The footer is matched in any case, and the token has to be followed by a space or the end of the line. It has to be in the footer block: the first line of a paragraph, or a line after another footer, so a line of prose such as `Removed: unused import` in the middle of a paragraph is not a footer. Its text runs to the next blank line or footer and is printed under the entry, and the text is optional. A commit with both footers is listed under `Removed`, and one with `Security:` is listed under `Security` first. A commit with a dependency scope stays under `Dependencies` whatever its body says, because the body of an update often quotes release notes. A breaking commit is listed under Breaking Changes only: a removal is usually a breaking change, and it is listed once, with the description of its `BREAKING CHANGE:` footer, so put what is gone in that description. A configuration file written before the groups existed gains them, empty if the file maps `deprecated` or `removed` to another group.

The `advisory-templates` of the configuration file are the regular expressions that recognise an id. The defaults match `RUSTSEC-YYYY-NNNN`, `CVE-YYYY-NNNN` (four digits or more) and `GHSA-xxxx-xxxx-xxxx`, each as a whole word and in any case:

```toml
advisory-templates = [
    '(?i)\bRUSTSEC-\d{4}-\d{4}\b',
    '(?i)\bCVE-\d{4}-\d{4,}\b',
    '(?i)\bGHSA-[0-9a-z]{4}-[0-9a-z]{4}-[0-9a-z]{4}\b',
    '\bOSV-\d{4}-\d+\b',
]
```

The list in the file replaces the default one, so to add an id format, keep the defaults and add yours, as above. An empty list, `advisory-templates = []`, turns the rule off. A template that is not a regular expression stops the run and is named in the error. A commit that is breaking stays under Breaking Changes. The rule lists a commit under the group named `Security`, and only when that group is published: with `--remove-groups security`, or with no group of that name, the commit stays in its own group.

### Packages

With `--package <PACKAGE>` the releases are the tags named `<PACKAGE>-v<VERSION>`, so the `v<VERSION>` tags of the workspace and of other packages do not add releases, and the change log lists only the commits that relate to the package.

A commit relates to the package when any of these is true:

- it changes a file under the package's directory;
- its subject is an update of a crate the package lists, such as `fix(deps): update rust crate serde to 1.0.200`;
- it changes the crates the package resolves to in the workspace `Cargo.lock`.

The last rule covers the dependency changes that touch neither the package's directory nor the wording above, because a member usually inherits its versions from the workspace manifest: a lock file maintenance commit, a bump worded in another way, or a bump of a crate that a dependency of the package uses. The crates are read from the lock file on each side of the commit, as the package's dependencies, their dependencies and so on, including its development and build dependencies. The commit relates to the package when one of those crates is added, removed or has another version. A bump that reaches only another package, or that only changes a workspace member's own version, such as a release, does not relate to this one. A commit that changes the same crate for several packages appears in each of their change logs.

Without a `Cargo.lock` in the repository, a commit that changes `[workspace.dependencies]` in the workspace `Cargo.toml` relates to every package, as the only record of a change in the dependencies a member inherits. With a lock file, only a change to the lock file relates a dependency change: a commit that edits `[workspace.dependencies]` and leaves the lock alone does not, and the commit that locks the change does. A lock file or manifest that cannot be read has its changes treated the same way, with a warning.

Releases tagged `v<VERSION>` before the package's first own tag are kept, so a package that moved from workspace tags to its own tags keeps its earlier history. The rule is by version number: a `v<VERSION>` tag is an earlier release when its version is lower than the package's first own tag. A package added to a workspace later, at a higher version than the workspace's earlier releases, has no commits in those releases, so they have no section, and no link, in its change log. A package with no tag of its own gets no releases.

Whether the `v<VERSION>` releases before a package's first own tag are the package's cannot be told from the repository. A package whose directory was adopted late, such as a crate that moved into a workspace, made them when its files were elsewhere, so no commit of theirs relates to the package. Pass `--keep-earlier-releases` to give each of those releases its heading, with `No notable changes.`, and its link. The releases tagged by the package itself are always written.

### Yanked releases

A release that was yanked stays in the change log, and Keep a Changelog asks for its heading to carry a `[YANKED]` mark:

```md
## [0.1.3] - 2026-01-02 [YANKED]
```

The repository does not record which releases were yanked, so they are listed in a file of their own. The file is TOML with one key, `yanked`, a list of versions:

```toml
yanked = ["0.1.3", "0.2.0"]
```

Write each version as a semantic version without a prefix; build metadata is ignored, so `1.0.0` also names `1.0.0+5`. A value that is not one, and any key other than `yanked`, is an error. A person can write the file, or a tool can: one that asks a registry which versions were yanked could keep it up to date. gen-changelog only reads it.

`yanked.toml` in the current directory is read when it exists, so a crate's file sits next to its `gen-changelog.toml`. `--yanked-file <PATH>` names another file, which must exist. A version that is not a release of the repository is reported as a warning and has no other effect. With `--package`, the versions are those of the package's own releases. The change log is generated again at each release from the file as it is then, so the marks stay.

### Logging

Warnings and errors are printed to standard error by default, for example when the repository has no GitHub remote and the change log is written without links. Control the output with the logging options:

- `-v, --verbose`: Show more (can be used multiple times): `-vv` adds debug messages and `-vvv` trace messages
- `-q, --quiet`: Show less: `-q` shows errors only and `-qq` shows nothing

### Getting Help

For command-specific help, use:

```bash
gen-changelog <command> --help
```

For general help and available commands:

```bash
gen-changelog --help
```
## License

 Licensed under either of

- Apache License, Version 2.0 (LICENSE-APACHE or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license (LICENSE-MIT or <http://opensource.org/licenses/MIT>)
 at your option.

## Contribution

 Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
