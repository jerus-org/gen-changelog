//! Tests of the release tooling read files that only the workspace has: the
//! published crate does not ship `release.toml` or `release-hook.sh`. Such a
//! test is skipped in the unpacked package, and only there, so that a file
//! that goes missing in the workspace still fails it.

use std::fs;

use tempfile::TempDir;

mod common;

fn crate_dir(files: &[&str]) -> TempDir {
    let td = TempDir::new().unwrap();
    for file in files {
        fs::write(td.path().join(file), "").unwrap();
    }
    td
}

/// Cargo writes `Cargo.toml.orig` into every package, and a checkout has none.
#[test]
fn a_crate_with_cargo_toml_orig_is_the_package() {
    assert!(common::packaged(crate_dir(&["Cargo.toml.orig"]).path()));
    assert!(!common::packaged(crate_dir(&[]).path()));
}

#[test]
fn the_package_skips_a_file_it_does_not_ship() {
    let td = crate_dir(&["Cargo.toml.orig"]);
    assert!(common::skip_without(td.path(), "release.toml"));
}

#[test]
fn the_package_does_not_skip_a_file_it_has() {
    let td = crate_dir(&["Cargo.toml.orig", "release.toml"]);
    assert!(!common::skip_without(td.path(), "release.toml"));
}

/// In the workspace a missing file is a failure, not a skip.
#[test]
fn the_workspace_never_skips() {
    let td = crate_dir(&[]);
    assert!(!common::skip_without(td.path(), "release.toml"));
}
