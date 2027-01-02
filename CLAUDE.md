# CLAUDE.md

Rules for Claude Code working in this repository. They supplement the
organisation's shared agent rules, which the session's environment attaches as
a private repository. If that repository is not attached, say so before the
first commit and stop until the user confirms.

## Non-negotiable rules

These hold whether or not the shared rules are loaded.

- Never commit to `main`. Branch from a freshly fetched `origin/main`.
- Never merge, approve or close a pull request: open it, return the URL, and
  recommend closure.
- Stop and report before any commit, amend or push, and wait for "go",
  "commit and push" or "commit and pr".
- Commits are signed as the agent's GitHub account, never as
  `noreply@anthropic.com`. Check `git var GIT_AUTHOR_IDENT` before the first
  commit.
- Report a security finding privately, never in a public issue, PR, comment, doc
  or commit message. Say nothing public about it, not even that one exists.
- Never print a token or key.

## Overview

**gen-changelog** generates a change log in the Keep a Changelog format from the
Conventional Commits in a git repository. It ships one crate, `gen-changelog`
(library `gen_changelog` and the `gen-changelog` binary), to crates.io. The
crate's own `CHANGELOG.md` is produced with it by the release hook.

`AGENTS.md` describes the CLI and library flow in more detail. Where it
disagrees with the tree, the tree wins.

## Architecture

```
crates/gen-changelog/
├── src/
│   ├── cli/                # main.rs, generate_cli.rs, config_cli.rs
│   └── lib/                # lib.rs, change_log.rs and change_log/, change_log_config.rs
│                           #   and change_log_config/, package.rs, error.rs
├── tests/
│   ├── cli_tests.rs        # trycmd snapshots of the CLI
│   ├── cmd/*.trycmd
│   └── config_log.rs
├── benches/
├── docs/                   # the guide, the command reference, and the sources of the crate README and crate-level docs
└── release.toml, release-hook.sh
```

- `deny.toml` (workspace root) is the single source of truth for advisory
  ignores and license policy. `.cargo/audit.toml` is derived from it by
  `jci-audit sync`: never edit it by hand.
- `pcu.toml` holds the `verify-signatures` policy. It is read from `main`, never
  from the branch under review. Only GitHub App bot addresses go in its allow
  list; people are trusted by being collaborators with write access.
- `PRLOG.md` and `crates/gen-changelog/CHANGELOG.md` are generated: do not edit
  them. Both `README.md` files are written by hand and nothing rebuilds them.
  `ci/check-readme.sh` fails when the crate README has a relative link, a link
  to a missing file or heading, or a stale Rust badge, and when the workspace
  README's crates table, links, names or badge are wrong.

- A test that reads a file the published crate does not ship (`release.toml`,
  `release-hook.sh`) starts with `require_in_workspace!("<file>")`: it is
  skipped in the unpacked package and fails in the workspace. To run the tests
  as a distributor does, unpack the `.crate` from `cargo package` in an empty
  directory and run `cargo test` there.

## Development commands

```bash
just fmt          # nightly rustfmt (rustfmt-nightly.toml), then the stable check
cargo fmt --all -- --check
cargo clippy --all --tests --all-features -- -D warnings
cargo nextest run --workspace --all-features   # CI uses nextest; `just unit-tests` runs cargo test
cargo test --doc
ci/check-readme.sh                              # the READMEs, guide, reference and policy files: links, badges, docs/ contents
cargo audit -D warnings                         # reads .cargo/audit.toml
cargo msrv verify                               # workstation tool
```

Regenerate the CLI snapshots after an intentional CLI change:
`TRYCMD=overwrite cargo test -p gen-changelog --test cli_tests`, then read each
diff. Run `just fmt` first and revert format drift onto unrelated files.

## Repository-specific rules

- Edition 2024. `rust-version` is 1.89: keep it in step with the
  `min-rust-version` pipeline parameter in `.circleci/config.yml`.
- Tag prefix: crate `gen-changelog-v<VERSION>`. The workspace release uses the
  root `release.toml`, which does not consolidate commits.
- The clap doc comments in `src/cli/` are the only wording of the options. The
  first paragraph of a comment is the summary, and a default is written as
  `(default: x)` in it when clap does not know it. The options tables of
  `docs/reference.md` copy the flags, the summary and the default, and
  `tests/cli_docs.rs` checks them. `tests/cmd/*-help.trycmd` snapshot the help:
  after a change, run `TRYCMD=overwrite cargo test -p gen-changelog --test
  cli_tests` and review the diff.
- The library is internal to the command and has no stability promise: its
  exports are `#[doc(hidden)]`, and `ci/check-readme.sh` fails if the library
  documents more than its front page. Keep a new export hidden.

## CI/CD

CircleCI, 4-file model
(`.circleci/{config.yml,release.yml,update_prlog.yml,external_links.yml}`)
on `jerus-org/circleci-toolkit` (version pinned in those files, bumped by
Renovate). Tests run with nextest. A pull request runs
`verify_commit_signatures`, which reads `pcu.toml` from `main`. The inline job
`repository_checks` runs `ci/check-readme.sh` on the toolkit's rolling Rust
image. `.circleci/external_links.yml` is a separate pipeline definition run by
a weekly schedule: it checks the http(s) links in the Markdown files with
`lychee`, whose version is pinned in the job's install step and whose settings
are in `lychee.toml`, and it never runs on a pull request.
