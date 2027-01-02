![Gen-changelog — Generate a change log based on the git commits compatible with keep-a-changelog and using conventional commits to categorise commits][splash]

[splash]: https://raw.githubusercontent.com/jerus-org/gen-changelog/main/assets/splash.svg

[![Rust 1.89+][version-badge]][version-url]
[![circleci-badge]][circleci-url]
[![Crates.io][crates-badge]][crates-url]
[![MIT licensed][mit-badge]][mit-url]
[![APACHE licensed][apache-badge]][apache-url]
[![BuyMeaCoffee][bmac-badge]][bmac-url]
[![GitHubSponsors][ghub-badge]][ghub-url]

[crates-badge]: https://img.shields.io/crates/v/gen-changelog.svg
[crates-url]: https://crates.io/crates/gen-changelog
[mit-badge]: https://img.shields.io/badge/license-MIT-blue.svg
[mit-url]: https://github.com/jerus-org/gen-changelog/blob/main/LICENSE-MIT
[apache-badge]: https://img.shields.io/badge/license-APACHE-blue.svg
[apache-url]: https://github.com/jerus-org/gen-changelog/blob/main/LICENSE-APACHE
[circleci-badge]: https://dl.circleci.com/status-badge/img/gh/jerus-org/gen-changelog/tree/main.svg?style=svg
[circleci-url]: https://dl.circleci.com/status-badge/redirect/gh/jerus-org/gen-changelog/tree/main
[version-badge]: https://img.shields.io/badge/rust-1.89+-orange.svg
[version-url]: https://www.rust-lang.org
[bmac-badge]: https://badgen.net/badge/icon/buymeacoffee?color=yellow&icon=buymeacoffee&label
[bmac-url]: https://buymeacoffee.com/jerusdp
[ghub-badge]: https://img.shields.io/badge/sponsor-30363D?logo=GitHub-Sponsors&logoColor=#white
[ghub-url]: https://github.com/sponsors/jerusdp

# Gen-changelog

**Gen-changelog** is a command-line tool that writes the change log of a git repository, or of one package in it. It reads the commit history, sorts the [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) into groups, and writes them in the [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) layout, one section for each release.

There is a library target too, but only so that the tool, its tests and its benchmarks share code. It has no stability promise: this crate is the command-line tool.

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

- [The guide](https://github.com/jerus-org/gen-changelog/blob/main/crates/gen-changelog/docs/guide.md): how the tool decides what to list, and how to change that.
- [Which heading, and how to get it](https://github.com/jerus-org/gen-changelog/blob/main/crates/gen-changelog/docs/guide.md#which-heading-and-how-to-get-it): what to write in a commit to have it listed under each heading.
- [Commit conventions](https://github.com/jerus-org/gen-changelog/blob/main/crates/gen-changelog/docs/guide.md#commit-conventions): which types there are and where each is listed.
- [Gitmoji](https://github.com/jerus-org/gen-changelog/blob/main/crates/gen-changelog/docs/guide.md#gitmoji): the optional prefix before the type.
- [The configuration file](https://github.com/jerus-org/gen-changelog/blob/main/crates/gen-changelog/docs/guide.md#configuration).
- [Packages](https://github.com/jerus-org/gen-changelog/blob/main/crates/gen-changelog/docs/guide.md#packages): a change log for one crate of a workspace.
- [Yanked releases](https://github.com/jerus-org/gen-changelog/blob/main/crates/gen-changelog/docs/guide.md#yanked-releases).
- [The output and its limits](https://github.com/jerus-org/gen-changelog/blob/main/crates/gen-changelog/docs/guide.md#the-output-and-its-limits).
- [The command reference](https://github.com/jerus-org/gen-changelog/blob/main/crates/gen-changelog/docs/reference.md): every command and option.
- [The change log of this crate](https://github.com/jerus-org/gen-changelog/blob/main/crates/gen-changelog/CHANGELOG.md).

## License

 Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/jerus-org/gen-changelog/blob/main/LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](https://github.com/jerus-org/gen-changelog/blob/main/LICENSE-MIT) or <http://opensource.org/licenses/MIT>)
 at your option.

## Contribution

How a change gets in is in [CONTRIBUTING.md](https://github.com/jerus-org/gen-changelog/blob/main/CONTRIBUTING.md), and how to report a vulnerability is in [SECURITY.md](https://github.com/jerus-org/gen-changelog/blob/main/SECURITY.md).

 Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
