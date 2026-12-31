//! The command reference in `docs/reference.md` must match
//! the binary: every documented example runs, the option tables give each option's
//! flags, summary and default as `--help` does, and the quoted top-level help is
//! the real one.

use std::{
    collections::BTreeMap,
    fs,
    path::Path,
    process::{Command, Output},
};

#[cfg(unix)]
use git2::{Repository, Signature};
#[cfg(unix)]
use tempfile::TempDir;

use lazy_regex::regex::Regex;

mod common;
use common::section;

/// Usage synopses in the docs: they show a form, so there is nothing to run.
const SYNOPSES: [&str; 3] = [
    "gen-changelog generate [OPTIONS]",
    "gen-changelog config [OPTIONS]",
    "gen-changelog <command> --help",
];

const BIN: &str = env!("CARGO_BIN_EXE_gen-changelog");

fn docs() -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/reference.md"))
        .expect("read docs/reference.md")
}

fn guide() -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/guide.md"))
        .expect("read docs/guide.md")
}

#[cfg(unix)]
fn fixture() -> TempDir {
    let td = TempDir::new().expect("temp dir");
    let repo = Repository::init(td.path()).expect("init");
    let sig = Signature::now("Test User", "test@example.com").unwrap();
    let tree = repo
        .find_tree(repo.index().unwrap().write_tree().unwrap())
        .unwrap();
    repo.commit(Some("HEAD"), &sig, &sig, "feat: first", &tree, &[])
        .unwrap();
    td
}

fn run(args: &[&str], dir: &Path) -> Output {
    Command::new(BIN)
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("run gen-changelog")
}

// The examples run through `bash`, so only this test is Unix-only.
#[cfg(unix)]
#[test]
fn every_documented_example_runs() {
    let doc = format!("{}\n{}", docs(), guide());
    let fence = Regex::new(r"(?s)```bash\n(.*?)```").unwrap();
    let bin_dir = Path::new(BIN).parent().unwrap().display().to_string();
    let path = format!("{bin_dir}:{}", std::env::var("PATH").unwrap());

    let mut ran = 0;
    for block in fence.captures_iter(&doc) {
        for line in block[1].lines().filter(|l| l.starts_with("gen-changelog ")) {
            if SYNOPSES.contains(&line) {
                continue;
            }
            let td = fixture();
            let out = Command::new("bash")
                .args(["-c", line])
                .current_dir(td.path())
                .env("PATH", &path)
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .output()
                .expect("run the example");
            assert!(
                out.status.success(),
                "`{line}` failed: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            ran += 1;
        }
    }
    assert!(ran >= 6, "found only {ran} examples to run");
}

/// An option as the help or the table gives it. The help is the source: the
/// table copies its flags, its placeholder, its summary and its default.
#[derive(Debug, PartialEq)]
struct OptionDoc {
    /// The flags and the placeholder, as in `-n, --next-version <NEXT_VERSION>`.
    flags: String,
    /// The first paragraph of the help, without a default.
    summary: String,
    /// What the help gives as the default; `-` when it gives none.
    default: String,
}

/// The long flag of `flags`, which names the option.
fn long_flag(flags: &str) -> String {
    Regex::new(r"--[\w-]+")
        .unwrap()
        .find(flags)
        .unwrap_or_else(|| panic!("no long flag in `{flags}`"))
        .as_str()
        .to_string()
}

/// The options `--help` lists, less the global `--help`, `--verbose` and
/// `--quiet`. A default is either clap's `[default: x]` or, in the summary,
/// `(default: x)` or `(default: x, and more words)`.
fn helped_options(command: &str) -> BTreeMap<String, OptionDoc> {
    let help = String::from_utf8(run(&[command, "--help"], Path::new(".")).stdout).unwrap();
    let start =
        Regex::new(r"^ {2}(?:(-\w), | {4})(--[\w-]+)((?: <[A-Z_]+>)?)(?:\.\.\.)?(?:\s{2,}(.*))?$")
            .unwrap();
    let bracket = Regex::new(r"^(.*?)\s*\[default: ([^\]]*)\]$").unwrap();
    let paren = Regex::new(r"\s*\(default: ([^,)]*)[^)]*\)").unwrap();
    let general = ["--help", "--verbose", "--quiet"];

    let mut blocks: Vec<(String, String, Vec<String>)> = Vec::new();
    let mut in_options = false;
    for line in help.lines() {
        if line == "Options:" {
            in_options = true;
        } else if in_options {
            if let Some(c) = start.captures(line) {
                let short = c
                    .get(1)
                    .map_or(String::new(), |m| format!("{}, ", m.as_str()));
                let flags = format!("{short}{}{}", &c[2], &c[3]);
                let text = c.get(4).map(|m| vec![m.as_str().to_string()]);
                blocks.push((flags, c[2].to_string(), text.unwrap_or_default()));
            } else if let Some(block) = blocks.last_mut() {
                block.2.push(line.trim().to_string());
            }
        }
    }

    let mut options = BTreeMap::new();
    for (flags, long, lines) in blocks {
        if general.contains(&long.as_str()) {
            continue;
        }
        let paragraphs: Vec<String> = lines
            .split(String::is_empty)
            .filter(|p| !p.is_empty())
            .map(|p| p.join(" "))
            .collect();
        let mut summary = paragraphs.first().cloned().unwrap_or_default();
        let mut defaults: Vec<String> = Vec::new();
        if let Some(c) = bracket.captures(&summary.clone()) {
            defaults.push(c[2].to_string());
            summary = c[1].to_string();
        }
        for p in &paragraphs[1.min(paragraphs.len())..] {
            if let Some(d) = p
                .strip_prefix("[default: ")
                .and_then(|d| d.strip_suffix(']'))
            {
                defaults.push(d.to_string());
            }
        }
        if let Some(c) = paren.captures(&summary.clone()) {
            defaults.push(c[1].trim().to_string());
            summary = paren.replace(&summary, "").to_string();
        }
        assert!(
            defaults.len() <= 1,
            "`{long}` states its default twice: {defaults:?}"
        );
        options.insert(
            long,
            OptionDoc {
                flags,
                summary,
                default: defaults.pop().unwrap_or_else(|| "-".to_string()),
            },
        );
    }
    options
}

/// The rows of an options table, keyed by long flag. The cells are the flags,
/// the description and the default, with the backticks round the flags and the
/// default taken off.
fn documented_options(text: &str) -> BTreeMap<String, OptionDoc> {
    text.lines()
        .filter(|l| l.starts_with("| `"))
        .map(|l| {
            let cells: Vec<&str> = l
                .trim()
                .trim_matches('|')
                .split('|')
                .map(str::trim)
                .collect();
            assert_eq!(3, cells.len(), "a table row has three cells: {l}");
            let flags = cells[0].trim_matches('`').to_string();
            (
                long_flag(&flags),
                OptionDoc {
                    flags,
                    summary: cells[1].to_string(),
                    default: cells[2].replace('`', ""),
                },
            )
        })
        .collect()
}

fn assert_table_matches_help(heading: &str, command: &str) {
    let doc = docs();
    let documented = documented_options(section("docs/reference.md", &doc, heading));
    let helped = helped_options(command);
    let mut problems = Vec::new();
    for (long, help) in &helped {
        match documented.get(long) {
            None => problems.push(format!("{long} is not in the table")),
            Some(row) if row != help => {
                problems.push(format!(
                    "{long}: the table has {row:?}, the help gives {help:?}"
                ));
            }
            Some(_) => {}
        }
    }
    for long in documented.keys().filter(|l| !helped.contains_key(*l)) {
        problems.push(format!("{long} is in the table but not in --help"));
    }
    assert!(
        problems.is_empty(),
        "`{command}` options differ from docs/reference.md:\n{}",
        problems.join("\n")
    );
}

#[test]
fn the_generate_options_table_matches_the_binary() {
    assert_table_matches_help("## `generate` - Generate Changelog", "generate");
}

#[test]
fn the_config_options_table_matches_the_binary() {
    assert_table_matches_help("## `config` - Configuration Management", "config");
}

#[test]
fn the_quoted_top_level_help_is_the_real_help() {
    let doc = docs();
    let overview = section("docs/reference.md", &doc, "## The help text");
    let quoted = Regex::new(r"(?s)\n\n```\n(.*?)\n```")
        .unwrap()
        .captures(overview)
        .expect("a quoted help block in the help text")[1]
        .trim()
        .to_string();
    let real = String::from_utf8(run(&["--help"], Path::new(".")).stdout).unwrap();
    assert_eq!(
        real.trim(),
        quoted,
        "docs/reference.md quotes an out-of-date --help"
    );
}
