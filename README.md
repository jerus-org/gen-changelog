![Gen-changelog: change logs from conventional commits][splash]

[splash]: https://raw.githubusercontent.com/jerus-org/gen-changelog/main/assets/splash.svg

[![Rust 1.89+][version-badge]][version-url]
[![circleci-badge]][circleci-url]
[![Crates.io][crates-badge]][crates-url]
[![Docs][docs-badge]][docs-url]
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
[docs-badge]:  https://docs.rs/gen-changelog/badge.svg
[docs-url]:  https://docs.rs/gen-changelog
[bmac-badge]: https://badgen.net/badge/icon/buymeacoffee?color=yellow&icon=buymeacoffee&label
[bmac-url]: https://buymeacoffee.com/jerusdp
[ghub-badge]: https://img.shields.io/badge/sponsor-30363D?logo=GitHub-Sponsors&logoColor=#white
[ghub-url]: https://github.com/sponsors/jerusdp

# Gen-changelog

Tools that keep a change log from the commit history of a repository. The change
log follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the
commits are read as [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/),
so the change log for a release is generated from the work that went into it,
not written again by hand.

## Crates

| Crate | What it is | Documentation |
|---|---|---|
| **gen-changelog** | A command-line tool that writes the change log of a git repository, or of one package in it. | [README](crates/gen-changelog/README.md), [crates.io](https://crates.io/crates/gen-changelog), [change log](crates/gen-changelog/CHANGELOG.md) |

The workspace has one crate today. It builds the `gen-changelog` binary, which is
the product; the library the binary is written on is internal to it and carries
no stability promise. How to install the tool, how to use it and the reference
for its options and configuration are in the crate's README, not here. Other
tools for the same job may be added as further crates, each with its own README
and a row in the table above.

## Building and testing

```bash
cargo build --workspace
cargo test --workspace --all-features
cargo clippy --all --tests --all-features -- -D warnings
```

The oldest supported Rust is `rust-version` in the root `Cargo.toml`.

This README is written by hand. The crate's README is rebuilt from
`crates/gen-changelog/docs/readme/`, so correct the sources and rebuild it, not
the generated file by hand; `ci/check-readme.sh` checks it.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
