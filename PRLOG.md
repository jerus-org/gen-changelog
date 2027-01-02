<!-- LTex: Enabled=false -->
# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/)
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- docs-write the workspace README by hand(pr [#436])
- docs-restructure the crate README(pr [#439])
- docs-split the guide from the reference(pr [#442])
- docs-say that [headings] also chooses groups(pr [#443])
- docs-hide the library from the documentation(pr [#444])
- docs-make the clap text the source of option help(pr [#449])
- chore-remove files nothing builds or reads(pr [#450])
- docs-write the crate README by hand(pr [#451])
- docs-add SECURITY.md and CONTRIBUTING.md(pr [#452])
- test-skip release tooling tests in the package(pr [#458])
- ci-run check-readme.sh as repository_checks(pr [#459])
- ci-add a weekly external link check(pr [#461])

### Fixed

- deps: lock file maintenance(pr [#440])
- deps: update rust crate uuid to 1.30.1(pr [#447])
- deps: update rust crate serde_json to 1.0.158(pr [#445])
- deps: update rust crate thiserror to 2.0.28(pr [#446])
- deps: lock file maintenance(pr [#456])
- deps: update rust crate thiserror to 2.0.32(pr [#453])
- deps: update rust crate jiff to 1.2.0(pr [#454])
- deps: update dependency toolkit to v9(pr [#455])
- ci: use pipeline.trigger.type in the guard(pr [#462])

## [0.3.1] - 2026-12-27

### Changed

- chore-raise rust-version to 1.89(pr [#433])

### Fixed

- deps: update dependency toolkit to v8.1.4(pr [#431])

## [0.3.0] - 2026-12-26

### Added

- BREAKING: list advisory commits under Security(pr [#409])
- show the reason of a Security footer(pr [#414])
- BREAKING: list dependency updates under Dependencies(pr [#420])
- BREAKING: list dependency updates once per crate(pr [#422])
- choose how much of the prefix an entry shows(pr [#423])
- BREAKING: make deps and deps-dev the default scopes(pr [#424])
- BREAKING: list Removed and Deprecated footers(pr [#427])

### Fixed

- deps: update dependency toolkit to v8.1.3(pr [#413])
- deps: update rust crate thiserror to 2.0.24(pr [#410])
- deps: update rust crate uuid to 1.30.0(pr [#411])
- deps: lock file maintenance(pr [#412])
- let chore follow the groups mapping(pr [#419])
- write the saved configuration in a fixed order(pr [#426])
- BREAKING: read the Security footer in the footer block(pr [#430])

## [0.2.0] - 2026-12-23

### Added

- mark yanked releases in the change log(pr [#403])

### Changed

- test-stop asserting on wall-clock time(pr [#407])

### Fixed

- keep every release section and its link(pr [#397])
- derive audit ignores from deny.toml(pr [#398])
- number new headings after the highest key(pr [#399])
- group dependency commits by their type(pr [#402])
- BREAKING: relate lock file changes to a package(pr [#406])

## [0.1.15] - 2026-12-21

### Fixed

- release: fail when versions are lost(pr [#381])
- sections: keep releases with no listed commits(pr [#383])
- tags: date lightweight tags by their commit(pr [#384])
- header: link Keep a Changelog 1.1.0(pr [#385])
- summary: count only the groups listed(pr [#386])
- cli: require a semantic next version(pr [#387])
- tags: recognise 10+ majors and pre-release hyphens(pr [#390])
- deps: lock file maintenance(pr [#394])
- deps: update dependency toolkit to v8.1.2(pr [#391])
- deps: update serde packages(pr [#392])
- deps: update rust crate git2 to 0.22.0(pr [#393])

## [0.1.14] - 2026-12-21

### Added

- list unrecognised commits on request(pr [#365])

### Changed

- refactor-remove dead code and warn on new(pr [#366])
- docs(cli)-match the CLI reference to the binary(pr [#373])

### Fixed

- parse descriptions that contain colons(pr [#360])
- write the change log without a GitHub remote(pr [#361])
- match commit types case-insensitively(pr [#362])
- link releases to the tags they came from(pr [#368])
- release: write the crate change log(pr [#370])
- docs: make the README examples work(pr [#375])
- links: link the new version of --next-version(pr [#376])
- cli: show warnings by default(pr [#377])
- package: keep releases before package tags(pr [#379])

## [0.1.13] - 2026-12-18

### Added

- list breaking changes first(pr [#335])

### Changed

- chore-add the verify-signatures policy(pr [#318])
- chore-turn on the verify-signatures hard stop(pr [#319])
- docs-add CLAUDE.md for agent sessions(pr [#325])
- refactor-use jiff not chrono for tag dates(pr [#326])

### Fixed

- deps: lock file maintenance(pr [#308])
- clear the cargo audit failures(pr [#317])
- deps: update dependency toolkit to v8.1.0(pr [#314])
- deps: update rust crate clap to 4.6.10(pr [#310])
- deps: update dependency toolkit to v8.1.1(pr [#322])
- deps: update rust crate env_logger to 0.11.12(pr [#311])
- deps: update rust crate log to 0.4.35(pr [#312])
- deps: update rust crate uuid to 1.29.3(pr [#313])
- deps: update rust crate rstest to 0.29.0(pr [#315])
- deps: update rust crate toml to 1.2.3(pr [#316])
- deps: update rust crate url to 2.5.9(pr [#323])
- deps: bump pin-project-lite to 0.2.19(pr [#327])
- deps: lock file maintenance(pr [#333])
- rename hyphenated workspace lint keys(pr [#336])
- deps: update rust crate env_logger to 0.11.13(pr [#330])
- deps: update rust crate rstest to 0.29.1(pr [#331])
- deps: update rust crate jiff to 1.1.1(pr [#332])

## [0.1.12] - 2026-10-25

### Changed

- chore-remove redundant toolkit/label job(pr [#288])

### Fixed

- deps: update dependency toolkit to v7(pr [#296])
- deps: lock file maintenance(pr [#289])
- deps: update rust crate clap to 4.6.6(pr [#290])
- deps: update rust crate lazy-regex to 3.6.1(pr [#291])
- deps: update rust crate log to 0.4.34(pr [#292])
- deps: update rust crate thiserror to 2.0.20(pr [#293])
- deps: update rust crate toml to 1.1.4(pr [#294])
- deps: update rust crate uuid to 1.25.0(pr [#295])
- deps: lock file maintenance(pr [#297])
- deps: update rust crate uuid to 1.29.0(pr [#306])
- deps: update rust crate cargo_toml to 1.0.1(pr [#298])
- deps: update rust crate clap to 4.6.7(pr [#299])
- deps: update rust crate lazy-regex to 3.6.2(pr [#300])
- deps: update rust crate serde_json to 1.0.154(pr [#301])
- deps: update rust crate thiserror to 2.0.21(pr [#302])
- deps: update rust crate toml to 1.1.8(pr [#303])
- deps: update dependency toolkit to v7.4.0(pr [#304])
- deps: update rust crate rstest to 0.28.0(pr [#305])
- deps: update dependency toolkit to v8(pr [#307])

## [0.1.11] - 2026-07-24

### Fixed

- deps: update rust crate clap to 4.6.4(pr [#286])
- deps: update rust crate trycmd to 1.2.1(pr [#287])

## [0.1.10] - 2026-07-21

### Fixed

- anchor package changelog path to repo root(pr [#285])

## [0.1.9] - 2026-07-21

### Changed

- test-stop tests writing into the crate dir(pr [#276])

### Fixed

- deps: bump crossbeam-epoch to 0.9.20 (RUSTSEC-2026-0204)(pr [#272])
- scope release tags to package family(pr [#275])
- drop redundant borrow in panic! arg(pr [#278])
- deps: update dependency toolkit to v6.6.2(pr [#277])
- deps: lock file maintenance(pr [#273])
- deps: update serde packages(pr [#283])
- deps: update rust crate clap to 4.6.3(pr [#279])
- deps: update rust crate thiserror to 2.0.19(pr [#280])
- deps: update rust crate toml to 1.1.3(pr [#281])
- deps: update rust crate uuid to 1.24.0(pr [#282])

## [0.1.8] - 2026-06-30

### Changed

- ci-run sonarcloud security on main(pr [#262])

### Fixed

- deps: update dependency toolkit to v6.2.0(pr [#259])
- deps: update rust crate clap to 4.6.1(pr [#254])
- deps: update rust crate semver to 1.0.28(pr [#255])
- deps: update rust crate snapbox to 1.2.1(pr [#256])
- deps: update rust crate toml to 1.1.2(pr [#257])
- deps: update rust crate uuid to 1.23.1(pr [#258])
- deps: update rust crate serde_json to 1.0.150(pr [#260])
- deps: update git2 packages to 0.21.0(pr [#261])
- deps: update dependency toolkit to v6.4.2(pr [#267])
- deps: update dependency toolkit to v6.5.0(pr [#271])
- deps: update rust crate snapbox to 1.2.2(pr [#263])
- deps: update rust crate chrono to 0.4.45(pr [#264])
- deps: update rust crate log to 0.4.33(pr [#265])
- deps: update rust crate uuid to 1.23.4(pr [#266])
- deps: update rust crate env_logger to 0.11.11(pr [#269])
- deps: update rust crate cargo_toml to v1(pr [#270])

## [0.1.7] - 2026-03-28

### Added

- use pcu checkout in update_prlog(pr [#239])

### Changed

- chore-use toolkit/update_prlog@4.6.0(pr [#240])
- chore-rolling builds, remove obsolete params, bump toolkit to 4.7.0(pr [#241])
- chore-update toolkit to 4.7.1(pr [#242])
- chore-migrate CI to circleci-toolkit 6.0.0(pr [#252])

### Fixed

- use container pcu in update_prlog(pr [#243])
- deps: update rust crate chrono to 0.4.44(pr [#226])
- deps: update rust crate clap to 4.5.60(pr [#227])
- deps: update rust crate env_logger to 0.11.9(pr [#229])
- deps: update rust crate toml to 1.0.3(pr [#230])
- deps: update rust crate tempfile to 3.25.0(pr [#232])
- deps: update rust crate uuid to 1.21.0(pr [#233])
- deps: update rust crate lazy-regex to 3.6.0(pr [#231])
- deps: update rust crate env_logger to 0.11.10(pr [#244])
- deps: update cli test tools to 1.2.0(pr [#245])
- deps: update rust crate clap to 4.6.0(pr [#247])
- deps: update rust crate tempfile to 3.27.0(pr [#248])
- deps: update rust crate toml to 1.1.0(pr [#249])
- deps: update rust crate uuid to 1.23.0(pr [#250])
- remove jq from tools verification(pr [#253])

## [0.1.6] - 2026-02-26

### Added

- replace inline jobs with toolkit jobs(pr [#235])

### Changed

- chore-remove redundant pcu runtime installs(pr [#238])

### Fixed

- deps: update dependency toolkit to v4.5.0(pr [#234])
- deps: update dependency toolkit to v4.5.1(pr [#236])
- deps: update dependency toolkit to v4.5.2(pr [#237])

## [0.1.5] - 2026-02-21

### Added

- add security improvements to CI(pr [#196])
- exclude merge commits from changelog(pr [#197])
- add cargo-binstall release pipeline(pr [#199])
- add release-prlog job for workspace release(pr [#204])
- ci: move post-merge work to update_prlog.yml(pr [#205])
- add AGENTS.md for Warp IDE guidance(pr [#215])
- calculate versions before approval gate(pr [#220])

### Changed

- chore-add deny.toml for cargo-deny(pr [#174])
- refactor-convert to workspace structure(pr [#175])
- 👷 ci(circleci)-update circleci-toolkit orb version(pr [#182])
- 👷 ci(circleci)-update CI workflow configuration(pr [#183])
- Fix/include-Cargo.lock-in--changelog-generation(pr [#184])
- 🔧 chore(dependencies)-update workspace dependencies(pr [#185])
- 👷 ci(circleci)-update config with branch filters and requirements(pr [#186])
- 👷 ci(circleci)-add dependency for main branch builds(pr [#188])
- 👷 ci(circleci): add post_merge_flag for conditional workflows(pr [#189])
- 👷 ci(circleci)-update pipeline flag for main branch(pr [#190])
- 👷 ci(circleci)-update workflow dependencies(pr [#191])
- ♻️ refactor(gen-changelog)-remove unnecessary package argument(pr [#192])
- ♻️ refactor(gen-changelog)-reorganize source files structure(pr [#193])
- 👷 ci(circleci)-add pipeline control based on committer(pr [#194])
- 👷 ci(circleci)-fix pipeline flag configuration(pr [#195])
- 📦 dependencies: update toml dependencies(pr [#206])

### Fixed

- deps: update rust crate chrono to 0.4.43(pr [#176])
- deps: update rust crate thiserror to 2.0.18(pr [#177])
- deps: update dependency toolkit to v4.2.4(pr [#178])
- deps: update rust crate clap to 4.5.56(pr [#179])
- deps: update rust crate git2 to 0.20.4(pr [#180])
- deps: update rust crate uuid to 1.20.0(pr [#181])
- deps: update dependency toolkit to v4.4.3(pr [#198])
- deps: update cli test tools to v1 (major)(pr [#200])
- deps: update rust crate toml to v1(pr [#201])
- ci: use cargo install for rsign2(pr [#202])
- ci: install rsign2 outside workspace(pr [#203])
- ci: remove branch filters from update_prlog.yml(pr [#207])
- ci: switch to main in update-prlog-on-main job(pr [#208])
- ci: override CIRCLE_BRANCH=main before pcu runs(pr [#210])
- ci: add debug logging to pcu early-exit(pr [#211])
- ci: push PRLOG update explicitly(pr [#212])
- ci: add pcu-app context to update_prlog job(pr [#213])
- ci: enable update_pcu in update_prlog pipeline(pr [#214])
- ci: switch remote to SSH before pcu push(pr [#216])
- ci: add github.com to SSH known_hosts(pr [#217])
- ci: remove explicit SSH key, rely on pcu-app context(pr [#218])
- prlog: backfill missing entries for PRs #205-#217(pr [#219])
- release: remove non-existent src/lib.rs from replacements(pr [#221])
- include docs/lib.md in cargo package(pr [#222])
- ci: use | delimiter in sed to handle / in pubkey(pr [#223])
- ci: switch git remote to SSH before cargo release(pr [#224])
- ci: correct pcu release args and nextsv workspace tag(pr [#225])

## [0.1.4] - 2026-01-11

### Fixed

- deps: update dependency toolkit to v4(pr [#173])
- deps: update rust crate chrono to 0.4.42(pr [#157])
- deps: update rust crate clap to 4.5.54(pr [#158])
- deps: update rust crate git2 to 0.20.3(pr [#159])
- deps: update rust crate log to 0.4.29(pr [#160])
- deps: update rust crate semver to 1.0.27(pr [#161])
- deps: update rust crate snapbox to 0.6.24(pr [#162])
- deps: update rust crate thiserror to 2.0.17(pr [#163])
- deps: update rust crate toml to 0.9.11(pr [#164])
- deps: update rust crate trycmd to 0.15.11(pr [#165])
- deps: update serde packages(pr [#167])
- deps: update rust crate url to 2.5.8(pr [#166])
- deps: update rust crate criterion to 0.8.1(pr [#169])
- deps: update rust crate lazy-regex to 3.5.1(pr [#170])
- deps: update rust crate tempfile to 3.24.0(pr [#171])
- deps: update rust crate uuid to 1.19.0(pr [#172])

## [0.1.3] - 2025-09-28

### Added

- ✨ add name option for changelog file(pr [#156])

## [0.1.2] - 2025-09-26

### Changed

- ♻️ refactor(generate_cli)-optimize package root determination(pr [#155])

## [0.1.1] - 2025-09-26

### Added

- ✨ add package option for changelog generation(pr [#150])
- ✨ add no-save option for changelog(pr [#151])

### Changed

- 📝 docs(help)-add comprehensive Gen-changelog documentation(pr [#147])
- 👷 ci(circleci)-update circleci toolkit orb version(pr [#148])
- 👷 ci(circleci)-remove custom release commands and jobs(pr [#149])
- ♻️ refactor(cli)-rename and add options in GenerateCli(pr [#152])
- 👷 ci(circleci)-update circleci toolkit orb version(pr [#153])
- 👷 ci(circleci)-update circleci-toolkit orb version(pr [#154])

## [0.1.0] - 2025-09-16

### Added

- ✨ add comments for changelog configuration(pr [#125])
- ✨ add option to print configuration(pr [#127])
- ✨ add splash screen image(pr [#145])

### Changed

- 🔧 chore(script)-update changelog generation command(pr [#124])
- 💄 style(shell)-add shellcheck directive for appending(pr [#126])
- Expand-gen-changelog-documentation(pr [#128])
- 📝 docs(README)-update Gen-changelog CLI documentation(pr [#129])
- 📝 docs(lib)-enhance gen-changelog library documentation(pr [#130])
- ♻️ refactor(change_log_config)-restrict enum and method visibility(pr [#131])
- 📦 build(dependencies)-update dev dependencies and add benchmark(pr [#132])
- 🌐 i18n(vscode): add special characters to spell check(pr [#133])
- 📝 docs(config)-enhance documentation for changelog configuration(pr [#135])
- 📝 docs(changelog)-enhance documentation for changelog module(pr [#136])
- ✅ test(change_log)-add comprehensive unit tests for changelog module(pr [#137])
- Add-test-logger-utility(pr [#138])
- ♻️ refactor(change_log_config)-enhance DisplaySections enum(pr [#139])
- ✅ test(change_log_config)-add comprehensive tests for ChangeLogConfig(pr [#140])
- ✅ test(cc_commit)-use test_utils for logger setup(pr [#141])
- 📝 docs(README)-correct capitalization of Gen-changelog(pr [#142])
- 📝 docs(changelog)-update code examples (pr [#143])
- 👷 ci(circleci)-update rust version and add common tests(pr [#144])
- 📝 BREAKING: docs(README)-update splash image link(pr [#146])

## [0.0.8] - 2025-09-12

### Added

- ✨ add sections option for changelog display(pr [#109])
- ✨ add config file option for changelog generation(pr [#111])
- ✨ add repository path option to generate_cli(pr [#116])
- ✨ add display summary option(pr [#117])
- ✨ support commit group management(pr [#118])
- ✨ add security heading to changelog configuration(pr [#119])
- ✨ add file name option for configuration saving(pr [#120])
- ✨ add default config file for changelog(pr [#121])

### Changed

- ♻️ refactor(changelog)-remove next_version handling(pr [#108])
- ♻️ refactor(main)-streamline changelog version update(pr [#110])
- ♻️ refactor(cli)-extract ConfigCli into separate module(pr [#112])
- ♻️ refactor(main)-streamline CLI structure(pr [#113])
- ♻️ refactor(generate_cli)-simplify section handling(pr [#114])
- 👷 ci(circleci)-update changelog generation command(pr [#115])
- 📦 build(release-hook)-enhance changelog generation(pr [#122])
- 🔧 chore(ci)-remove changelog update step in CI config(pr [#123])

### Fixed

- 🐛 main: enable changelog saving(pr [#107])

## [0.0.7] - 2025-09-11

### Added

- ✨ integrate clap for command-line parsing(pr [#88])
- ✨ add subcommand support for configuration(pr [#89])
- ✨ enhance error handling and command options(pr [#91])
- ✨ enhance changelog config with serde support(pr [#93])
- ✨ export DisplaySections from change_log_config(pr [#94])
- ✨ add custom error handling with thiserror(pr [#95])
- ✨ add file-based config initialization(pr [#97])
- ✨ add section limit handling for changelog display(pr [#98])
- ✨ add support for setting next version in changelog(pr [#99])
- ✨ add tagging and version setting functionality(pr [#102])

### Changed

- 📝 docs(readme)-update readme with new splash image and features(pr [#90])
- ♻️ refactor(main)-improve command parsing and execution(pr [#92])
- ♻️ refactor(main)-update error type import(pr [#96])
- ♻️ refactor(logging)-use trace level for config logging(pr [#100])
- ♻️ refactor(tag)-support optional tag id(pr [#101])
- ♻️ refactor(lib)-apply comprehensive rust formatting update(pr [#103])
- 👷 ci(circleci)-enhance changelog update and version management(pr [#104])
- 👷 ci(config)-implement version calculation and workspace persistence(pr [#105])
- 👷 ci(circleci)-fix semver comparison and changelog file path(pr [#106])

## [0.0.6] - 2025-09-09

### Changed

- Bump-version-to-0.0.5(pr [#85])
- 🔧 chore(Cargo)-include changelog in package distribution(pr [#86])
- 👷 ci(circleci)-update release command configuration(pr [#87])

## [0.0.5] - 2025-09-09

### Changed

- 👷 ci(circleci)-enhance release command with changelog generation(pr [#83])
- 👷 ci(circleci)-fix command syntax in config.yml(pr [#84])

## [0.0.4] - 2025-09-09

### Changed

- 🔧 chore(scripts)-add release hook script for automation(pr [#82])

## [0.0.3] - 2025-09-09

### Changed

- 👷 ci(circleci)-add gen-changelog installation step(pr [#81])

## [0.0.2] - 2025-09-09

### Changed

- 💄 style(Cargo)-reorder authors in Cargo.toml(pr [#74])
- 👷 ci(circleci)-update cargo release and changelog process(pr [#75])
- 👷 ci(circleci)-add bump version variable to cargo release command(pr [#76])
- 👷 ci(circleci)-simplify pipefail setting in commands(pr [#77])
- 👷 ci(circleci)-fix variable casing in release command(pr [#78])
- 👷 ci(circleci)-enhance cargo release commands with verbosity(pr [#79])
- 🔧 chore(release)-update pre-release replacements in release.toml(pr [#80])

## [0.0.1] - 2025-09-08

### Added

- ✨ add initial changelog module(pr [#8])
- ✨ enhance ChangeLog with remote details extraction(pr [#9])
- ✨ add logging functionality to main(pr [#10])
- ✨ add header struct for changelog format(pr [#14])
- ✨ add link module for URL handling(pr [#15])
- ✨ add new configuration settings for change log(pr [#17])
- ✨ add display sections configuration(pr [#19])
- ✨ add release pattern configuration(pr [#20])
- ✨ add release_pattern accessor(pr [#21])
- ✨ add new constructor for Header struct(pr [#24])
- ✨ enhance ChangeLogBuilder with repository handling(pr [#25])
- ✨ add repository walk functionality(pr [#26])
- ✨ implement version tag processing(pr [#27])
- ✨ enable commit retrieval and status logging(pr [#29])
- ✨ enhance release-to-release walking(pr [#30])
- ✨ enhance section display formatting(pr [#32])
- ✨ add GroupBuilder for flexible group creation(pr [#33])
- ✨ introduce Group struct in group management(pr [#35])
- ✨ implement heading management feature(pr [#36])
- ✨ add group management functionality(pr [#38])
- ✨ add remove_heading method to HeadingMgmt(pr [#39])
- ✨ add unpublish_group method for changelog(pr [#40])
- ✨ add groups mapping for conventional commits(pr [#52])
- ✨ add save method for changelog(pr [#55])

### Changed

- 👷 ci(build)-add rerun-if-changed directives for documentation(pr [#3])
- 📦 build(Cargo)-update dependencies in Cargo.toml(pr [#4])
- 🔧 chore(build)-add build script execution log(pr [#5])
- 🔧 chore(scripts)-add justfile for task automation(pr [#6])
- 📝 docs(CHANGELOG)-add LTex comment to disable spell checking(pr [#7])
- ♻️ refactor(build)-reorder rerun-if-changed println calls(pr [#11])
- ♻️ refactor(change_log)-replace println with log macros(pr [#12])
- ♻️ refactor(change_log)-improve ChangeLog struct design(pr [#13])
- 💄 style(change_log)-reorder imports for readability(pr [#16])
- ♻️ refactor(tag)-improve semver extraction logic(pr [#22])
- ♻️ refactor(change_log)-restructure ChangeLog and builder pattern(pr [#23])
- ♻️ refactor(change_log)-update walk setup naming(pr [#28])
- ♻️ refactor(section)-enhance commit grouping by class(pr [#31])
- ♻️ refactor(group)-implement typed builder pattern(pr [#34])
- ♻️ refactor(config)-enhance group and heading management(pr [#37])
- ♻️ refactor(changelog)-enhance section headings management(pr [#42])
- ♻️ refactor(section)-modify section structure and initialization(pr [#44])
- ♻️ refactor(change_log)-streamline commit reporting logic(pr [#45])
- ♻️ refactor(change_log)-simplify commit classification(pr [#46])
- ♻️ refactor(cc_commit)-change return type of kind_string method(pr [#47])
- Add-update_pcu-parameter-to-config(pr [#48])
- ♻️ refactor(change_log)-improve section header handling(pr [#49])
- ♻️ refactor(cc_commit)-remove unused title_as_string function(pr [#50])
- ♻️ refactor(changelog)-update section initialization(pr [#53])
- ♻️ refactor(change_log)-enhance section struct with link support(pr [#54])
- ♻️ refactor(main)-clean up log and config usage(pr [#56])
- 🔧 chore(config)-add library and binary definitions to Cargo.toml(pr [#57])
- 👷 ci(circleci)-add rust environment and update changelog job(pr [#58])
- 🔧 chore-prepare for release(pr [#59])
- ♻️ refactor(config)-rename config to changelogconfig(pr [#60])
- update library documentation with usage instructions(pr [#61])
- 👷 ci(circleci)-remove redundant SEMVER setting logic(pr [#62])
- 👷 ci(circleci)-update shell options in echo command(pr [#63])
- 👷 ci(config)-update CircleCI config for enhanced release management(pr [#64])
- 👷 ci(circleci)-add branch filter for update_logs job(pr [#65])
- 👷 ci(circleci)-fix case statement for version bump(pr [#66])
- ci-add install smart release to release jobs(pr [#67])
- Update-cargo-release(pr [#68])
- 👷 ci(circleci)-update CircleCI config for improved build process(pr [#69])
- 👷 ci(circleci)-integrate GitHub CLI using official orb(pr [#70])
- 🔧 chore(ci)-remove unused GitHub CLI orb from CircleCI config(pr [#71])
- 👷 ci(circleci)-remove no_push option from cargo release steps(pr [#72])
- Remove-unused-build-script(pr [#73])
- 💄 style(Cargo)-reorder authors in Cargo.toml(pr [#74])
- Add-release-configuration-file-to-switch-to-cargo-release(pr [#75])

### Fixed

- 🐛 config: correct typo in module import(pr [#18])
- 🐛 change_log: correct changelog section placement(pr [#41])
- 🐛 config: correct heading index initialization(pr [#43])

[#3]: https://github.com/jerus-org/gen-changelog/pull/3
[#4]: https://github.com/jerus-org/gen-changelog/pull/4
[#5]: https://github.com/jerus-org/gen-changelog/pull/5
[#6]: https://github.com/jerus-org/gen-changelog/pull/6
[#7]: https://github.com/jerus-org/gen-changelog/pull/7
[#8]: https://github.com/jerus-org/gen-changelog/pull/8
[#9]: https://github.com/jerus-org/gen-changelog/pull/9
[#10]: https://github.com/jerus-org/gen-changelog/pull/10
[#11]: https://github.com/jerus-org/gen-changelog/pull/11
[#12]: https://github.com/jerus-org/gen-changelog/pull/12
[#13]: https://github.com/jerus-org/gen-changelog/pull/13
[#14]: https://github.com/jerus-org/gen-changelog/pull/14
[#15]: https://github.com/jerus-org/gen-changelog/pull/15
[#16]: https://github.com/jerus-org/gen-changelog/pull/16
[#17]: https://github.com/jerus-org/gen-changelog/pull/17
[#18]: https://github.com/jerus-org/gen-changelog/pull/18
[#19]: https://github.com/jerus-org/gen-changelog/pull/19
[#20]: https://github.com/jerus-org/gen-changelog/pull/20
[#21]: https://github.com/jerus-org/gen-changelog/pull/21
[#22]: https://github.com/jerus-org/gen-changelog/pull/22
[#23]: https://github.com/jerus-org/gen-changelog/pull/23
[#24]: https://github.com/jerus-org/gen-changelog/pull/24
[#25]: https://github.com/jerus-org/gen-changelog/pull/25
[#26]: https://github.com/jerus-org/gen-changelog/pull/26
[#27]: https://github.com/jerus-org/gen-changelog/pull/27
[#28]: https://github.com/jerus-org/gen-changelog/pull/28
[#29]: https://github.com/jerus-org/gen-changelog/pull/29
[#30]: https://github.com/jerus-org/gen-changelog/pull/30
[#31]: https://github.com/jerus-org/gen-changelog/pull/31
[#32]: https://github.com/jerus-org/gen-changelog/pull/32
[#33]: https://github.com/jerus-org/gen-changelog/pull/33
[#34]: https://github.com/jerus-org/gen-changelog/pull/34
[#35]: https://github.com/jerus-org/gen-changelog/pull/35
[#36]: https://github.com/jerus-org/gen-changelog/pull/36
[#37]: https://github.com/jerus-org/gen-changelog/pull/37
[#38]: https://github.com/jerus-org/gen-changelog/pull/38
[#39]: https://github.com/jerus-org/gen-changelog/pull/39
[#40]: https://github.com/jerus-org/gen-changelog/pull/40
[#41]: https://github.com/jerus-org/gen-changelog/pull/41
[#42]: https://github.com/jerus-org/gen-changelog/pull/42
[#43]: https://github.com/jerus-org/gen-changelog/pull/43
[#44]: https://github.com/jerus-org/gen-changelog/pull/44
[#45]: https://github.com/jerus-org/gen-changelog/pull/45
[#46]: https://github.com/jerus-org/gen-changelog/pull/46
[#47]: https://github.com/jerus-org/gen-changelog/pull/47
[#48]: https://github.com/jerus-org/gen-changelog/pull/48
[#49]: https://github.com/jerus-org/gen-changelog/pull/49
[#50]: https://github.com/jerus-org/gen-changelog/pull/50
[#52]: https://github.com/jerus-org/gen-changelog/pull/52
[#53]: https://github.com/jerus-org/gen-changelog/pull/53
[#54]: https://github.com/jerus-org/gen-changelog/pull/54
[#55]: https://github.com/jerus-org/gen-changelog/pull/55
[#56]: https://github.com/jerus-org/gen-changelog/pull/56
[#57]: https://github.com/jerus-org/gen-changelog/pull/57
[#58]: https://github.com/jerus-org/gen-changelog/pull/58
[#59]: https://github.com/jerus-org/gen-changelog/pull/59
[#60]: https://github.com/jerus-org/gen-changelog/pull/60
[#61]: https://github.com/jerus-org/gen-changelog/pull/61
[#62]: https://github.com/jerus-org/gen-changelog/pull/62
[#63]: https://github.com/jerus-org/gen-changelog/pull/63
[#64]: https://github.com/jerus-org/gen-changelog/pull/64
[#65]: https://github.com/jerus-org/gen-changelog/pull/65
[#66]: https://github.com/jerus-org/gen-changelog/pull/66
[#67]: https://github.com/jerus-org/gen-changelog/pull/67
[#68]: https://github.com/jerus-org/gen-changelog/pull/68
[#69]: https://github.com/jerus-org/gen-changelog/pull/69
[#70]: https://github.com/jerus-org/gen-changelog/pull/70
[#71]: https://github.com/jerus-org/gen-changelog/pull/71
[#72]: https://github.com/jerus-org/gen-changelog/pull/72
[#73]: https://github.com/jerus-org/gen-changelog/pull/73
[#74]: https://github.com/jerus-org/gen-changelog/pull/74
[#75]: https://github.com/jerus-org/gen-changelog/pull/75
[#75]: https://github.com/jerus-org/gen-changelog/pull/75
[#76]: https://github.com/jerus-org/gen-changelog/pull/76
[#77]: https://github.com/jerus-org/gen-changelog/pull/77
[#78]: https://github.com/jerus-org/gen-changelog/pull/78
[#79]: https://github.com/jerus-org/gen-changelog/pull/79
[#80]: https://github.com/jerus-org/gen-changelog/pull/80
[#81]: https://github.com/jerus-org/gen-changelog/pull/81
[#82]: https://github.com/jerus-org/gen-changelog/pull/82
[#83]: https://github.com/jerus-org/gen-changelog/pull/83
[#84]: https://github.com/jerus-org/gen-changelog/pull/84
[#85]: https://github.com/jerus-org/gen-changelog/pull/85
[#86]: https://github.com/jerus-org/gen-changelog/pull/86
[#87]: https://github.com/jerus-org/gen-changelog/pull/87
[#88]: https://github.com/jerus-org/gen-changelog/pull/88
[#89]: https://github.com/jerus-org/gen-changelog/pull/89
[#90]: https://github.com/jerus-org/gen-changelog/pull/90
[#91]: https://github.com/jerus-org/gen-changelog/pull/91
[#92]: https://github.com/jerus-org/gen-changelog/pull/92
[#93]: https://github.com/jerus-org/gen-changelog/pull/93
[#94]: https://github.com/jerus-org/gen-changelog/pull/94
[#95]: https://github.com/jerus-org/gen-changelog/pull/95
[#96]: https://github.com/jerus-org/gen-changelog/pull/96
[#97]: https://github.com/jerus-org/gen-changelog/pull/97
[#98]: https://github.com/jerus-org/gen-changelog/pull/98
[#99]: https://github.com/jerus-org/gen-changelog/pull/99
[#100]: https://github.com/jerus-org/gen-changelog/pull/100
[#101]: https://github.com/jerus-org/gen-changelog/pull/101
[#102]: https://github.com/jerus-org/gen-changelog/pull/102
[#103]: https://github.com/jerus-org/gen-changelog/pull/103
[#104]: https://github.com/jerus-org/gen-changelog/pull/104
[#105]: https://github.com/jerus-org/gen-changelog/pull/105
[#106]: https://github.com/jerus-org/gen-changelog/pull/106
[#107]: https://github.com/jerus-org/gen-changelog/pull/107
[#108]: https://github.com/jerus-org/gen-changelog/pull/108
[#109]: https://github.com/jerus-org/gen-changelog/pull/109
[#110]: https://github.com/jerus-org/gen-changelog/pull/110
[#111]: https://github.com/jerus-org/gen-changelog/pull/111
[#112]: https://github.com/jerus-org/gen-changelog/pull/112
[#113]: https://github.com/jerus-org/gen-changelog/pull/113
[#114]: https://github.com/jerus-org/gen-changelog/pull/114
[#115]: https://github.com/jerus-org/gen-changelog/pull/115
[#116]: https://github.com/jerus-org/gen-changelog/pull/116
[#117]: https://github.com/jerus-org/gen-changelog/pull/117
[#118]: https://github.com/jerus-org/gen-changelog/pull/118
[#119]: https://github.com/jerus-org/gen-changelog/pull/119
[#120]: https://github.com/jerus-org/gen-changelog/pull/120
[#121]: https://github.com/jerus-org/gen-changelog/pull/121
[#122]: https://github.com/jerus-org/gen-changelog/pull/122
[#123]: https://github.com/jerus-org/gen-changelog/pull/123
[#124]: https://github.com/jerus-org/gen-changelog/pull/124
[#125]: https://github.com/jerus-org/gen-changelog/pull/125
[#126]: https://github.com/jerus-org/gen-changelog/pull/126
[#127]: https://github.com/jerus-org/gen-changelog/pull/127
[#128]: https://github.com/jerus-org/gen-changelog/pull/128
[#129]: https://github.com/jerus-org/gen-changelog/pull/129
[#130]: https://github.com/jerus-org/gen-changelog/pull/130
[#131]: https://github.com/jerus-org/gen-changelog/pull/131
[#132]: https://github.com/jerus-org/gen-changelog/pull/132
[#133]: https://github.com/jerus-org/gen-changelog/pull/133
[#135]: https://github.com/jerus-org/gen-changelog/pull/135
[#136]: https://github.com/jerus-org/gen-changelog/pull/136
[#137]: https://github.com/jerus-org/gen-changelog/pull/137
[#138]: https://github.com/jerus-org/gen-changelog/pull/138
[#139]: https://github.com/jerus-org/gen-changelog/pull/139
[#140]: https://github.com/jerus-org/gen-changelog/pull/140
[#141]: https://github.com/jerus-org/gen-changelog/pull/141
[#142]: https://github.com/jerus-org/gen-changelog/pull/142
[#143]: https://github.com/jerus-org/gen-changelog/pull/143
[#144]: https://github.com/jerus-org/gen-changelog/pull/144
[#145]: https://github.com/jerus-org/gen-changelog/pull/145
[#146]: https://github.com/jerus-org/gen-changelog/pull/146
[#147]: https://github.com/jerus-org/gen-changelog/pull/147
[#148]: https://github.com/jerus-org/gen-changelog/pull/148
[#149]: https://github.com/jerus-org/gen-changelog/pull/149
[#150]: https://github.com/jerus-org/gen-changelog/pull/150
[#151]: https://github.com/jerus-org/gen-changelog/pull/151
[#152]: https://github.com/jerus-org/gen-changelog/pull/152
[#153]: https://github.com/jerus-org/gen-changelog/pull/153
[#154]: https://github.com/jerus-org/gen-changelog/pull/154
[#155]: https://github.com/jerus-org/gen-changelog/pull/155
[#156]: https://github.com/jerus-org/gen-changelog/pull/156
[#173]: https://github.com/jerus-org/gen-changelog/pull/173
[#157]: https://github.com/jerus-org/gen-changelog/pull/157
[#158]: https://github.com/jerus-org/gen-changelog/pull/158
[#159]: https://github.com/jerus-org/gen-changelog/pull/159
[#160]: https://github.com/jerus-org/gen-changelog/pull/160
[#161]: https://github.com/jerus-org/gen-changelog/pull/161
[#162]: https://github.com/jerus-org/gen-changelog/pull/162
[#163]: https://github.com/jerus-org/gen-changelog/pull/163
[#164]: https://github.com/jerus-org/gen-changelog/pull/164
[#165]: https://github.com/jerus-org/gen-changelog/pull/165
[#167]: https://github.com/jerus-org/gen-changelog/pull/167
[#166]: https://github.com/jerus-org/gen-changelog/pull/166
[#169]: https://github.com/jerus-org/gen-changelog/pull/169
[#170]: https://github.com/jerus-org/gen-changelog/pull/170
[#171]: https://github.com/jerus-org/gen-changelog/pull/171
[#172]: https://github.com/jerus-org/gen-changelog/pull/172
[#174]: https://github.com/jerus-org/gen-changelog/pull/174
[#175]: https://github.com/jerus-org/gen-changelog/pull/175
[#176]: https://github.com/jerus-org/gen-changelog/pull/176
[#177]: https://github.com/jerus-org/gen-changelog/pull/177
[#178]: https://github.com/jerus-org/gen-changelog/pull/178
[#179]: https://github.com/jerus-org/gen-changelog/pull/179
[#180]: https://github.com/jerus-org/gen-changelog/pull/180
[#181]: https://github.com/jerus-org/gen-changelog/pull/181
[#182]: https://github.com/jerus-org/gen-changelog/pull/182
[#183]: https://github.com/jerus-org/gen-changelog/pull/183
[#184]: https://github.com/jerus-org/gen-changelog/pull/184
[#185]: https://github.com/jerus-org/gen-changelog/pull/185
[#186]: https://github.com/jerus-org/gen-changelog/pull/186
[#188]: https://github.com/jerus-org/gen-changelog/pull/188
[#189]: https://github.com/jerus-org/gen-changelog/pull/189
[#190]: https://github.com/jerus-org/gen-changelog/pull/190
[#191]: https://github.com/jerus-org/gen-changelog/pull/191
[#192]: https://github.com/jerus-org/gen-changelog/pull/192
[#193]: https://github.com/jerus-org/gen-changelog/pull/193
[#194]: https://github.com/jerus-org/gen-changelog/pull/194
[#195]: https://github.com/jerus-org/gen-changelog/pull/195
[#196]: https://github.com/jerus-org/gen-changelog/pull/196
[#197]: https://github.com/jerus-org/gen-changelog/pull/197
[#198]: https://github.com/jerus-org/gen-changelog/pull/198
[#199]: https://github.com/jerus-org/gen-changelog/pull/199
[#200]: https://github.com/jerus-org/gen-changelog/pull/200
[#201]: https://github.com/jerus-org/gen-changelog/pull/201
[#202]: https://github.com/jerus-org/gen-changelog/pull/202
[#203]: https://github.com/jerus-org/gen-changelog/pull/203
[#204]: https://github.com/jerus-org/gen-changelog/pull/204
[#205]: https://github.com/jerus-org/gen-changelog/pull/205
[#206]: https://github.com/jerus-org/gen-changelog/pull/206
[#207]: https://github.com/jerus-org/gen-changelog/pull/207
[#208]: https://github.com/jerus-org/gen-changelog/pull/208
[#210]: https://github.com/jerus-org/gen-changelog/pull/210
[#211]: https://github.com/jerus-org/gen-changelog/pull/211
[#212]: https://github.com/jerus-org/gen-changelog/pull/212
[#213]: https://github.com/jerus-org/gen-changelog/pull/213
[#214]: https://github.com/jerus-org/gen-changelog/pull/214
[#215]: https://github.com/jerus-org/gen-changelog/pull/215
[#216]: https://github.com/jerus-org/gen-changelog/pull/216
[#217]: https://github.com/jerus-org/gen-changelog/pull/217
[#218]: https://github.com/jerus-org/gen-changelog/pull/218
[#219]: https://github.com/jerus-org/gen-changelog/pull/219
[#220]: https://github.com/jerus-org/gen-changelog/pull/220
[#221]: https://github.com/jerus-org/gen-changelog/pull/221
[#222]: https://github.com/jerus-org/gen-changelog/pull/222
[#223]: https://github.com/jerus-org/gen-changelog/pull/223
[#224]: https://github.com/jerus-org/gen-changelog/pull/224
[#225]: https://github.com/jerus-org/gen-changelog/pull/225
[#234]: https://github.com/jerus-org/gen-changelog/pull/234
[#235]: https://github.com/jerus-org/gen-changelog/pull/235
[#236]: https://github.com/jerus-org/gen-changelog/pull/236
[#237]: https://github.com/jerus-org/gen-changelog/pull/237
[#238]: https://github.com/jerus-org/gen-changelog/pull/238
[#239]: https://github.com/jerus-org/gen-changelog/pull/239
[#240]: https://github.com/jerus-org/gen-changelog/pull/240
[#241]: https://github.com/jerus-org/gen-changelog/pull/241
[#242]: https://github.com/jerus-org/gen-changelog/pull/242
[#243]: https://github.com/jerus-org/gen-changelog/pull/243
[#226]: https://github.com/jerus-org/gen-changelog/pull/226
[#227]: https://github.com/jerus-org/gen-changelog/pull/227
[#229]: https://github.com/jerus-org/gen-changelog/pull/229
[#230]: https://github.com/jerus-org/gen-changelog/pull/230
[#232]: https://github.com/jerus-org/gen-changelog/pull/232
[#233]: https://github.com/jerus-org/gen-changelog/pull/233
[#231]: https://github.com/jerus-org/gen-changelog/pull/231
[#252]: https://github.com/jerus-org/gen-changelog/pull/252
[#244]: https://github.com/jerus-org/gen-changelog/pull/244
[#245]: https://github.com/jerus-org/gen-changelog/pull/245
[#247]: https://github.com/jerus-org/gen-changelog/pull/247
[#248]: https://github.com/jerus-org/gen-changelog/pull/248
[#249]: https://github.com/jerus-org/gen-changelog/pull/249
[#250]: https://github.com/jerus-org/gen-changelog/pull/250
[#253]: https://github.com/jerus-org/gen-changelog/pull/253
[#259]: https://github.com/jerus-org/gen-changelog/pull/259
[#254]: https://github.com/jerus-org/gen-changelog/pull/254
[#255]: https://github.com/jerus-org/gen-changelog/pull/255
[#256]: https://github.com/jerus-org/gen-changelog/pull/256
[#257]: https://github.com/jerus-org/gen-changelog/pull/257
[#258]: https://github.com/jerus-org/gen-changelog/pull/258
[#260]: https://github.com/jerus-org/gen-changelog/pull/260
[#261]: https://github.com/jerus-org/gen-changelog/pull/261
[#262]: https://github.com/jerus-org/gen-changelog/pull/262
[#267]: https://github.com/jerus-org/gen-changelog/pull/267
[#271]: https://github.com/jerus-org/gen-changelog/pull/271
[#263]: https://github.com/jerus-org/gen-changelog/pull/263
[#264]: https://github.com/jerus-org/gen-changelog/pull/264
[#265]: https://github.com/jerus-org/gen-changelog/pull/265
[#266]: https://github.com/jerus-org/gen-changelog/pull/266
[#269]: https://github.com/jerus-org/gen-changelog/pull/269
[#270]: https://github.com/jerus-org/gen-changelog/pull/270
[#272]: https://github.com/jerus-org/gen-changelog/pull/272
[#275]: https://github.com/jerus-org/gen-changelog/pull/275
[#276]: https://github.com/jerus-org/gen-changelog/pull/276
[#278]: https://github.com/jerus-org/gen-changelog/pull/278
[#277]: https://github.com/jerus-org/gen-changelog/pull/277
[#273]: https://github.com/jerus-org/gen-changelog/pull/273
[#283]: https://github.com/jerus-org/gen-changelog/pull/283
[#279]: https://github.com/jerus-org/gen-changelog/pull/279
[#280]: https://github.com/jerus-org/gen-changelog/pull/280
[#281]: https://github.com/jerus-org/gen-changelog/pull/281
[#282]: https://github.com/jerus-org/gen-changelog/pull/282
[#285]: https://github.com/jerus-org/gen-changelog/pull/285
[#286]: https://github.com/jerus-org/gen-changelog/pull/286
[#287]: https://github.com/jerus-org/gen-changelog/pull/287
[#288]: https://github.com/jerus-org/gen-changelog/pull/288
[#296]: https://github.com/jerus-org/gen-changelog/pull/296
[#289]: https://github.com/jerus-org/gen-changelog/pull/289
[#290]: https://github.com/jerus-org/gen-changelog/pull/290
[#291]: https://github.com/jerus-org/gen-changelog/pull/291
[#292]: https://github.com/jerus-org/gen-changelog/pull/292
[#293]: https://github.com/jerus-org/gen-changelog/pull/293
[#294]: https://github.com/jerus-org/gen-changelog/pull/294
[#295]: https://github.com/jerus-org/gen-changelog/pull/295
[#297]: https://github.com/jerus-org/gen-changelog/pull/297
[#306]: https://github.com/jerus-org/gen-changelog/pull/306
[#298]: https://github.com/jerus-org/gen-changelog/pull/298
[#299]: https://github.com/jerus-org/gen-changelog/pull/299
[#300]: https://github.com/jerus-org/gen-changelog/pull/300
[#301]: https://github.com/jerus-org/gen-changelog/pull/301
[#302]: https://github.com/jerus-org/gen-changelog/pull/302
[#303]: https://github.com/jerus-org/gen-changelog/pull/303
[#304]: https://github.com/jerus-org/gen-changelog/pull/304
[#305]: https://github.com/jerus-org/gen-changelog/pull/305
[#307]: https://github.com/jerus-org/gen-changelog/pull/307
[#308]: https://github.com/jerus-org/gen-changelog/pull/308
[#317]: https://github.com/jerus-org/gen-changelog/pull/317
[#314]: https://github.com/jerus-org/gen-changelog/pull/314
[#318]: https://github.com/jerus-org/gen-changelog/pull/318
[#310]: https://github.com/jerus-org/gen-changelog/pull/310
[#322]: https://github.com/jerus-org/gen-changelog/pull/322
[#319]: https://github.com/jerus-org/gen-changelog/pull/319
[#311]: https://github.com/jerus-org/gen-changelog/pull/311
[#312]: https://github.com/jerus-org/gen-changelog/pull/312
[#313]: https://github.com/jerus-org/gen-changelog/pull/313
[#315]: https://github.com/jerus-org/gen-changelog/pull/315
[#316]: https://github.com/jerus-org/gen-changelog/pull/316
[#323]: https://github.com/jerus-org/gen-changelog/pull/323
[#325]: https://github.com/jerus-org/gen-changelog/pull/325
[#327]: https://github.com/jerus-org/gen-changelog/pull/327
[#326]: https://github.com/jerus-org/gen-changelog/pull/326
[#333]: https://github.com/jerus-org/gen-changelog/pull/333
[#335]: https://github.com/jerus-org/gen-changelog/pull/335
[#336]: https://github.com/jerus-org/gen-changelog/pull/336
[#330]: https://github.com/jerus-org/gen-changelog/pull/330
[#331]: https://github.com/jerus-org/gen-changelog/pull/331
[#332]: https://github.com/jerus-org/gen-changelog/pull/332
[#360]: https://github.com/jerus-org/gen-changelog/pull/360
[#361]: https://github.com/jerus-org/gen-changelog/pull/361
[#362]: https://github.com/jerus-org/gen-changelog/pull/362
[#365]: https://github.com/jerus-org/gen-changelog/pull/365
[#366]: https://github.com/jerus-org/gen-changelog/pull/366
[#368]: https://github.com/jerus-org/gen-changelog/pull/368
[#370]: https://github.com/jerus-org/gen-changelog/pull/370
[#373]: https://github.com/jerus-org/gen-changelog/pull/373
[#375]: https://github.com/jerus-org/gen-changelog/pull/375
[#376]: https://github.com/jerus-org/gen-changelog/pull/376
[#377]: https://github.com/jerus-org/gen-changelog/pull/377
[#379]: https://github.com/jerus-org/gen-changelog/pull/379
[#381]: https://github.com/jerus-org/gen-changelog/pull/381
[#383]: https://github.com/jerus-org/gen-changelog/pull/383
[#384]: https://github.com/jerus-org/gen-changelog/pull/384
[#385]: https://github.com/jerus-org/gen-changelog/pull/385
[#386]: https://github.com/jerus-org/gen-changelog/pull/386
[#387]: https://github.com/jerus-org/gen-changelog/pull/387
[#390]: https://github.com/jerus-org/gen-changelog/pull/390
[#394]: https://github.com/jerus-org/gen-changelog/pull/394
[#391]: https://github.com/jerus-org/gen-changelog/pull/391
[#392]: https://github.com/jerus-org/gen-changelog/pull/392
[#393]: https://github.com/jerus-org/gen-changelog/pull/393
[#397]: https://github.com/jerus-org/gen-changelog/pull/397
[#398]: https://github.com/jerus-org/gen-changelog/pull/398
[#399]: https://github.com/jerus-org/gen-changelog/pull/399
[#402]: https://github.com/jerus-org/gen-changelog/pull/402
[#403]: https://github.com/jerus-org/gen-changelog/pull/403
[#406]: https://github.com/jerus-org/gen-changelog/pull/406
[#407]: https://github.com/jerus-org/gen-changelog/pull/407
[#413]: https://github.com/jerus-org/gen-changelog/pull/413
[#410]: https://github.com/jerus-org/gen-changelog/pull/410
[#411]: https://github.com/jerus-org/gen-changelog/pull/411
[#412]: https://github.com/jerus-org/gen-changelog/pull/412
[#409]: https://github.com/jerus-org/gen-changelog/pull/409
[#414]: https://github.com/jerus-org/gen-changelog/pull/414
[#419]: https://github.com/jerus-org/gen-changelog/pull/419
[#420]: https://github.com/jerus-org/gen-changelog/pull/420
[#422]: https://github.com/jerus-org/gen-changelog/pull/422
[#423]: https://github.com/jerus-org/gen-changelog/pull/423
[#424]: https://github.com/jerus-org/gen-changelog/pull/424
[#426]: https://github.com/jerus-org/gen-changelog/pull/426
[#427]: https://github.com/jerus-org/gen-changelog/pull/427
[#430]: https://github.com/jerus-org/gen-changelog/pull/430
[#431]: https://github.com/jerus-org/gen-changelog/pull/431
[#433]: https://github.com/jerus-org/gen-changelog/pull/433
[#436]: https://github.com/jerus-org/gen-changelog/pull/436
[#439]: https://github.com/jerus-org/gen-changelog/pull/439
[#442]: https://github.com/jerus-org/gen-changelog/pull/442
[#440]: https://github.com/jerus-org/gen-changelog/pull/440
[#443]: https://github.com/jerus-org/gen-changelog/pull/443
[#444]: https://github.com/jerus-org/gen-changelog/pull/444
[#447]: https://github.com/jerus-org/gen-changelog/pull/447
[#445]: https://github.com/jerus-org/gen-changelog/pull/445
[#446]: https://github.com/jerus-org/gen-changelog/pull/446
[#449]: https://github.com/jerus-org/gen-changelog/pull/449
[#450]: https://github.com/jerus-org/gen-changelog/pull/450
[#451]: https://github.com/jerus-org/gen-changelog/pull/451
[#452]: https://github.com/jerus-org/gen-changelog/pull/452
[#456]: https://github.com/jerus-org/gen-changelog/pull/456
[#453]: https://github.com/jerus-org/gen-changelog/pull/453
[#454]: https://github.com/jerus-org/gen-changelog/pull/454
[#455]: https://github.com/jerus-org/gen-changelog/pull/455
[#458]: https://github.com/jerus-org/gen-changelog/pull/458
[#459]: https://github.com/jerus-org/gen-changelog/pull/459
[#461]: https://github.com/jerus-org/gen-changelog/pull/461
[#462]: https://github.com/jerus-org/gen-changelog/pull/462
[Unreleased]: https://github.com/jerus-org/gen-changelog/compare/v0.3.1...HEAD
[0.3.1]: https://github.com/jerus-org/gen-changelog/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/jerus-org/gen-changelog/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/jerus-org/gen-changelog/compare/v0.1.15...v0.2.0
[0.1.15]: https://github.com/jerus-org/gen-changelog/compare/v0.1.14...v0.1.15
[0.1.14]: https://github.com/jerus-org/gen-changelog/compare/v0.1.13...v0.1.14
[0.1.13]: https://github.com/jerus-org/gen-changelog/compare/v0.1.12...v0.1.13
[0.1.12]: https://github.com/jerus-org/gen-changelog/compare/v0.1.11...v0.1.12
[0.1.11]: https://github.com/jerus-org/gen-changelog/compare/v0.1.10...v0.1.11
[0.1.10]: https://github.com/jerus-org/gen-changelog/compare/v0.1.9...v0.1.10
[0.1.9]: https://github.com/jerus-org/gen-changelog/compare/v0.1.8...v0.1.9
[0.1.8]: https://github.com/jerus-org/gen-changelog/compare/v0.1.7...v0.1.8
[0.1.7]: https://github.com/jerus-org/gen-changelog/compare/v0.1.6...v0.1.7
[0.1.6]: https://github.com/jerus-org/gen-changelog/compare/v0.1.5...v0.1.6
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
[0.0.1]: https://github.com/jerus-org/gen-changelog/releases/tag/v0.0.1
