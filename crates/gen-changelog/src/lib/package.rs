use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use cargo_toml::Manifest;
use lazy_regex::{Lazy, Regex, lazy_regex};

use crate::Error;

mod lock;

/// Regular expression pattern for update rust crate commits.
///
/// Captures named groups:
/// - `crate`: The name of the crate updated
static CRATE: Lazy<Regex> = lazy_regex!(r"^.+update rust crate (?P<crate>[\w-]+).+$");

/// A RustPackage structure that contains key data from the rust package
/// manifest.
///
/// A RustPackage consists of:
/// - the root of the package source relative to the workspace
/// - a list of the dependencies used by the package in the workspace
#[derive(Debug, Clone, Default)]
pub struct RustPackage {
    /// The name of the package, which is its entry in `Cargo.lock`
    pub name: String,
    pub root: String,
    pub dependencies: Vec<String>,
}

impl RustPackage {
    fn new(name: String, root: String, dependencies: Vec<String>) -> RustPackage {
        RustPackage {
            name,
            root,
            dependencies,
        }
    }

    /// Test to determine if a commit is related to the rust package
    ///
    /// # Returns
    ///
    /// - true or false
    ///
    /// # Inputs
    ///
    /// - subject - the subject line of the commit
    /// - files_in_commit - a list of the files changed in the commit
    ///
    /// # Tests
    ///
    /// ## Update to dependency
    ///
    /// True if the `subject` indicates an update to a crate on which this
    /// package depends.
    ///
    /// ## Files in the package
    ///
    /// True if any of the files changed in the commit are located in the
    /// package's directory tree.
    pub fn is_related_to_package(&self, subject: &str, files_in_commit: Vec<PathBuf>) -> bool {
        if self.is_update_to_package_dependency(subject) {
            if !log::log_enabled!(log::Level::Debug) {
                log::debug!("Commit is an update to a dependency");
            }
            if !log::log_enabled!(log::Level::Trace) {
                log::trace!("Commit is an update to a dependency ({subject})");
            }
            return true;
        }

        if self.is_commit_to_package_file(files_in_commit) {
            if !log::log_enabled!(log::Level::Debug) {
                log::debug!("File in package directory tree");
            }
            if !log::log_enabled!(log::Level::Trace) {
                log::trace!("File in package directory tree ({})", self.root);
            }
            return true;
        }

        log::trace!(
            "Commit is not related to the {} package",
            self.root
                .split('/')
                .next_back()
                .unwrap_or("***not found***")
        );
        false
    }

    /// Test to determine if a commit changes what the package is built with,
    /// judged by the workspace `Cargo.lock` and `Cargo.toml`.
    ///
    /// `files_in_commit` are the files the commit changes and `root` holds the
    /// two workspace files before and after it.
    ///
    /// # Tests
    ///
    /// ## The lock file changes
    ///
    /// True if the crates the package resolves to, directly or through another
    /// crate, differ between the two: one is added, removed or has another
    /// version. A lock file that is missing on one side has no crates. A lock
    /// file that cannot be read, or a package without a name, cannot be told
    /// from a change, so the commit is related.
    ///
    /// ## No lock file
    ///
    /// True if the repository has no lock file and the commit changes the
    /// `[workspace.dependencies]` of the workspace `Cargo.toml`, which is then
    /// the only record of a change in the dependencies a member inherits. A
    /// manifest that cannot be read is related.
    pub(crate) fn is_related_through_lock(
        &self,
        files_in_commit: &[PathBuf],
        root: &RootFiles,
    ) -> bool {
        let touches = |name| files_in_commit.iter().any(|f| f == Path::new(name));

        if touches("Cargo.lock") {
            return self.lock_changes_what_is_used(
                root.lock_before.as_deref(),
                root.lock_after.as_deref(),
            );
        }

        root.lock_after.is_none()
            && touches("Cargo.toml")
            && workspace_dependencies_differ(
                root.manifest_before.as_deref(),
                root.manifest_after.as_deref(),
            )
    }

    fn lock_changes_what_is_used(&self, before: Option<&str>, after: Option<&str>) -> bool {
        if self.name.is_empty() {
            log::warn!("the package has no name, so every change to Cargo.lock is related to it");
            return true;
        }

        let resolve = |lock: Option<&str>| match lock {
            Some(text) => lock::resolved_crates(text, &self.name).map(Some),
            None => Ok(None),
        };

        match (resolve(before), resolve(after)) {
            (Ok(before), Ok(after)) => before.unwrap_or_default() != after.unwrap_or_default(),
            (Err(e), _) | (_, Err(e)) => {
                log::warn!(
                    "Cargo.lock cannot be read, so its change is related to {}: {e}",
                    self.name
                );
                true
            }
        }
    }

    fn is_update_to_package_dependency(&self, subject: &str) -> bool {
        if let Some(caps) = CRATE.captures(subject) {
            self.dependencies.iter().any(|d| *d == caps[1])
        } else {
            false
        }
    }

    fn is_commit_to_package_file(&self, files_in_commit: Vec<PathBuf>) -> bool {
        let filter = &self.root;

        for file in files_in_commit {
            log::debug!("Test `{}`", file.display());

            if file.display().to_string().starts_with(filter) {
                return true;
            }
        }

        false
    }
}

/// The workspace `Cargo.lock` and `Cargo.toml` before and after a commit; a
/// file that is not there has no text.
#[derive(Debug, Default)]
pub(crate) struct RootFiles {
    pub(crate) lock_before: Option<String>,
    pub(crate) lock_after: Option<String>,
    pub(crate) manifest_before: Option<String>,
    pub(crate) manifest_after: Option<String>,
}

/// A RustPackage structure that contains key data from the rust package
/// manifest.
///
/// A RustPackage consists of:
/// - the root of the package source relative to the workspace
/// - a list of the dependencies used by the package in the workspace
///
/// # Example
#[derive(Debug, Clone)]
pub struct RustPackages {
    /// BTreeMap of the packages in the workspace by name
    pub packages_by_name: BTreeMap<String, RustPackage>,
}

/// Whether the `[workspace.dependencies]` of two workspace manifests differ.
/// A manifest that is missing has none; one that cannot be read cannot be told
/// from a difference.
fn workspace_dependencies_differ(before: Option<&str>, after: Option<&str>) -> bool {
    let dependencies = |text: Option<&str>| -> Result<Option<toml::Value>, toml::de::Error> {
        let Some(text) = text else {
            return Ok(None);
        };
        let manifest: toml::Value = toml::from_str(text)?;

        Ok(manifest
            .get("workspace")
            .and_then(|w| w.get("dependencies"))
            .cloned())
    };

    match (dependencies(before), dependencies(after)) {
        (Ok(before), Ok(after)) => before != after,
        (Err(e), _) | (_, Err(e)) => {
            log::warn!("the workspace Cargo.toml cannot be read, so its change is related: {e}");
            true
        }
    }
}

impl RustPackages {
    /// Create a RustPackages struct gathering the required data from the
    /// packages that are members of the workspace to create a `[RustPackage]`
    /// and collect into a `[BTreeMap]` identified by name.
    pub fn new(root: &Path) -> Result<RustPackages, Error> {
        log::debug!("getting the rust packages in the repository");
        let mut packages = BTreeMap::new();
        log::debug!("Starting from the root `{}`", root.display());

        // Expecting the Cargo.toml in the root to be a workspace
        let ws_toml = root.join("Cargo.toml");
        let ws = Manifest::from_path(ws_toml)?;
        if let Some(workspace) = ws.workspace {
            for member in workspace.members {
                let pkg_root = root.join(&member);
                let pkg_toml = pkg_root.join("Cargo.toml");
                let pkg_manifest = Manifest::from_path(pkg_toml)?;

                // Expecting to have a package to process and add to the list of packages
                if let Some(pkg) = pkg_manifest.package {
                    let mut dependencies: Vec<String> =
                        pkg_manifest.dependencies.keys().cloned().collect();
                    dependencies
                        .append(&mut pkg_manifest.dev_dependencies.keys().cloned().collect());
                    dependencies
                        .append(&mut pkg_manifest.build_dependencies.keys().cloned().collect());

                    let rust_package = RustPackage::new(pkg.name.clone(), member, dependencies);

                    packages.insert(pkg.name, rust_package);
                }
            }
        }

        Ok(RustPackages {
            packages_by_name: packages,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REGISTRY: &str = "registry+https://github.com/rust-lang/crates.io-index";

    /// A lock file in which `a` and `b` depend on `shared`, and `a` alone on
    /// `only-a`, at the given versions.
    fn lock(shared: &str, only_a: &str, a_version: &str) -> String {
        format!(
            r#"version = 4

[[package]]
name = "a"
version = "{a_version}"
dependencies = ["only-a", "shared"]

[[package]]
name = "b"
version = "1.0.0"
dependencies = ["shared"]

[[package]]
name = "only-a"
version = "{only_a}"
source = "{REGISTRY}"

[[package]]
name = "shared"
version = "{shared}"
source = "{REGISTRY}"
"#
        )
    }

    fn package(name: &str) -> RustPackage {
        RustPackage::new(name.into(), format!("crates/{name}"), vec![])
    }

    fn files(paths: &[&str]) -> Vec<PathBuf> {
        paths.iter().map(PathBuf::from).collect()
    }

    fn through_lock(name: &str, before: Option<&str>, after: Option<&str>) -> bool {
        let root = RootFiles {
            lock_before: before.map(str::to_string),
            lock_after: after.map(str::to_string),
            ..RootFiles::default()
        };

        package(name).is_related_through_lock(&files(&["Cargo.lock"]), &root)
    }

    /// A commit to the workspace manifest in a repository with no lock file.
    fn through_manifest(before: Option<&str>, after: Option<&str>) -> bool {
        let root = RootFiles {
            manifest_before: before.map(str::to_string),
            manifest_after: after.map(str::to_string),
            ..RootFiles::default()
        };

        package("a").is_related_through_lock(&files(&["Cargo.toml"]), &root)
    }

    #[test]
    fn a_bump_of_a_crate_the_package_uses_is_related() {
        let before = lock("1.0.0", "1.0.0", "0.1.0");
        let after = lock("1.0.1", "1.0.0", "0.1.0");

        assert!(through_lock("a", Some(&before), Some(&after)));
        assert!(through_lock("b", Some(&before), Some(&after)));
    }

    #[test]
    fn a_bump_of_a_crate_another_package_uses_is_not_related() {
        let before = lock("1.0.0", "1.0.0", "0.1.0");
        let after = lock("1.0.0", "1.0.1", "0.1.0");

        assert!(through_lock("a", Some(&before), Some(&after)));
        assert!(!through_lock("b", Some(&before), Some(&after)));
    }

    #[test]
    fn a_bump_of_the_package_itself_is_not_related() {
        let before = lock("1.0.0", "1.0.0", "0.1.0");
        let after = lock("1.0.0", "1.0.0", "0.2.0");

        assert!(!through_lock("a", Some(&before), Some(&after)));
    }

    #[test]
    fn a_lock_file_that_is_added_or_removed_is_related() {
        let text = lock("1.0.0", "1.0.0", "0.1.0");

        assert!(through_lock("a", None, Some(&text)));
        assert!(through_lock("a", Some(&text), None));
    }

    #[test]
    fn a_lock_file_that_cannot_be_read_is_related() {
        let text = lock("1.0.0", "1.0.0", "0.1.0");

        assert!(through_lock("a", Some("not = [valid"), Some(&text)));
    }

    #[test]
    fn a_package_without_a_name_is_related_when_the_lock_changes() {
        let before = lock("1.0.0", "1.0.0", "0.1.0");
        let after = lock("1.0.1", "1.0.0", "0.1.0");

        let root = RootFiles {
            lock_before: Some(before),
            lock_after: Some(after),
            ..RootFiles::default()
        };

        assert!(RustPackage::default().is_related_through_lock(&files(&["Cargo.lock"]), &root));
    }

    #[test]
    fn a_commit_that_leaves_the_lock_file_alone_is_not_related() {
        let text = lock("1.0.0", "1.0.0", "0.1.0");

        let root = RootFiles {
            lock_before: Some(text.clone()),
            lock_after: Some(text),
            manifest_before: Some("[workspace]\n".into()),
            manifest_after: Some("[workspace]\n# note\n".into()),
        };

        assert!(!package("a").is_related_through_lock(&files(&["Cargo.toml", "README.md"]), &root));
    }

    #[test]
    fn without_a_lock_file_the_workspace_dependencies_are_the_record() {
        let before = "[workspace]\nmembers = [\"crates/a\"]\n\n[workspace.dependencies]\nserde = \"1.0.0\"\n";
        let after = before.replace("1.0.0", "1.0.1");

        assert!(through_manifest(Some(before), Some(&after)));
        assert!(through_manifest(
            Some("[workspace]\n"),
            Some("[workspace]\n\n[workspace.dependencies]\nserde = \"1\"\n")
        ));
    }

    #[test]
    fn without_a_lock_file_another_change_to_the_workspace_manifest_is_not_related() {
        let before = "[workspace]\nmembers = [\"crates/a\"]\n\n[workspace.dependencies]\nserde = \"1.0.0\"\n";
        let after = before.replace("[\"crates/a\"]", "[\"crates/a\", \"crates/b\"]");

        assert!(!through_manifest(Some(before), Some(&after)));
        assert!(!through_manifest(None, Some("[workspace]\nmembers = []\n")));
    }

    #[test]
    fn without_a_lock_file_a_manifest_that_cannot_be_read_is_related() {
        assert!(through_manifest(
            Some("not = [valid"),
            Some("[workspace]\n")
        ));
    }

    #[test]
    fn another_file_in_the_commit_is_not_related() {
        let package = package("a");
        let root = RootFiles::default();

        assert!(!package.is_related_through_lock(&files(&["README.md"]), &root));
        assert!(!package.is_related_through_lock(&files(&["crates/b/Cargo.toml"]), &root));
    }
}
