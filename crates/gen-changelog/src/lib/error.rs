use thiserror::Error;

/// Error messages for the gen-changelog crate
#[derive(Debug, Error)]
pub enum Error {
    /// url not found
    #[error("url not found")]
    UrlNotFound,
    /// capture groups not found
    #[error("capture groups not found")]
    CapturesNotFound,
    /// owner not found in capture group
    #[error("owner not found in capture group")]
    OwnerNotFound,
    /// repo not found in capture group
    #[error("repo not found in capture group")]
    RepoNotFound,
    /// no rust package found in repository
    #[error("no rust package found in repository")]
    NoPackageFound,
    /// Error from the git2 crate
    #[error("Git2 says: {0}")]
    Git2Error(#[from] git2::Error),
    /// Error from the std io
    #[error("io error: {0}")]
    IOError(#[from] std::io::Error),
    /// Error from the toml serializer
    #[error("toml serializer error: {0}")]
    TomlSerError(#[from] toml::ser::Error),
    /// Error from the toml serializer
    #[error("toml deserializer error: {0}")]
    TomlDeError(#[from] toml::de::Error),
    /// Error from the cargo_crate
    #[error("cargo toml error: {0}")]
    CargoTomlError(#[from] cargo_toml::Error),
    /// A yanked version is not a semantic version
    #[error("yanked version `{0}` is not a semantic version: {1}")]
    InvalidYankedVersion(String, String),
    /// An advisory template is not a valid regular expression
    #[error("advisory template `{0}` is not a valid regular expression: {1}")]
    InvalidAdvisoryTemplate(String, String),

    /// A dependency collapse pattern is not a valid regular expression, or has
    /// no group named `crate`
    #[error("dependency collapse pattern `{0}` is not valid: {1}")]
    InvalidCollapsePattern(String, String),
    // /// Error from the regex crate
    // #[error("Regex says: {0}")]
    // RegexError(#[from] regex::Error),
}
