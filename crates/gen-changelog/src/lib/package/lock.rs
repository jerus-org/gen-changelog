//! The crates a package resolves to, as `Cargo.lock` records them.

use std::collections::BTreeSet;

use serde::Deserialize;

/// A crate from a registry or a repository, as the lock file resolves it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct ResolvedCrate {
    pub(super) name: String,
    pub(super) version: String,
    pub(super) source: String,
}

/// Every crate that `package` resolves to in `lock`, directly or through
/// another crate.
///
/// The package itself and the crates that come from a path, such as the other
/// members of the workspace, are walked but not listed, so that a release
/// bumping a member's own version is not a change to what the package uses.
pub(super) fn resolved_crates(
    lock: &str,
    package: &str,
) -> Result<BTreeSet<ResolvedCrate>, toml::de::Error> {
    let lock: LockFile = toml::from_str(lock)?;

    let mut listed = BTreeSet::new();
    let mut walked = BTreeSet::new();
    let mut pending: Vec<&LockPackage> = lock
        .package
        .iter()
        .filter(|p| p.name == package && p.source.is_none())
        .collect();

    while let Some(current) = pending.pop() {
        if !walked.insert((&current.name, &current.version, &current.source)) {
            continue;
        }
        if current.source.is_some() {
            listed.insert(ResolvedCrate {
                name: current.name.clone(),
                version: current.version.clone(),
                source: current.source.clone().unwrap_or_default(),
            });
        }
        for dependency in &current.dependencies {
            pending.extend(lock.matching(dependency));
        }
    }

    Ok(listed)
}

/// The parts of `Cargo.lock` that say what depends on what.
#[derive(Debug, Deserialize)]
struct LockFile {
    #[serde(default)]
    package: Vec<LockPackage>,
}

#[derive(Debug, Deserialize)]
struct LockPackage {
    name: String,
    version: String,
    source: Option<String>,
    #[serde(default)]
    dependencies: Vec<String>,
}

impl LockFile {
    /// The packages a dependency entry names: `name`, `name version` or
    /// `name version (source)`. The longer forms are used when the lock holds
    /// more than one version of the crate.
    fn matching<'a>(&'a self, dependency: &'a str) -> impl Iterator<Item = &'a LockPackage> {
        let mut parts = dependency.splitn(3, ' ');
        let name = parts.next().unwrap_or_default();
        let version = parts.next();
        let source = parts
            .next()
            .map(|s| s.trim_start_matches('(').trim_end_matches(')'));

        self.package.iter().filter(move |p| {
            p.name == name
                && version.is_none_or(|v| p.version == v)
                && source.is_none_or(|s| p.source.as_deref() == Some(s))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REGISTRY: &str = "registry+https://github.com/rust-lang/crates.io-index";

    fn names(crates: &BTreeSet<ResolvedCrate>) -> Vec<String> {
        crates
            .iter()
            .map(|c| format!("{} {}", c.name, c.version))
            .collect()
    }

    fn lock(packages: &[(&str, &str, bool, &[&str])]) -> String {
        let mut text = String::from("version = 4\n");
        for (name, version, from_registry, dependencies) in packages {
            text.push_str(&format!(
                "\n[[package]]\nname = \"{name}\"\nversion = \"{version}\"\n"
            ));
            if *from_registry {
                text.push_str(&format!("source = \"{REGISTRY}\"\n"));
            }
            if !dependencies.is_empty() {
                text.push_str("dependencies = [\n");
                for d in *dependencies {
                    text.push_str(&format!(" \"{d}\",\n"));
                }
                text.push_str("]\n");
            }
        }
        text
    }

    #[test]
    fn direct_and_indirect_crates_are_listed() {
        let text = lock(&[
            ("a", "0.1.0", false, &["b", "c"]),
            ("b", "1.0.0", true, &["d"]),
            ("c", "2.0.0", true, &[]),
            ("d", "3.0.0", true, &[]),
        ]);

        let crates = resolved_crates(&text, "a").unwrap();

        assert_eq!(names(&crates), ["b 1.0.0", "c 2.0.0", "d 3.0.0"]);
        assert!(crates.iter().all(|c| c.source == REGISTRY));
    }

    #[test]
    fn the_crates_of_another_package_are_not_listed() {
        let text = lock(&[
            ("a", "0.1.0", false, &["b"]),
            ("other", "0.1.0", false, &["x"]),
            ("b", "1.0.0", true, &[]),
            ("x", "9.0.0", true, &[]),
        ]);

        assert_eq!(names(&resolved_crates(&text, "a").unwrap()), ["b 1.0.0"]);
    }

    #[test]
    fn a_member_of_the_workspace_is_walked_and_not_listed() {
        let text = lock(&[
            ("a", "0.1.0", false, &["sibling"]),
            ("sibling", "0.4.0", false, &["x"]),
            ("x", "9.0.0", true, &[]),
        ]);

        assert_eq!(names(&resolved_crates(&text, "a").unwrap()), ["x 9.0.0"]);
    }

    #[test]
    fn two_versions_of_a_crate_are_told_apart() {
        let text = lock(&[
            ("a", "0.1.0", false, &["serde 1.0.1", "b"]),
            ("b", "1.0.0", true, &["serde 2.0.0"]),
            ("serde", "1.0.1", true, &[]),
            ("serde", "2.0.0", true, &[]),
            ("serde", "3.0.0", true, &[]),
        ]);

        assert_eq!(
            names(&resolved_crates(&text, "a").unwrap()),
            ["b 1.0.0", "serde 1.0.1", "serde 2.0.0"]
        );
    }

    #[test]
    fn a_dependency_named_with_its_source_is_found() {
        let named = format!("serde 1.0.1 ({REGISTRY})");
        let text = lock(&[
            ("a", "0.1.0", false, &[named.as_str()]),
            ("serde", "1.0.1", true, &[]),
            ("serde", "2.0.0", true, &[]),
        ]);

        assert_eq!(
            names(&resolved_crates(&text, "a").unwrap()),
            ["serde 1.0.1"]
        );
    }

    #[test]
    fn a_package_that_is_not_in_the_lock_resolves_to_nothing() {
        let text = lock(&[("a", "0.1.0", false, &[])]);

        assert!(resolved_crates(&text, "missing").unwrap().is_empty());
    }

    #[test]
    fn a_cycle_is_walked_once() {
        let text = lock(&[
            ("a", "0.1.0", false, &["b"]),
            ("b", "1.0.0", true, &["c"]),
            ("c", "1.0.0", true, &["b"]),
        ]);

        assert_eq!(
            names(&resolved_crates(&text, "a").unwrap()),
            ["b 1.0.0", "c 1.0.0"]
        );
    }

    #[test]
    fn text_that_is_not_a_lock_file_is_an_error() {
        assert!(resolved_crates("not = [valid", "a").is_err());
    }
}
