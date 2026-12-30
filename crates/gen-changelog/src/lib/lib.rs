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

#[doc(hidden)]
pub use change_log::{ChangeLog, ChangeLogBuilder, DEFAULT_CHANGELOG_FILENAME};
#[doc(hidden)]
pub use change_log_config::{ChangeLogConfig, EntryPrefix, ReleasePattern};
#[doc(hidden)]
pub use error::Error;
#[doc(hidden)]
pub use package::RustPackages;
#[doc(hidden)]
pub use yanked_releases::{DEFAULT_YANKED_FILENAME, YankedReleases};
