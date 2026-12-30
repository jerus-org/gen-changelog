//! The documents the README and the crate docs are built from must stay true:
//! the sample configuration loads, and the install snippet is kept current by
//! the release.

use std::{
    fs,
    path::{Path, PathBuf},
};

use gen_changelog::ChangeLogConfig;
use lazy_regex::regex::Regex;
use tempfile::TempDir;

mod common;
use common::after_heading;

fn crate_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn read(relative: &str) -> String {
    fs::read_to_string(crate_dir().join(relative))
        .unwrap_or_else(|e| panic!("read {relative}: {e}"))
}

/// The first fenced `toml` block after `heading`.
fn sample_config(name: &str, doc: &str, heading: &str) -> String {
    let after = after_heading(name, doc, heading);
    Regex::new(r"(?s)```toml\n(.*?)```")
        .unwrap()
        .captures(after)
        .expect("a toml block after the heading")[1]
        .to_string()
}

#[test]
fn the_sample_configuration_in_each_document_loads() {
    for (doc, heading) in [
        ("docs/lib.md", "### Configuration File"),
        ("docs/guide.md", "## Configuration"),
    ] {
        let td = TempDir::new().unwrap();
        let file = td.path().join("gen-changelog.toml");
        fs::write(&file, sample_config(doc, &read(doc), heading)).unwrap();
        if let Err(e) = ChangeLogConfig::from_file(file.to_str().unwrap()) {
            panic!("the sample configuration in {doc} does not load: {e}");
        }
    }
}

fn documents() -> Vec<PathBuf> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|e| e == "md") {
                out.push(path);
            }
        }
    }
    let mut out = Vec::new();
    walk(&crate_dir().join("docs"), &mut out);
    // `docs/pdf` is a separate, unreferenced rendering (#374).
    out.retain(|p| !p.starts_with(crate_dir().join("docs/pdf")));
    out
}

/// A document that quotes the crate's version is rewritten by the release only
/// if `release.toml` names it. The generated `README.md` does not count: the
/// release hook rebuilds it from the documents after the replacements run.
#[test]
fn every_document_that_quotes_the_version_is_updated_by_the_release() {
    let release: toml::Table = toml::from_str(&read("release.toml")).expect("parse release.toml");
    let replacements = release["pre-release-replacements"]
        .as_array()
        .expect("pre-release-replacements");
    let quote = Regex::new(r#"gen-changelog = "\d+\.\d+\.\d+""#).unwrap();

    for doc in documents() {
        let text = fs::read_to_string(&doc).unwrap();
        if !quote.is_match(&text) {
            continue;
        }
        // `release.toml` writes paths with `/` on every platform.
        let relative = doc
            .strip_prefix(crate_dir())
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let rule = replacements
            .iter()
            .find(|r| r["file"].as_str() == Some(relative.as_str()))
            .unwrap_or_else(|| panic!("release.toml does not update {relative}"));

        let search = Regex::new(rule["search"].as_str().unwrap()).unwrap();
        let found = search.find_iter(&text).count();
        let exactly = rule.get("exactly").and_then(|v| v.as_integer());
        assert_eq!(
            exactly,
            Some(1),
            "the {relative} replacement must say `exactly = 1`, or a miss is silent"
        );
        assert_eq!(1, found, "the {relative} replacement matches {found} times");
    }
}
