# Gen-changelog guide

A command-line tool that generates changelogs from git commits using conventional commit messages and keep-a-changelog formatting.

This guide says how the tool decides what to list, and how to change that. The [README](../README.md) has the installation and a quick start, and the [command reference](reference.md) lists every command and option.

## Contents

- [Getting started](#getting-started)
- [Commit conventions](#commit-conventions)
- [Configuration](#configuration)
- [Packages](#packages)
- [Yanked releases](#yanked-releases)
- [The output and its limits](#the-output-and-its-limits)

## Getting started

Install the tool and run it in a repository as the [README](../README.md) shows. Gen-changelog CLI automatically generates changelogs by analysing your git commit history. It uses conventional commit patterns to categorize changes and outputs them in a format compatible with [Keep a Changelog](https://keepachangelog.com/).

### How it works

1. **Analyses Git History**: Scans your repository's commit messages
2. **Applies Conventional Commits**: Categorizes commits based on conventional commit patterns (feat, fix, chore, etc.)
3. **Groups Changes**: Organizes commits by type and version
4. **Generates Changelog**: Outputs formatted changelog following [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) standard

### What it needs

A git repository whose commits follow the [conventions below](#commit-conventions). The comparison and release links need a remote named `origin` on GitHub. It may be an `https://github.com/owner/repo` URL, with or without `.git`, `git@github.com:owner/repo.git` or `ssh://git@github.com/owner/repo.git`. Without one, or with a remote that is not on GitHub or is not named `origin`, the change log is still written, without links, and the tool logs a warning.

## Commit conventions

A commit is listed by its type, and a footer, a scope or an advisory id in it can change where it goes. This section says which types there are, which heading each commit goes under, and what to write to get a commit under a heading.

### Types and groups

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

### Which heading, and how to get it

Each heading a default run can publish, and what to write to get a commit listed under it:

| Heading | What to write |
| --- | --- |
| Breaking Changes | A `!` after the type or scope, as in `feat(cli)!: drop the flag`, or a `BREAKING CHANGE:` footer. The commit is listed first, whatever its type. |
| Added | The type `feat`. |
| Fixed | The type `fix`. |
| Changed | The type `refactor`. |
| Performance | The type `perf`. |
| Security | The type `security`, an advisory id in the subject or the body, or a `Security:` footer. |
| Dependencies | A scope in `dependency-scopes`, `deps` and `deps-dev` unless the configuration says otherwise, as in `fix(deps): update rust crate clap to 4.6.7`, or the type `dependency`. |
| Deprecated | A `Deprecated:` footer on a commit of any type, or the type `deprecated`. |
| Removed | A `Removed:` footer on a commit of any type, or the type `removed`. |

The other groups, `Documentation`, `Testing`, `Build`, `Continuous Integration`, `Chore`, `Style`, `Reverted` and `Miscellaneous`, are not published unless you publish them, as the section above says. The rest of this section describes each rule.

### Where a commit goes

A commit is placed by the first rule that applies:

1. A breaking commit stays under Breaking Changes.
2. A commit that names an advisory, or has a `Security:` footer, goes under `Security`.
3. Any other commit with a dependency scope goes under `Dependencies`.
4. A commit with a `Removed:` footer goes under `Removed`, and one with a `Deprecated:` footer under `Deprecated`.
5. Otherwise the type of the commit decides.

### Breaking changes

A reader of a change log wants to know first what will break, so breaking changes are always listed, and always first. This is built in and is not a configurable group.

- **What counts as breaking** ([Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/#specification)): a `!` immediately before the colon in the type or scope prefix (`feat(api)!: ...`), or a `BREAKING CHANGE:` footer. `BREAKING-CHANGE:` is accepted as a synonym.
- **Where they appear**: under a `### Breaking Changes` heading at the top of the release, ahead of every other heading. A commit listed there is not repeated under its own group.
- **Always listed**: whatever the type of the commit, including types in groups that are not published (`docs!`, `chore!`, `ci!`), and whatever the `[headings]` table and the `publish` setting of its group say. No configuration hides or reorders it.
- **What is printed**: the subject of the commit. For a footer, the text of the footer is also listed, indented under the entry, through any continuation lines to the next blank line or footer. The body of a commit with a `!` is not printed.
- **Summary line**: with `--display-summaries`, Breaking Changes is counted first, and its commits are not counted again under their own group.
- **No breaking commits**: the heading does not appear.

### Security

`Security` is published without any entry in the configuration: a configuration with no `Security` group gets the default one, for the `security` type if it does not already map it elsewhere. Use `--remove-groups security` to leave it out.

A commit that names an advisory, in its subject or its body, or that has a `Security:` footer, is listed under `Security` whatever its type, as the commits that fix an advisory and the commits that accept one are what a reader of that section looks for: `fix(deps): bump crossbeam-epoch (RUSTSEC-2026-0204)` and `chore: update anyhow to fix CVE-2026-12345` are fixes, `chore(deny): accept RUSTSEC-2026-0001, dev-dependency only` is an accepted risk, and a commit that is not a Conventional Commit is listed the same way. An entry shows the subject of the commit, and under `Security` it also shows the reason of a `Security:` footer, in the way a breaking change shows its description. Write the reason for accepting an advisory there, or in the subject:

```text
chore(deny): accept RUSTSEC-2026-0001

Security: dev dependency only, not reachable from the tool
```

The token is matched in any case, as git trailers are, and has to be followed by a space or the end of the line. It has to be in the footer block: the first line of a paragraph, or a line in a paragraph that starts with a footer, so a line of prose such as `Security: all good` in the middle of a paragraph is not a footer. The reason runs from the footer's line to the next blank line or footer, a `BREAKING CHANGE:` footer included, and only the first `Security:` footer is shown. It is shown only for a commit listed under `Security`, so it is not shown for a breaking commit, which is listed under Breaking Changes with its breaking description; the rest of the body is not printed. A `Security:` footer is enough on its own: the author says the commit belongs under `Security`, with or without a reason and with or without an advisory id. A commit that does not say why is still listed, and the reader cannot tell why it was accepted.

### Advisory templates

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

### Dependencies

`Dependencies` is published the same way, for the `dependency` type. A configuration file written before the group existed keeps its `dependency` type where the file puts it, and gets the group because the scopes below are set by default. Use `--remove-groups dependencies` to leave it out.

The `dependency-scopes` of the configuration file name the commit scopes that mark a dependency update, matched in any case: with `dependency-scopes = ["deps"]`, `fix(deps): update rust crate clap to 4.6.7` and `chore(deps): lock file maintenance` are listed under `Dependencies` whatever their type. The list is `deps` and `deps-dev` by default, which are the scopes Renovate and Dependabot write, so the updates are listed under `Dependencies` without a line of configuration. A list in the file replaces the default one, and `dependency-scopes = []` chooses no group: the updates stay where their type puts them. A commit whose scope is `deps` but is not an update, such as `fix(deps): handle the deps module`, is listed there too, so name your own scopes, or set the empty list, for a project with such a module. Scope names are trimmed, and a blank one is ignored. When `Dependencies` is not published (`--remove-groups dependencies`) the commit stays in its own group.

The updates under `Dependencies` are listed once per release, because Renovate and Dependabot open a pull request for each new version of a crate. With `dependency-scopes = ["deps"]`, a release with `fix(deps): update rust crate clap to 4.6.6`, `fix(deps): update rust crate uuid to 1.29.0` and `fix(deps): update rust crate clap to 4.6.7` has one entry, `Updated dependencies: clap 4.6.7, uuid 1.29.0`: each crate once, at the version of its newest commit, which is the first in the order of the commits and so not always the highest version. The `dependency-collapse` of the configuration file lists the regular expressions that recognise an update in the subject of a commit. Each has a group named `crate`, and may have one named `version`; the first that matches decides, and a subject that matches none is listed as it is. The defaults recognise Renovate (`update rust crate clap to 4.6.7`), Dependabot (`bump clap from 4.6.6 to 4.6.7`) and `lock file maintenance`, in any case, with a gitmoji, as a symbol or a `:shortcode:`, before the type and the suffix of a squash merge (`(#123)`), of Renovate (`- autoclosed`) or of Dependabot (`in /dir`). A pattern reads the subject as it is listed, gitmoji included, and a match with an empty `crate` is ignored. A list in the file replaces the defaults, and an empty list lists every update. A release with only one crate keeps the subject of its newest commit. With summary counts on, `Dependencies` still counts the commits, so the line stands for all of them. Only the entries under `Dependencies` are combined, so a breaking update, or one that names an advisory, keeps its own entry, and the intermediate versions stay in the git history.

### Deprecated and removed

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

### Gitmoji

A commit message may start with a gitmoji, before the type, as `✨ feat: add the export command` does. The prefix is optional, and it is ignored when the commit is placed: the type decides the heading, so that commit is listed under `Added`, as `feat: add the export command` is.

The prefix is one or more gitmoji, each a Unicode emoji or symbol (`✨`, `♻️`), a keycap such as `1️⃣`, or a `:shortcode:` (`:bug:`), and each followed by a space. The type that comes after it is not case-sensitive. A symbol or a shortcode with no space after it is not a gitmoji, so `✨feat: add a flag` is not a Conventional Commit.

An entry keeps its gitmoji, whatever `--entry-prefix` says: that option drops the `type(scope):` and nothing before it. A commit with a gitmoji and no type, such as `🐛 add a thing with no type`, is not a Conventional Commit, so it is left out, or listed as it is under Miscellaneous with `--include-unrecognised-commits`.

With these commits, the first of them tagged `v1.0.0`:

```text
chore: start
✨ feat: add the export command
:bug: fix(cache): stop the cache growing
♻️ refactor: tidy the export code
🐛 add a thing with no type
```

`gen-changelog generate --next-version 1.1.0` writes:

```markdown
## [1.1.0] - 2026-12-30

### Added

 - ✨ feat: add the export command

### Fixed

 - :bug: fix(cache): stop the cache growing

### Changed

 - ♻️ refactor: tidy the export code
```

and `gen-changelog generate --next-version 1.1.0 --entry-prefix none --include-unrecognised-commits` writes:

```markdown
## [1.1.0] - 2026-12-30

### Added

 - ✨ add the export command

### Fixed

 - :bug: stop the cache growing

### Changed

 - ♻️ tidy the export code

### Miscellaneous

 - 🐛 add a thing with no type
```

### Entry prefix

An entry is the subject of its commit as written, so it keeps its type and scope under a heading that already names the type: `fix(cli): add a flag` under `Fixed`. The `entry-prefix` of the configuration file, or `--entry-prefix` on the command line, chooses what an entry shows: `full`, the default, is the subject as written; `scope` drops the type and keeps the scope, `cli: add a flag`; `none` shows the description only, `add a flag`. The option on the command line overrides the file, and a value that is not one of the three stops the run with an error that names them. A gitmoji stays, and a commit that is not a Conventional Commit is listed as it is. The entries under Breaking Changes and Miscellaneous always keep the full subject, because those headings do not name a type: the `!` is the point of a breaking entry, and the type is the only hint of what an unrecognised commit such as `wip(cli): half done` was. The reason of a `Security:` footer prints under its entry whatever the setting, and the patterns of `dependency-collapse` still read the subject as written, so a setting of `none` does not change what they recognise. Under `none` two entries of a release can read the same when only their scope told them apart, and `scope` keeps that.

## Configuration

Gen-changelog CLI uses a TOML configuration file to customize its behaviour. The default configuration file is `gen-changelog.toml` in your project root.

To generate a configuration file with default settings and helpful comments:

```bash
gen-changelog config --save
```

Saving the same configuration twice writes the same file, so a saved file compares cleanly in a diff. The `[groups.<Name>]` tables follow the order of `[headings]`, then the remaining groups come by name, and the types of a group are sorted.

A file needs only the keys you change; the others keep their defaults. This one makes entries show their scope and no type, lists the commits whose type no group lists, and adds a scope to the ones that mark a dependency update:

```toml
entry-prefix = "scope"
include-unrecognised-commits = true
dependency-scopes = ["deps", "deps-dev", "cargo"]
```

The keys, and where each is described:

- `dependency-scopes` and `dependency-collapse`: under Dependencies.
- `advisory-templates`: under Advisory templates.
- `entry-prefix`: under Entry prefix.
- `include-unrecognised-commits`: under Types and groups.
- `include-merge-commits`: lists the merge commits, which are left out by default. A merge commit whose subject is not a Conventional Commit is listed only when `include-unrecognised-commits` is set too. On the command line it is `--include-merge-commits`.
- `display-sections`: how many sections (level 2 headings) to write, `"all"`, `"one"` or a number. On the command line it is `--releases`.
- `[headings]`: a number for each group. A release lists only the groups it names, in that order, so a group that is left out is not listed even when it has commits. Breaking Changes is the exception: it is listed first whenever there is a breaking commit.
- the `[groups.<Name>]` tables: under Types and groups.

## Packages

With `--package <PACKAGE>` the releases are the tags named `<PACKAGE>-v<VERSION>`, so the `v<VERSION>` tags of the workspace and of other packages do not add releases, and the change log lists only the commits that relate to the package.

A commit relates to the package when any of these is true:

- it changes a file under the package's directory;
- its subject is an update of a crate the package lists, such as `fix(deps): update rust crate serde to 1.0.200`;
- it changes the crates the package resolves to in the workspace `Cargo.lock`.

The last rule covers the dependency changes that touch neither the package's directory nor the wording above, because a member usually inherits its versions from the workspace manifest: a lock file maintenance commit, a bump worded in another way, or a bump of a crate that a dependency of the package uses. The crates are read from the lock file on each side of the commit, as the package's dependencies, their dependencies and so on, including its development and build dependencies. The commit relates to the package when one of those crates is added, removed or has another version. A bump that reaches only another package, or that only changes a workspace member's own version, such as a release, does not relate to this one. A commit that changes the same crate for several packages appears in each of their change logs.

Without a `Cargo.lock` in the repository, a commit that changes `[workspace.dependencies]` in the workspace `Cargo.toml` relates to every package, as the only record of a change in the dependencies a member inherits. With a lock file, only a change to the lock file relates a dependency change: a commit that edits `[workspace.dependencies]` and leaves the lock alone does not, and the commit that locks the change does. A lock file or manifest that cannot be read has its changes treated the same way, with a warning.

Releases tagged `v<VERSION>` before the package's first own tag are kept, so a package that moved from workspace tags to its own tags keeps its earlier history. The rule is by version number: a `v<VERSION>` tag is an earlier release when its version is lower than the package's first own tag. A package added to a workspace later, at a higher version than the workspace's earlier releases, has no commits in those releases, so they have no section, and no link, in its change log. A package with no tag of its own gets no releases.

Whether the `v<VERSION>` releases before a package's first own tag are the package's cannot be told from the repository. A package whose directory was adopted late, such as a crate that moved into a workspace, made them when its files were elsewhere, so no commit of theirs relates to the package. Pass `--keep-earlier-releases` to give each of those releases its heading, with `No notable changes.`, and its link. The releases tagged by the package itself are always written.

## Yanked releases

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

## The output and its limits

The change log is the log of your commits in the layout of [Keep a Changelog](https://keepachangelog.com/en/1.1.0/): a section for each release, with its link, and the changes under the headings of the standard. The standard asks for a change log written for people. The tool gives you its layout, and the words are the words of your commits.

- An entry is the subject of its commit, as written. The tool does not reword it, so a change log reads as well as the commit subjects do. `--entry-prefix` drops the `type(scope):` and nothing more.
- Each commit is one entry. The updates under `Dependencies` are the exception: they are listed once per release, each crate at its newest version.
- The entries come from the commits of the git repository. The configuration file, `yanked.toml` and, for a package, the `Cargo.lock` and the manifests decide what is listed and how it is marked, but the tool does not read the pull requests, the issues or the release notes that a commit refers to.
- A commit that is not a Conventional Commit, a commit whose type no group lists, and a merge commit are left out unless you ask for them, with `--include-unrecognised-commits` and `--include-merge-commits`.
- The groups that are not published, such as `Documentation` and `Chore`, are left out too, until you publish them.
