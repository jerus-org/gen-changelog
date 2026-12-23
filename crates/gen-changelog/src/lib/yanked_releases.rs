//! The releases that were yanked.
//!
//! A yanked release stays in the change log, and its heading is marked
//! `[YANKED]`. Which releases were yanked is not in the repository's history, so
//! it is read from a file of its own, which a person or a tool can write.

use std::{collections::BTreeSet, path::Path};

use semver::{BuildMetadata, Version};
use serde::Deserialize;

use crate::Error;

/// The name of the file of yanked versions that is read from the current
/// directory when no other is given.
pub const DEFAULT_YANKED_FILENAME: &str = "yanked.toml";

/// The versions of the releases that were yanked.
///
/// # File format
///
/// A TOML file with one key, `yanked`, a list of versions:
///
/// ```toml
/// yanked = ["0.1.3", "0.2.0"]
/// ```
///
/// A version is written as a semantic version, without a prefix. Build metadata
/// does not tell versions apart, so `1.0.0` also names the release `1.0.0+5`.
/// Any other key is an error, so that a misspelt key does not silently mark
/// nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct YankedReleases {
    versions: BTreeSet<Version>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct YankedFile {
    #[serde(default)]
    yanked: Vec<String>,
}

impl YankedReleases {
    /// The yanked releases named by `versions`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidYankedVersion`] when a version is not a semantic version.
    pub fn new<I, S>(versions: I) -> Result<Self, Error>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let versions = versions
            .into_iter()
            .map(|text| {
                let text = text.as_ref();
                Version::parse(text)
                    .map(|version| without_build(&version))
                    .map_err(|e| Error::InvalidYankedVersion(text.to_string(), e.to_string()))
            })
            .collect::<Result<_, _>>()?;

        Ok(YankedReleases { versions })
    }

    /// Reads the yanked releases from the TOML in `text`.
    ///
    /// # Errors
    ///
    /// An error when `text` is not valid TOML of the expected shape, or names a
    /// version that is not a semantic version.
    pub fn from_toml(text: &str) -> Result<Self, Error> {
        let file: YankedFile = toml::from_str(text)?;

        Self::new(file.yanked)
    }

    /// Reads the yanked releases from the file at `path`.
    ///
    /// # Errors
    ///
    /// An error when the file cannot be read or is not valid; see
    /// [`from_toml`](Self::from_toml).
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, Error> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path).map_err(|e| {
            Error::IOError(std::io::Error::new(
                e.kind(),
                format!("{}: {e}", path.display()),
            ))
        })?;

        Self::from_toml(&text)
    }

    /// Reads the yanked releases from the default file
    /// ([`DEFAULT_YANKED_FILENAME`]) in the current directory, and has none when
    /// there is no such file.
    ///
    /// # Errors
    ///
    /// An error when the file exists but is not valid.
    pub fn from_file_or_default() -> Result<Self, Error> {
        let file = Path::new(DEFAULT_YANKED_FILENAME);
        if file.is_file() {
            Self::from_file(file)
        } else {
            Ok(Self::default())
        }
    }

    /// Whether the release of `version` was yanked.
    pub(crate) fn contains(&self, version: &Version) -> bool {
        self.versions.contains(&without_build(version))
    }

    /// The yanked versions that are not among `releases`.
    pub(crate) fn unmatched(&self, releases: &BTreeSet<Version>) -> Vec<Version> {
        let releases: BTreeSet<Version> = releases.iter().map(without_build).collect();

        self.versions
            .iter()
            .filter(|version| !releases.contains(version))
            .cloned()
            .collect()
    }
}

/// The version without its build metadata.
fn without_build(version: &Version) -> Version {
    Version {
        build: BuildMetadata::EMPTY,
        ..version.clone()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use semver::Version;
    use tempfile::TempDir;

    use super::YankedReleases;
    use crate::Error;

    fn version(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    #[test]
    fn a_list_of_versions_is_read() {
        let yanked = YankedReleases::from_toml("yanked = [\"0.1.3\", \"1.0.0-rc.1\"]\n").unwrap();

        assert!(yanked.contains(&version("0.1.3")));
        assert!(yanked.contains(&version("1.0.0-rc.1")));
        assert!(!yanked.contains(&version("0.1.4")));
    }

    #[test]
    fn an_empty_file_or_list_yanks_nothing() {
        for text in ["", "yanked = []\n", "# nothing yanked yet\n"] {
            let yanked = YankedReleases::from_toml(text).unwrap();
            assert!(!yanked.contains(&version("0.1.0")), "{text:?}");
        }
    }

    #[test]
    fn a_version_that_is_not_semantic_is_an_error() {
        for text in [
            "yanked = [\"v0.1.3\"]\n",
            "yanked = [\"0.1\"]\n",
            "yanked = [\"x\"]\n",
        ] {
            let error = YankedReleases::from_toml(text).unwrap_err();
            assert!(
                matches!(error, Error::InvalidYankedVersion(..)),
                "{text:?}: {error}"
            );
        }
        let error = YankedReleases::from_toml("yanked = [\"v0.1.3\"]\n").unwrap_err();
        assert!(error.to_string().contains("`v0.1.3`"), "{error}");
    }

    #[test]
    fn another_key_is_an_error() {
        let error = YankedReleases::from_toml("yank = [\"0.1.3\"]\n").unwrap_err();

        assert!(matches!(error, Error::TomlDeError(_)), "{error}");
    }

    #[test]
    fn the_versions_can_be_given_directly() {
        let yanked = YankedReleases::new(["0.2.0"]).unwrap();

        assert!(yanked.contains(&version("0.2.0")));
        assert!(YankedReleases::new(["nope"]).is_err());
    }

    #[test]
    fn a_file_is_read_and_a_missing_file_is_an_error() {
        let td = TempDir::new().unwrap();
        let path = td.path().join("yanked.toml");
        std::fs::write(&path, "yanked = [\"0.3.0\"]\n").unwrap();

        let yanked = YankedReleases::from_file(&path).unwrap();
        assert!(yanked.contains(&version("0.3.0")));

        let missing = YankedReleases::from_file(td.path().join("none.toml")).unwrap_err();
        assert!(matches!(missing, Error::IOError(_)), "{missing}");
    }

    /// Build metadata does not make another version: `1.0.0+build.5` is the
    /// release `1.0.0`, as it is in a registry.
    #[test]
    fn build_metadata_does_not_tell_versions_apart() {
        let plain = YankedReleases::new(["1.0.0"]).unwrap();
        assert!(plain.contains(&version("1.0.0+build.5")));

        let with_metadata = YankedReleases::new(["1.0.0+build.5"]).unwrap();
        assert!(with_metadata.contains(&version("1.0.0")));

        let releases: BTreeSet<Version> = [version("1.0.0+other")].into();
        assert!(plain.unmatched(&releases).is_empty());
    }

    #[test]
    fn a_file_that_cannot_be_read_is_named_in_the_error() {
        let td = TempDir::new().unwrap();

        let error = YankedReleases::from_file(td.path().join("other-yanked.toml")).unwrap_err();

        assert!(error.to_string().contains("other-yanked.toml"), "{error}");
    }

    #[test]
    fn the_versions_that_are_not_releases_are_reported() {
        let yanked = YankedReleases::new(["0.1.0", "0.9.9"]).unwrap();
        let releases: BTreeSet<Version> = [version("0.1.0"), version("0.2.0")].into();

        assert_eq!(yanked.unmatched(&releases), vec![version("0.9.9")]);
    }
}
