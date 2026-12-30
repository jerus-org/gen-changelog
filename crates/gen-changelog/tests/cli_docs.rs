//! The CLI reference in `docs/main.md` (the guide the crate README links to) must match
//! the binary: every documented example runs, the option tables list exactly
//! the options `--help` lists, and the quoted top-level help is the real one.

use std::{
    collections::BTreeSet,
    fs,
    path::Path,
    process::{Command, Output},
};

#[cfg(unix)]
use git2::{Repository, Signature};
#[cfg(unix)]
use tempfile::TempDir;

use lazy_regex::regex::Regex;

/// Usage synopses in the docs: they show a form, so there is nothing to run.
const SYNOPSES: [&str; 3] = [
    "gen-changelog generate [OPTIONS]",
    "gen-changelog config [OPTIONS]",
    "gen-changelog <command> --help",
];

const BIN: &str = env!("CARGO_BIN_EXE_gen-changelog");

fn docs() -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/main.md"))
        .expect("read docs/main.md")
}

/// The text from `heading` to the next heading of the same or a higher level.
fn section<'a>(doc: &'a str, heading: &str) -> &'a str {
    let start = doc
        .find(heading)
        .unwrap_or_else(|| panic!("docs/main.md has no `{heading}`"));
    let level = heading.chars().take_while(|c| *c == '#').count();
    let rest = &doc[start + heading.len()..];
    let stop = Regex::new(&format!(r"(?m)^#{{1,{level}}} "))
        .unwrap()
        .find(rest)
        .map_or(rest.len(), |m| m.start());
    &rest[..stop]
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
    let doc = docs();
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

/// The options in the first column of the table in `text`, each as its short
/// flag (if any) and long flag, for example `-r --releases` or `--name`.
fn documented_flags(text: &str) -> BTreeSet<String> {
    let flag = Regex::new(r"(?:^|[\s,`])(--?[A-Za-z][\w-]*)").unwrap();
    text.lines()
        .filter(|l| l.starts_with("| `"))
        .map(|l| {
            let first = l.split('|').nth(1).unwrap_or("");
            flag.captures_iter(first)
                .map(|c| c[1].to_string())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

/// The options `--help` lists, less the global `--help`, `--verbose` and
/// `--quiet`, in the same form as `documented_flags`.
fn helped_flags(command: &str) -> BTreeSet<String> {
    let help = String::from_utf8(run(&[command, "--help"], Path::new(".")).stdout).unwrap();
    let flag = Regex::new(r"(?m)^\s+(?:(-\w), )?(--[\w-]+)").unwrap();
    let general = ["--help", "--verbose", "--quiet"];
    flag.captures_iter(&help)
        .filter(|c| !general.contains(&&c[2]))
        .map(|c| match c.get(1) {
            Some(short) => format!("{} {}", short.as_str(), &c[2]),
            None => c[2].to_string(),
        })
        .collect()
}

fn assert_table_matches_help(heading: &str, command: &str) {
    let doc = docs();
    let documented = documented_flags(section(&doc, heading));
    let helped = helped_flags(command);
    let missing: Vec<_> = helped.difference(&documented).collect();
    let unknown: Vec<_> = documented.difference(&helped).collect();
    assert!(
        missing.is_empty() && unknown.is_empty(),
        "`{command}` options differ from docs/main.md: not documented {missing:?}; documented but not in --help {unknown:?}"
    );
}

#[test]
fn the_generate_options_table_matches_the_binary() {
    assert_table_matches_help("#### `generate` - Generate Changelog", "generate");
}

#[test]
fn the_config_options_table_matches_the_binary() {
    assert_table_matches_help("#### `config` - Configuration Management", "config");
}

#[test]
fn the_quoted_top_level_help_is_the_real_help() {
    let doc = docs();
    let overview = section(&doc, "### Overview");
    let quoted = Regex::new(r"(?s)\n\n```\n(.*?)\n```")
        .unwrap()
        .captures(overview)
        .expect("a quoted help block in the Overview")[1]
        .trim()
        .to_string();
    let real = String::from_utf8(run(&["--help"], Path::new(".")).stdout).unwrap();
    assert_eq!(
        real.trim(),
        quoted,
        "docs/main.md quotes an out-of-date --help"
    );
}
