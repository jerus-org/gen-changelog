![Gen-changelog — Generate a change log based on the git commits compatible with keep-a-changelog and using conventional commits to categorise commits][splash]

[splash]: https://raw.githubusercontent.com/jerus-org/gen-changelog/main/assets/splash2.svg

[![Rust 1.89+][version-badge]][version-url]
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
[version-badge]: https://img.shields.io/badge/rust-1.89+-orange.svg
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
