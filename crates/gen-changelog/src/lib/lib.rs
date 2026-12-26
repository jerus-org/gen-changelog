#![cfg_attr(docsrs, feature(doc_cfg))]
#![warn(missing_docs)]
#![cfg_attr(docsrs, feature(rustdoc_missing_doc_code_examples))]
#![cfg_attr(docsrs, warn(rustdoc::invalid_codeblock_attributes))]
#![doc = include_str!("../../docs/lib.md")]

mod change_log;
mod change_log_config;
mod error;
mod package;
mod yanked_releases;

#[cfg(test)]
pub(crate) mod test_utils;

pub use change_log::{ChangeLog, ChangeLogBuilder, DEFAULT_CHANGELOG_FILENAME};
pub use change_log_config::{ChangeLogConfig, EntryPrefix, ReleasePattern};
pub use error::Error;
pub use package::RustPackages;
pub use yanked_releases::{DEFAULT_YANKED_FILENAME, YankedReleases};

// Compiles the examples in the README source, so that they cannot go stale.
#[cfg(doctest)]
#[doc = include_str!("../../docs/readme/lib.md")]
struct ReadmeLibraryExamples;
