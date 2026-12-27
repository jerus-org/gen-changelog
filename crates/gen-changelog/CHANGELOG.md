<!-- LTex: Enabled=false -->
# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.3.1] - 2026-12-27

No notable changes.

## [0.3.0] - 2026-12-26

Summary: Breaking Changes[6], Added[2], Changed[2], Dependencies[2], Fixed[2]

### Breaking Changes

 - fix!: read the Security footer in the footer block
   a Security: line that is not in the footer block no
   longer lists the commit under Security, including one typed directly
   under a line of prose with no blank line before it. Put a blank line
   before the footer.
 - feat!: list Removed and Deprecated footers
   the Deprecated and Removed groups are published by
   default, so a commit of the deprecated or removed type is now listed,
   and a saved file that holds either group unpublished now publishes it.
   Use --remove-groups to discard one.
 - feat!: make deps and deps-dev the default scopes
   a commit with the scope deps or deps-dev is listed
   under Dependencies by default, whatever its type; set
   dependency-scopes = [] to keep the updates where their type puts them.
 - feat!: list dependency updates once per crate
   Error has a new variant, InvalidCollapsePattern, so
   code that matches Error without a catch-all arm must handle it, and the
   updates under Dependencies are one line by default.
 - feat!: list dependency updates under Dependencies
   the default dependency type is listed under
   Dependencies, not Security, and a Security: footer lists a commit under
   Security whatever its scope.
 - feat!: list advisory commits under Security
   Error has a new variant, InvalidAdvisoryTemplate, so
   code that matches Error without a catch-all arm must handle it.

### Added

 - feat: choose how much of the prefix an entry shows
 - feat: show the reason of a Security footer

### Fixed

 - fix: write the saved configuration in a fixed order
 - fix: let chore follow the groups mapping

### Changed

 - refactor: name the method in Group::cc_types
 - refactor: use a method path for the template copy

### Dependencies

 - Updated dependencies: uuid 1.30.0, thiserror 2.0.24

## [0.2.0] - 2026-12-23

Summary: Breaking Changes[1], Added[1], Fixed[4]

### Breaking Changes

 - fix!: relate lock file changes to a package
   RustPackage has a new public field, name, so code that
   builds it with a struct literal must set it.

### Added

 - feat: mark yanked releases in the change log

### Fixed

 - fix: group dependency commits by their type
 - fix: number new headings after the highest key
 - fix: derive audit ignores from deny.toml
 - fix: keep every release's section and its link

## [0.1.16] - 2026-12-21

Summary: Dependencies[1], Fixed[7]

### Fixed

 - fix(tags): recognise 10+ majors and pre-release hyphens
 - fix(cli): require a semantic next version
 - fix(summary): count only the groups listed
 - fix(header): link Keep a Changelog 1.1.0
 - fix(tags): date lightweight tags by their commit
 - fix(sections): keep releases with no listed commits
 - fix(release): fail when versions are lost

### Dependencies

 - fix(deps): update rust crate git2 to 0.22.0

## [0.1.15] - 2026-12-21

Summary: Added[1], Changed[1], Fixed[10]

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

Summary: Added[1], Dependencies[10], Security[1]

### Added

 - feat: list breaking changes first

### Security

 - refactor: use jiff not chrono for tag dates

### Dependencies

 - Updated dependencies: jiff 1.1.1, rstest 0.29.1, env_logger 0.11.13, url 2.5.9, toml 1.2.3, uuid 1.29.3, log 0.4.35, clap 4.6.10

## [0.1.13] - 2026-10-25

Summary: Dependencies[14]

### Dependencies

 - Updated dependencies: rstest 0.28.0, toml 1.1.8, thiserror 2.0.21, serde_json 1.0.154, lazy-regex 3.6.2, clap 4.6.7, cargo_toml 1.0.1, uuid 1.29.0, log 0.4.34

## [0.1.12] - 2026-07-24

Summary: Dependencies[2]

### Dependencies

 - Updated dependencies: trycmd 1.2.1, clap 4.6.4

## [0.1.11] - 2026-07-21

Summary: Fixed[1]

### Fixed

 - fix: anchor package changelog path to repo root

## [0.1.10] - 2026-07-21

Summary: Dependencies[4], Fixed[2]

### Fixed

 - fix: drop redundant borrow in panic! arg
 - fix: scope release tags to package family

### Dependencies

 - Updated dependencies: uuid 1.24.0, toml 1.1.3, thiserror 2.0.19, clap 4.6.3

## [0.1.9] - 2026-06-30

Summary: Dependencies[11], Fixed[1]

### Fixed

 - fix: adapt to git2 0.21 breaking changes

### Dependencies

 - Updated dependencies: cargo_toml 1, env_logger 0.11.11, uuid 1.23.4, log 0.4.33, snapbox 1.2.2, serde_json 1.0.150, toml 1.1.2, semver 1.0.28, clap 4.6.1

## [0.1.8] - 2026-03-28

Summary: Dependencies[12]

### Dependencies

 - Updated dependencies: uuid 1.23.0, toml 1.1.0, tempfile 3.27.0, clap 4.6.0, env_logger 0.11.10, lazy-regex 3.6.0, criterion 0.8.2

## [0.1.7] - 2026-02-26

No notable changes.

## [0.1.6] - 2026-02-21

No notable changes.

## [0.1.5] - 2026-02-21

Summary: Added[3], Changed[6], Dependencies[5], Fixed[6]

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
 - fix: mark doc tests requiring git repo as ignored

### Changed

 - ♻️ refactor(gen-changelog): reorganize source files structure
 - ♻️ refactor(gen-changelog): remove unnecessary package argument
 - ♻️ refactor(package): enhance logging in package relation check
 - ♻️ refactor(change_log): integrate RustPackage for commit filtering
 - ♻️ refactor(package): restructure Cargo handling
 - refactor: convert to workspace structure

### Dependencies

 - Updated dependencies: toml 1, uuid 1.20.0, git2 0.20.4, clap 4.5.56, thiserror 2.0.18

## [0.1.4] - 2026-01-11

Summary: Dependencies[13]

### Dependencies

 - Updated dependencies: uuid 1.19.0, tempfile 3.24.0, lazy-regex 3.5.1, criterion 0.8.1, url 2.5.8, trycmd 0.15.11, toml 0.9.11, thiserror 2.0.17, snapbox 0.6.24, semver 1.0.27, log 0.4.29, git2 0.20.3, clap 4.5.54

## [0.1.3] - 2025-09-28

No notable changes.

## [0.1.2] - 2025-09-26

No notable changes.

## [0.1.1] - 2025-09-26

No notable changes.

## [0.1.0] - 2025-09-16

No notable changes.

## [0.0.8] - 2025-09-12

No notable changes.

## [0.0.7] - 2025-09-11

No notable changes.

## [0.0.6] - 2025-09-09

No notable changes.

## [0.0.5] - 2025-09-09

No notable changes.

## [0.0.4] - 2025-09-09

No notable changes.

## [0.0.3] - 2025-09-09

No notable changes.

## [0.0.2] - 2025-09-09

No notable changes.

## [0.0.1] - 2025-09-08

No notable changes.

## [0.0.0] - 2025-08-22

No notable changes.

[0.3.1]: https://github.com/jerus-org/gen-changelog/compare/gen-changelog-v0.3.0...gen-changelog-v0.3.1
[0.3.0]: https://github.com/jerus-org/gen-changelog/compare/gen-changelog-v0.2.0...gen-changelog-v0.3.0
[0.2.0]: https://github.com/jerus-org/gen-changelog/compare/gen-changelog-v0.1.16...gen-changelog-v0.2.0
[0.1.16]: https://github.com/jerus-org/gen-changelog/compare/gen-changelog-v0.1.15...gen-changelog-v0.1.16
[0.1.15]: https://github.com/jerus-org/gen-changelog/compare/gen-changelog-v0.1.14...gen-changelog-v0.1.15
[0.1.14]: https://github.com/jerus-org/gen-changelog/compare/gen-changelog-v0.1.13...gen-changelog-v0.1.14
[0.1.13]: https://github.com/jerus-org/gen-changelog/compare/gen-changelog-v0.1.12...gen-changelog-v0.1.13
[0.1.12]: https://github.com/jerus-org/gen-changelog/compare/gen-changelog-v0.1.11...gen-changelog-v0.1.12
[0.1.11]: https://github.com/jerus-org/gen-changelog/compare/gen-changelog-v0.1.10...gen-changelog-v0.1.11
[0.1.10]: https://github.com/jerus-org/gen-changelog/compare/gen-changelog-v0.1.9...gen-changelog-v0.1.10
[0.1.9]: https://github.com/jerus-org/gen-changelog/compare/gen-changelog-v0.1.8...gen-changelog-v0.1.9
[0.1.8]: https://github.com/jerus-org/gen-changelog/compare/gen-changelog-v0.1.7...gen-changelog-v0.1.8
[0.1.7]: https://github.com/jerus-org/gen-changelog/compare/gen-changelog-v0.1.6...gen-changelog-v0.1.7
[0.1.6]: https://github.com/jerus-org/gen-changelog/compare/v0.1.5...gen-changelog-v0.1.6
[0.1.5]: https://github.com/jerus-org/gen-changelog/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/jerus-org/gen-changelog/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/jerus-org/gen-changelog/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/jerus-org/gen-changelog/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/jerus-org/gen-changelog/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/jerus-org/gen-changelog/compare/v0.0.8...v0.1.0
[0.0.8]: https://github.com/jerus-org/gen-changelog/compare/v0.0.7...v0.0.8
[0.0.7]: https://github.com/jerus-org/gen-changelog/compare/v0.0.6...v0.0.7
[0.0.6]: https://github.com/jerus-org/gen-changelog/compare/v0.0.5...v0.0.6
[0.0.5]: https://github.com/jerus-org/gen-changelog/compare/v0.0.4...v0.0.5
[0.0.4]: https://github.com/jerus-org/gen-changelog/compare/v0.0.3...v0.0.4
[0.0.3]: https://github.com/jerus-org/gen-changelog/compare/v0.0.2...v0.0.3
[0.0.2]: https://github.com/jerus-org/gen-changelog/compare/v0.0.1...v0.0.2
[0.0.1]: https://github.com/jerus-org/gen-changelog/compare/v0.0.0...v0.0.1
[0.0.0]: https://github.com/jerus-org/gen-changelog/releases/tag/v0.0.0

