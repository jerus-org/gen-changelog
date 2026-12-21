<!-- LTex: Enabled=false -->
# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/) and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.15] - 2026-12-21

Summary: Added[1], Changed[1], Documentation[1], Fixed[10], Testing[1]

### Added

 - feat: list unrecognised commits on request

### Fixed

 - fix(package): keep releases before package tags
 - fix(cli): publish Security by default
 - fix(cli): show warnings by default
 - fix(links): link the new version of --next-version
 - fix(docs): make the README examples work
 - fix(release): write the crate change log
 - fix: link releases to the tags they came from
 - fix: match commit types case-insensitively
 - fix: write the change log without a GitHub remote
 - fix: parse descriptions that contain colons

### Changed

 - refactor: remove dead code and warn on new

## [0.1.14] - 2026-12-18

Summary: Added[1], Changed[1], Chore[1], Fixed[10]

### Added

 - feat: list breaking changes first

### Fixed

 - fix(deps): update rust crate jiff to 1.1.1
 - fix(deps): update rust crate rstest to 0.29.1
 - fix(deps): update rust crate env_logger to 0.11.13
 - fix(deps): update rust crate url to 2.5.9
 - fix(deps): update rust crate toml to 1.2.3
 - fix(deps): update rust crate rstest to 0.29.0
 - fix(deps): update rust crate uuid to 1.29.3
 - fix(deps): update rust crate log to 0.4.35
 - fix(deps): update rust crate env_logger to 0.11.12
 - fix(deps): update rust crate clap to 4.6.10

### Changed

 - refactor: use jiff not chrono for tag dates

## [0.1.13] - 2026-10-25

Summary: Chore[1], Fixed[14]

### Fixed

 - fix(deps): update rust crate rstest to 0.28.0
 - fix(deps): update rust crate toml to 1.1.8
 - fix(deps): update rust crate thiserror to 2.0.21
 - fix(deps): update rust crate serde_json to 1.0.154
 - fix(deps): update rust crate lazy-regex to 3.6.2
 - fix(deps): update rust crate clap to 4.6.7
 - fix(deps): update rust crate cargo_toml to 1.0.1
 - fix(deps): update rust crate uuid to 1.29.0
 - fix(deps): update rust crate uuid to 1.25.0
 - fix(deps): update rust crate toml to 1.1.4
 - fix(deps): update rust crate thiserror to 2.0.20
 - fix(deps): update rust crate log to 0.4.34
 - fix(deps): update rust crate lazy-regex to 3.6.1
 - fix(deps): update rust crate clap to 4.6.6

## [0.1.12] - 2026-07-24

Summary: Chore[1], Fixed[2]

### Fixed

 - fix(deps): update rust crate trycmd to 1.2.1
 - fix(deps): update rust crate clap to 4.6.4

## [0.1.11] - 2026-07-21

Summary: Chore[1], Fixed[1]

### Fixed

 - fix: anchor package changelog path to repo root

## [0.1.10] - 2026-07-21

Summary: Chore[1], Fixed[6], Testing[1]

### Fixed

 - fix(deps): update rust crate uuid to 1.24.0
 - fix(deps): update rust crate toml to 1.1.3
 - fix(deps): update rust crate thiserror to 2.0.19
 - fix(deps): update rust crate clap to 4.6.3
 - fix: drop redundant borrow in panic! arg
 - fix: scope release tags to package family

## [0.1.9] - 2026-06-30

Summary: Chore[1], Fixed[12]

### Fixed

 - fix(deps): update rust crate cargo_toml to v1
 - fix(deps): update rust crate env_logger to 0.11.11
 - fix(deps): update rust crate uuid to 1.23.4
 - fix(deps): update rust crate log to 0.4.33
 - fix(deps): update rust crate snapbox to 1.2.2
 - fix: adapt to git2 0.21 breaking changes
 - fix(deps): update rust crate serde_json to 1.0.150
 - fix(deps): update rust crate uuid to 1.23.1
 - fix(deps): update rust crate toml to 1.1.2
 - fix(deps): update rust crate snapbox to 1.2.1
 - fix(deps): update rust crate semver to 1.0.28
 - fix(deps): update rust crate clap to 4.6.1

## [0.1.8] - 2026-03-28

Summary: Chore[1], Fixed[12]

### Fixed

 - fix(deps): update rust crate uuid to 1.23.0
 - fix(deps): update rust crate toml to 1.1.0
 - fix(deps): update rust crate tempfile to 3.27.0
 - fix(deps): update rust crate clap to 4.6.0
 - fix(deps): update rust crate env_logger to 0.11.10
 - fix(deps): update rust crate lazy-regex to 3.6.0
 - fix(deps): update rust crate toml to 1.0.3
 - fix(deps): update rust crate env_logger to 0.11.9
 - fix(deps): update rust crate criterion to 0.8.2
 - fix(deps): update rust crate clap to 4.5.60
 - fix(deps): update rust crate uuid to 1.21.0
 - fix(deps): update rust crate tempfile to 3.25.0

## [0.1.7] - 2026-02-26

Summary: Chore[1]

## [0.1.6] - 2026-02-21

Summary: Added[3], Changed[6], Chore[2], Fixed[24]

### Added

 - feat: add cargo-binstall release pipeline
 - feat: exclude merge commits from changelog
 - ✨ feat(package): add commit relation detection to RustPackage

### Fixed

 - fix(ci): correct release ordering and SSH push for binstall key integrity
 - fix(ci): use | delimiter in sed to handle / in pubkey
 - fix: move docs into crate and restore README rebuild
 - fix: include docs/lib.md in cargo package
 - fix(release): remove non-existent src/lib.rs from replacements
 - fix(deps): update rust crate toml to v1
 - fix(deps): update rust crate uuid to 1.20.0
 - fix(deps): update rust crate git2 to 0.20.4
 - fix(deps): update rust crate clap to 4.5.56
 - fix(deps): update rust crate thiserror to 2.0.18
 - fix: mark doc tests requiring git repo as ignored
 - fix(deps): update rust crate uuid to 1.19.0
 - fix(deps): update rust crate tempfile to 3.24.0
 - fix(deps): update rust crate lazy-regex to 3.5.1
 - fix(deps): update rust crate criterion to 0.8.1
 - fix(deps): update rust crate url to 2.5.8
 - fix(deps): update rust crate trycmd to 0.15.11
 - fix(deps): update rust crate toml to 0.9.11
 - fix(deps): update rust crate thiserror to 2.0.17
 - fix(deps): update rust crate snapbox to 0.6.24
 - fix(deps): update rust crate semver to 1.0.27
 - fix(deps): update rust crate log to 0.4.29
 - fix(deps): update rust crate git2 to 0.20.3
 - fix(deps): update rust crate clap to 4.5.54

### Changed

 - ♻️ refactor(gen-changelog): reorganize source files structure
 - ♻️ refactor(gen-changelog): remove unnecessary package argument
 - ♻️ refactor(package): enhance logging in package relation check
 - ♻️ refactor(change_log): integrate RustPackage for commit filtering
 - ♻️ refactor(package): restructure Cargo handling
 - refactor: convert to workspace structure

[Unreleased]: https://github.com/jerus-org/gen-changelog/compare/v0.1.14...HEAD
[0.1.14]: https://github.com/jerus-org/gen-changelog/compare/v0.1.13...v0.1.14
[0.1.13]: https://github.com/jerus-org/gen-changelog/compare/v0.1.12...v0.1.13
[0.1.12]: https://github.com/jerus-org/gen-changelog/compare/v0.1.11...v0.1.12
[0.1.11]: https://github.com/jerus-org/gen-changelog/compare/v0.1.10...v0.1.11
[0.1.10]: https://github.com/jerus-org/gen-changelog/compare/v0.1.9...v0.1.10
[0.1.9]: https://github.com/jerus-org/gen-changelog/compare/v0.1.8...v0.1.9
[0.1.8]: https://github.com/jerus-org/gen-changelog/compare/v0.1.7...v0.1.8
[0.1.7]: https://github.com/jerus-org/gen-changelog/compare/v0.1.6...v0.1.7
[0.1.6]: https://github.com/jerus-org/gen-changelog/releases/tag/v0.1.6

