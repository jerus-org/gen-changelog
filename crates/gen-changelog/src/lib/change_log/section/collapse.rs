//! The dependency updates of a release, listed once.
//!
//! A release has the same crate updated several times: Renovate opens a pull
//! request for each new version. The entries under `Dependencies` that match a
//! pattern are combined, and each crate appears once, at the newest version.

use lazy_regex::regex::Regex;

/// A line of the entries under `Dependencies`.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Line {
    /// The entry at this place of the titles, to print as it is.
    Entry(usize),
    /// A line that combines the updates of several crates.
    Combined(String),
}

/// The lines to print for the titles of the entries under `Dependencies`,
/// newest first. The patterns match the titles as written, so what an entry
/// shows of its prefix does not change what they recognise.
///
/// The first title of a crate is the newest: the entries of a section are in
/// the order of the commits, newest first, so a crate shows the version of its
/// newest commit, which is not always the highest version.
///
/// A title that matches none of the patterns is kept where it is. The titles
/// that match are replaced, at the place of the first, by one line that lists
/// each crate once with its newest version, or by the newest title when only
/// one crate is updated.
pub(super) fn collapse(titles: &[String], patterns: &[Regex]) -> Vec<Line> {
    // the crates in the order first seen, each with its newest title
    let mut updates: Vec<Update<'_>> = Vec::new();
    // what each title became: itself, or the place of the combined line
    let mut slots: Vec<Slot> = Vec::new();

    for (index, title) in titles.iter().enumerate() {
        match update_of(index, title, patterns) {
            None => slots.push(Slot::Title(index)),
            Some(update) => {
                if !updates.iter().any(|u| u.key == update.key) {
                    if updates.is_empty() {
                        slots.push(Slot::Updates);
                    }
                    updates.push(update);
                }
            }
        }
    }

    slots
        .into_iter()
        .map(|slot| match slot {
            Slot::Title(index) => Line::Entry(index),
            Slot::Updates => match updates.as_slice() {
                [only] => Line::Entry(only.index),
                _ => Line::Combined(format!(
                    "Updated dependencies: {}",
                    updates
                        .iter()
                        .map(Update::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                )),
            },
        })
        .collect()
}

enum Slot {
    Title(usize),
    Updates,
}

/// One crate updated by a commit.
struct Update<'a> {
    index: usize,
    // the crate in lower case, to tell one crate from another
    key: String,
    name: &'a str,
    version: Option<&'a str>,
}

impl std::fmt::Display for Update<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.version {
            Some(version) => write!(f, "{} {version}", self.name),
            None => write!(f, "{}", self.name),
        }
    }
}

/// The crate and the version that the first pattern matching `title` names.
fn update_of<'a>(index: usize, title: &'a str, patterns: &[Regex]) -> Option<Update<'a>> {
    patterns.iter().find_map(|re| {
        let caps = re.captures(title)?;
        let name = caps.name("crate")?.as_str().trim();
        if name.is_empty() {
            return None;
        }

        Some(Update {
            index,
            key: name.to_lowercase(),
            name,
            version: caps.name("version").map(|v| v.as_str()),
        })
    })
}

#[cfg(test)]
mod tests {
    use super::{Line, Regex};

    /// The text of each line, with an entry as the title it stands for.
    fn collapse(titles: &[String], patterns: &[Regex]) -> Vec<String> {
        super::collapse(titles, patterns)
            .into_iter()
            .map(|line| match line {
                Line::Entry(index) => titles[index].clone(),
                Line::Combined(text) => text,
            })
            .collect()
    }

    fn patterns() -> Vec<Regex> {
        [
            r"(?i)^\w+(?:\([^)]*\))?!?: update (?:[a-z]+ ){1,2}(?P<crate>\S+) to v?(?P<version>\S+)$",
            r"(?i)^\w+(?:\([^)]*\))?!?: bump (?P<crate>\S+) from \S+ to v?(?P<version>\S+)$",
            r"(?i)^\w+(?:\([^)]*\))?!?: (?P<crate>lock file maintenance)$",
        ]
        .iter()
        .map(|p| Regex::new(p).unwrap())
        .collect()
    }

    fn titles(list: &[&str]) -> Vec<String> {
        list.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn no_patterns_keep_every_title() {
        let list = titles(&[
            "fix(deps): update rust crate clap to 4.6.7",
            "fix(deps): update rust crate clap to 4.6.6",
        ]);

        assert_eq!(list, collapse(&list, &[]));
    }

    #[test]
    fn several_crates_are_one_line_with_their_newest_versions() {
        let list = titles(&[
            "fix(deps): update rust crate clap to 4.6.7",
            "fix(deps): update rust crate uuid to 1.29.0",
            "fix(deps): update rust crate clap to 4.6.6",
        ]);

        assert_eq!(
            titles(&["Updated dependencies: clap 4.6.7, uuid 1.29.0"]),
            collapse(&list, &patterns())
        );
    }

    #[test]
    fn one_crate_updated_twice_keeps_the_newest_title() {
        let list = titles(&[
            "fix(deps): update rust crate clap to 4.6.7",
            "fix(deps): update rust crate clap to 4.6.6",
        ]);

        assert_eq!(
            titles(&["fix(deps): update rust crate clap to 4.6.7"]),
            collapse(&list, &patterns())
        );
    }

    #[test]
    fn one_update_is_left_as_it_is() {
        let list = titles(&["fix(deps): update rust crate clap to 4.6.7"]);

        assert_eq!(list, collapse(&list, &patterns()));
    }

    #[test]
    fn a_title_that_matches_nothing_stays_where_it_is() {
        let list = titles(&[
            "dependency: bump the toolchain",
            "fix(deps): update rust crate clap to 4.6.7",
            "ci(deps): pin the orb",
            "fix(deps): update rust crate uuid to 1.29.0",
        ]);

        assert_eq!(
            titles(&[
                "dependency: bump the toolchain",
                "Updated dependencies: clap 4.6.7, uuid 1.29.0",
                "ci(deps): pin the orb",
            ]),
            collapse(&list, &patterns())
        );
    }

    #[test]
    fn a_crate_without_a_version_is_listed_by_name_once() {
        let list = titles(&[
            "chore(deps): lock file maintenance",
            "fix(deps): update rust crate clap to 4.6.7",
            "chore(deps): lock file maintenance",
        ]);

        assert_eq!(
            titles(&["Updated dependencies: lock file maintenance, clap 4.6.7"]),
            collapse(&list, &patterns())
        );
    }

    #[test]
    fn the_crate_is_matched_in_any_case() {
        let list = titles(&[
            "fix(deps): update rust crate Clap to 4.6.7",
            "fix(deps): update rust crate clap to 4.6.6",
        ]);

        assert_eq!(
            titles(&["fix(deps): update rust crate Clap to 4.6.7"]),
            collapse(&list, &patterns())
        );
    }

    #[test]
    fn a_match_with_an_empty_crate_is_left_as_it_is() {
        let patterns = [Regex::new(r"^(?P<crate>)x$").unwrap()];
        let list = titles(&["x", "x"]);

        assert_eq!(list, collapse(&list, &patterns));
    }

    #[test]
    fn the_newest_title_is_the_first_of_the_list() {
        let list = titles(&[
            "fix(deps): update rust crate clap to 4.6.6",
            "fix(deps): update rust crate clap to 4.6.7",
        ]);

        assert_eq!(
            titles(&["fix(deps): update rust crate clap to 4.6.6"]),
            collapse(&list, &patterns())
        );
    }

    #[test]
    fn the_first_pattern_that_matches_decides() {
        let list = titles(&[
            "build(deps): bump serde from 1.0.1 to 1.0.2",
            "fix(deps): update rust crate clap to 4.6.7",
        ]);

        assert_eq!(
            titles(&["Updated dependencies: serde 1.0.2, clap 4.6.7"]),
            collapse(&list, &patterns())
        );
    }
}
