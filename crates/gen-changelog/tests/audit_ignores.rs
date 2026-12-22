//! `.cargo/audit.toml` ignores the advisories that `deny.toml` ignores, and no
//! others.

use std::{collections::BTreeSet, fs, path::PathBuf};

fn workspace_file(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

/// The advisory ids in the `[advisories].ignore` list of the TOML in `text`,
/// whether each entry is an id or a table with an `id`; none without a list.
fn ignored_ids(text: &str) -> BTreeSet<String> {
    let doc: toml::Value = toml::from_str(text).unwrap();
    let Some(ignore) = doc
        .get("advisories")
        .and_then(|advisories| advisories.get("ignore"))
        .and_then(toml::Value::as_array)
    else {
        return BTreeSet::new();
    };
    ignore
        .iter()
        .map(|entry| match entry {
            toml::Value::String(id) => id.clone(),
            toml::Value::Table(table) => table["id"].as_str().unwrap().to_string(),
            other => panic!("unexpected ignore entry: {other}"),
        })
        .collect()
}

/// `deny.toml` is the single source of truth: `.cargo/audit.toml` is derived
/// from it by `jci-audit sync`, so the two ignore lists are the same.
#[test]
fn audit_toml_ignores_what_deny_toml_ignores() {
    let Ok(deny) = fs::read_to_string(workspace_file("deny.toml")) else {
        // Not in a checkout of the workspace, as in the packaged crate.
        return;
    };
    let audit = fs::read_to_string(workspace_file(".cargo/audit.toml"))
        .expect("`.cargo/audit.toml` is missing: run `jci-audit sync`");

    assert_eq!(
        ignored_ids(&audit),
        ignored_ids(&deny),
        "`.cargo/audit.toml` has drifted from `deny.toml`: run `jci-audit sync`"
    );
}
