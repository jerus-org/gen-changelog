
## Install

```bash
cargo install gen-changelog
```

`cargo binstall gen-changelog` downloads the prebuilt binary from the release on GitHub when there is one for your platform, and builds from source when there is not. Each release archive is published with a signature.

## Quick start

Run it in a git repository that has at least one commit:

```bash
gen-changelog generate
```

That writes `CHANGELOG.md`, one section for each release the tags mark. To list the commits since the last tag as the next release, give its version:

```bash
gen-changelog generate --next-version 1.3.0
```

With the commits below, tagged `v1.2.0` at the first one:

```text
feat: add the export command
fix: stop the cache growing without limit
feat: add a --json flag to export
fix(deps): update rust crate serde to 1.0.200
fix(deps): update rust crate clap to 4.5.4
docs: describe the export formats
feat!: rename export --out to --output
```

the new section reads:

```markdown
## [1.3.0] - 2026-12-28

### Breaking Changes

 - feat!: rename export --out to --output
   the --out flag is gone; use --output

### Added

 - feat: add a --json flag to export

### Fixed

 - fix: stop the cache growing without limit

### Dependencies

 - Updated dependencies: clap 4.5.4, serde 1.0.200
```

The last commit had a `BREAKING CHANGE:` footer. The `docs` commit is left out, because the default settings do not publish that type.

## What to expect

The entries are your commit messages, grouped and ordered, not rewritten. [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) asks for a change log written for people. This tool follows its layout, and the words are as good as the commits you write.

- A type decides the group: `feat` is Added, `fix` is Fixed, and so on. Breaking changes are listed first, whatever their type.
- Dependency updates are one line for each release, naming each crate once at its newest version.
- The configuration file, `gen-changelog.toml`, changes the groups, the types and the entry layout.

## Where next

- [The guide](https://github.com/jerus-org/gen-changelog/blob/main/crates/gen-changelog/docs/main.md): every command and option.
- [Conventional commit support](https://github.com/jerus-org/gen-changelog/blob/main/crates/gen-changelog/docs/main.md#conventional-commit-support): which types there are and where each is listed.
- [The configuration file](https://github.com/jerus-org/gen-changelog/blob/main/crates/gen-changelog/docs/main.md#configuration-file).
- [Packages](https://github.com/jerus-org/gen-changelog/blob/main/crates/gen-changelog/docs/main.md#packages): a change log for one crate of a workspace.
- [Yanked releases](https://github.com/jerus-org/gen-changelog/blob/main/crates/gen-changelog/docs/main.md#yanked-releases).
- [The change log of this crate](https://github.com/jerus-org/gen-changelog/blob/main/crates/gen-changelog/CHANGELOG.md).
