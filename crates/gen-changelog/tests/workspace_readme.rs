//! The workspace README is written by hand, so nothing rebuilds it: these checks
//! keep it true. It introduces the workspace and the crates in it; each crate's
//! own README is built from that crate's `docs/`.

use std::{
    fs,
    path::{Path, PathBuf},
};

use lazy_regex::regex::Regex;

/// The workspace root of the crate in `crate_dir`, or `None` for a packaged
/// crate, which has no workspace around it (cargo adds `Cargo.toml.orig` to a
/// package). Anywhere else the workspace must be there, so that moving the
/// crate fails these checks and does not skip them.
fn workspace_root_of(crate_dir: &Path) -> Option<PathBuf> {
    if crate_dir.join("Cargo.toml.orig").exists() {
        return None;
    }
    let root = crate_dir
        .parent()
        .and_then(Path::parent)
        .expect("a workspace above the crate");
    let manifest = fs::read_to_string(root.join("Cargo.toml"))
        .unwrap_or_else(|e| panic!("read the workspace manifest in {}: {e}", root.display()));
    assert!(
        manifest.contains("[workspace]"),
        "{} is not a workspace root",
        root.display()
    );
    Some(root.to_path_buf())
}

fn workspace_root() -> Option<PathBuf> {
    workspace_root_of(Path::new(env!("CARGO_MANIFEST_DIR")))
}

fn readme(root: &Path) -> String {
    fs::read_to_string(root.join("README.md")).expect("read the workspace README")
}

/// The workspace members as `(directory, package name)`.
fn members(root: &Path) -> Vec<(String, String)> {
    let manifest: toml::Table =
        toml::from_str(&fs::read_to_string(root.join("Cargo.toml")).unwrap()).unwrap();
    manifest["workspace"]["members"]
        .as_array()
        .expect("workspace members")
        .iter()
        .map(|member| {
            let dir = member.as_str().unwrap().to_string();
            assert!(!dir.contains('*'), "{dir}: list each member by path");
            let crate_manifest: toml::Table =
                toml::from_str(&fs::read_to_string(root.join(&dir).join("Cargo.toml")).unwrap())
                    .unwrap();
            let name = crate_manifest["package"]["name"]
                .as_str()
                .unwrap()
                .to_string();
            (dir, name)
        })
        .collect()
}

/// Every link target in a document: inline links and images, and the
/// definitions of reference links.
fn link_targets(doc: &str) -> Vec<String> {
    let inline = Regex::new(r"\]\(([^)\s]+)[^)]*\)").unwrap();
    let reference = Regex::new(r"(?m)^\[[^\]]+\]:\s*(\S+)").unwrap();
    inline
        .captures_iter(doc)
        .chain(reference.captures_iter(doc))
        .map(|c| c[1].trim_matches(['<', '>']).to_string())
        .collect()
}

#[test]
fn the_workspace_readme_lists_every_crate_and_links_its_readme() {
    let Some(root) = workspace_root() else { return };
    let doc = readme(&root);
    let targets = link_targets(&doc);

    for (dir, name) in members(&root) {
        assert!(
            doc.lines()
                .any(|line| line.starts_with('|') && line.contains(&format!("**{name}**"))),
            "the crates table has no row for {name}"
        );
        assert!(
            targets.contains(&format!("{dir}/README.md")),
            "no link to the README of {name} ({dir}/README.md)"
        );
    }
}

#[test]
fn every_relative_link_in_the_workspace_readme_resolves() {
    let Some(root) = workspace_root() else { return };

    for target in link_targets(&readme(&root)) {
        if target.contains("://") || target.starts_with('#') || target.starts_with("mailto:") {
            continue;
        }
        let path = target.split('#').next().unwrap();
        assert!(
            root.join(path).exists(),
            "the workspace README links to {target}, which does not exist"
        );
    }
}

#[test]
fn the_links_name_this_repository_and_its_crates() {
    let Some(root) = workspace_root() else { return };
    let doc = readme(&root);
    let crates: Vec<String> = members(&root).into_iter().map(|(_, name)| name).collect();

    // The CircleCI badge names the repository as `gh/<owner>/<repository>`.
    let repository = Regex::new(
        r"(?:github\.com|raw\.githubusercontent\.com|circleci\.com/(?:[\w-]+/)*gh)/([^/\s)\]]+)/gen-changelog",
    )
    .unwrap();
    for found in repository.captures_iter(&doc) {
        assert_eq!(
            &found[1], "jerus-org",
            "{} is not this repository's organisation",
            &found[0]
        );
    }

    let registry = Regex::new(r"crates\.io/crates/([\w-]+)").unwrap();
    for found in registry.captures_iter(&doc) {
        assert!(
            crates.contains(&found[1].to_string()),
            "{} is not a crate of this workspace",
            &found[0]
        );
    }
}

fn rust_version(root: &Path) -> String {
    let manifest: toml::Table =
        toml::from_str(&fs::read_to_string(root.join("Cargo.toml")).unwrap()).unwrap();
    manifest["workspace"]["package"]["rust-version"]
        .as_str()
        .expect("workspace.package.rust-version")
        .to_string()
}

#[test]
fn the_rust_version_badge_matches_the_manifest() {
    let Some(root) = workspace_root() else { return };
    let version = rust_version(&root);
    let doc = readme(&root);

    let badge = Regex::new(r"img\.shields\.io/badge/rust-([\d.]+)\+").unwrap();
    assert_eq!(
        &badge.captures(&doc).expect("a Rust version badge")[1],
        version.as_str(),
        "the badge image names a different Rust version from rust-version"
    );
    assert!(
        doc.contains(&format!("[![Rust {version}+]")),
        "the badge text does not name Rust {version}"
    );
}

#[test]
fn every_reference_link_has_a_definition() {
    let Some(root) = workspace_root() else { return };
    let doc = readme(&root);

    let defined: Vec<String> = Regex::new(r"(?m)^\[([^\]]+)\]:")
        .unwrap()
        .captures_iter(&doc)
        .map(|c| c[1].to_lowercase())
        .collect();
    for used in Regex::new(r"\]\[([^\]]+)\]").unwrap().captures_iter(&doc) {
        assert!(
            defined.contains(&used[1].to_lowercase()),
            "the reference link [{}] has no definition",
            &used[1]
        );
    }
}

#[test]
fn a_packaged_crate_has_no_workspace_to_check() {
    let td = tempfile::TempDir::new().unwrap();
    fs::write(td.path().join("Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();
    let crate_dir = td.path().join("crates").join("a");
    fs::create_dir_all(&crate_dir).unwrap();
    fs::write(crate_dir.join("Cargo.toml.orig"), "").unwrap();

    assert_eq!(None, workspace_root_of(&crate_dir));
}

#[test]
fn a_crate_in_a_workspace_finds_its_root() {
    let td = tempfile::TempDir::new().unwrap();
    fs::write(td.path().join("Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();
    let crate_dir = td.path().join("crates").join("a");
    fs::create_dir_all(&crate_dir).unwrap();

    assert_eq!(Some(td.path().to_path_buf()), workspace_root_of(&crate_dir));
}

#[test]
#[should_panic(expected = "workspace manifest")]
fn a_crate_with_no_workspace_around_it_is_an_error() {
    let td = tempfile::TempDir::new().unwrap();
    let crate_dir = td.path().join("crates").join("a");
    fs::create_dir_all(&crate_dir).unwrap();

    workspace_root_of(&crate_dir);
}
