# Contributing

Thank you for helping. This page says how a change gets in. For a problem in
the security of the tool or of this repository, see [SECURITY.md](SECURITY.md)
first: do not report it in public.

## Before you start

Open an issue before a change that is more than a small fix, so that the design
can be agreed before the work is done. A pull request from a fork is welcome,
but read [Signatures](#signatures) first.

## The change

- Branch from an up-to-date `main`. Never commit to `main`.
- Write the test first and see it fail, then make it pass. For a fix, the test
  fails without it. For a refactor, characterise the behaviour before you
  change it.
- The wording of an option is written once, in the clap doc comment in
  `crates/gen-changelog/src/cli/`, and copied into the command reference in
  `crates/gen-changelog/docs/reference.md`. A test compares the two, so a change
  to one fails until the other matches.
- Do not edit `PRLOG.md` or `crates/gen-changelog/CHANGELOG.md`: they are
  generated.
- `rust-version` is the genuine minimum. It moves only when a dependency
  update needs a newer Rust, not to use a newer language feature.

## Checks

Run these from the repository root before you open the pull request.

```bash
cargo fmt --all -- --check
cargo clippy --all --tests --all-features -- -D warnings
cargo test --workspace --all-features
cargo test --doc
cargo audit -D warnings
./ci/check-readme.sh
```

CI runs the build, including one on the minimum supported Rust, the tests (with
`cargo nextest`), clippy, the format check, the nightly documentation build, the
audit and `./ci/check-readme.sh`. It does not run `cargo msrv verify`, so run
that when you change a dependency.

The pipeline in `.circleci/external_links.yml` runs on a weekly schedule, not on
a pull request. It checks with `lychee` that the links in the Markdown files,
those to other sites included, are alive; its settings are in `lychee.toml`.

## Commits

The change log of this project is written by `gen-changelog` from the commit
messages, so the messages matter.

- Use [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/):
  `type(scope): subject`, with a short subject under 50 characters. The types
  and what they become in the change log are in the
  [guide](https://github.com/jerus-org/gen-changelog/blob/main/crates/gen-changelog/docs/guide.md#commit-conventions).
- Mark a breaking change with `!` after the type and a `BREAKING CHANGE:`
  footer that says what breaks.
- Write `Refs #123` in the message of a commit that only advances an issue, and
  `Closes #123` only when the change finishes it.
- Please sign off each commit with `git commit -s`. This adds the
  `Signed-off-by` line by which you certify that you wrote the change, or
  may submit it, under the project's licence.

## Signatures

A CI job checks the signature of every commit, and its result shows in the
checks of the pull request. A commit passes when it is signed and its author is
a collaborator with write access, or is one of the bot accounts on the
allow-list in `pcu.toml`. A pull request from anyone else fails that check by
design, and the job posts no comment on a forked pull request. A maintainer may
adopt the change.

## Releases

Maintainers release. A contributor does not bump a version or tag.

## Licence

Unless you explicitly state otherwise, a contribution you submit is licensed
under the same terms as the project: MIT or Apache-2.0, at your option.
