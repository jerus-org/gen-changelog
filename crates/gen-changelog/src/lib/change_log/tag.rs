use std::fmt::Display;

use git2::{Oid, Repository};
use jiff::{Timestamp, civil::Date, tz::TimeZone};
use lazy_regex::{Lazy, Regex, lazy_regex};
use semver::Version;

use crate::change_log_config::ReleasePattern;

// Both patterns are anchored (`^…$`) and are applied to tag names with the
// `refs/tags/` ref prefix stripped (see `TagBuilder::get_semver`). Anchoring is
// what keeps a bare `v` prefix from matching the `v<X.Y.Z>` embedded inside a
// package tag such as `mypkg-v1.2.3` (issue #274). The prefix is lazy so that
// it stops before the version and leaves the digits of a major version of 10 or
// more to the version, and the pre-release part follows the SemVer grammar, hyphens included.
pub static PREFIX: Lazy<Regex> = lazy_regex!(
    r#"^(?P<prefix>\w+?)(?P<semver>(?P<major>\d+)\.(?P<minor>\d+)\.(?P<patch>\d+)(?P<pre>-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?(?P<build>\+[0-9A-Za-z-\.]+)?)$"#
);
pub static PACKAGE_PREFIX: Lazy<Regex> = lazy_regex!(
    r#"^(?P<package>(([-_]?\w+)+))-(?P<prefix>\w+?)(?P<semver>(?P<major>\d+)\.(?P<minor>\d+)\.(?P<patch>\d+)(?P<pre>-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?(?P<build>\+[0-9A-Za-z-\.]+)?)$"#
);

/// The calendar date of `timestamp` in UTC.
fn utc_date(timestamp: Timestamp) -> Date {
    TimeZone::UTC.to_datetime(timestamp).date()
}

#[derive(Debug, Clone)]
pub(crate) struct Tag {
    id: Option<Oid>,
    name: String,
    semver: Option<Version>,
    date: Option<Date>,
}

impl Tag {
    pub(crate) fn new(version: &str) -> Tag {
        let semver = Version::parse(version);
        let date = utc_date(Timestamp::now());

        match semver {
            Ok(_) => {
                let semver = Some(semver.unwrap());
                let date = Some(date);
                Tag {
                    id: None,
                    name: version.to_string(),
                    semver,
                    date,
                }
            }
            Err(_) => Tag {
                id: None,
                name: "Unreleased".to_string(),
                semver: None,
                date: None,
            },
        }
    }

    pub(crate) fn builder<S: Display>(
        id: Option<Oid>,
        name: S,
        repo: &Repository,
    ) -> TagBuilder<'_> {
        let name = name.to_string();

        TagBuilder {
            id,
            repo,
            name,
            package: None,
            semver: None,
            date: None,
        }
    }

    pub(crate) fn id(&self) -> Option<&Oid> {
        self.id.as_ref()
    }

    pub(crate) fn name(&self) -> &str {
        self.name.as_ref()
    }

    /// The tag name as it is written in a URL: without the `refs/tags/` prefix.
    pub(crate) fn short_name(&self) -> &str {
        self.name.trim_start_matches("refs/tags/")
    }

    pub(crate) fn version(&self) -> Option<&Version> {
        self.semver.as_ref()
    }

    pub(crate) fn date(&self) -> Option<&Date> {
        self.date.as_ref()
    }

    pub(crate) fn is_version_tag(&self) -> bool {
        self.semver.is_some()
    }
}

impl Display for Tag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}

#[derive(Clone)]
pub(crate) struct TagBuilder<'a> {
    id: Option<Oid>,
    repo: &'a Repository,
    name: String,
    package: Option<String>,
    semver: Option<Version>,
    date: Option<Date>,
}

impl<'a> TagBuilder<'a> {
    pub(crate) fn set_package(&mut self, package: &str) -> &mut Self {
        self.package = Some(package.to_string());
        self
    }

    fn set_semver(&mut self, semver: &str) -> &mut Self {
        let semver = match Version::parse(semver) {
            Ok(sv) => Some(sv),
            Err(e) => {
                log::warn!(
                    "tag `{}` looks like a release but `{semver}` is not a valid version: {e}",
                    self.name
                );
                None
            }
        };
        self.semver = semver;
        self
    }

    pub(crate) fn get_semver(&mut self, release_pattern: &ReleasePattern) -> &mut Self {
        log::trace!(
            "getting semver for {} using the pattern {release_pattern:?}",
            self.name
        );
        // Match against the short tag name; `tag_foreach` yields full ref names
        // like `refs/tags/v1.2.3`, and the anchored patterns expect the tag name
        // to start at the prefix (or package) segment.
        let haystack = self.name.trim_start_matches("refs/tags/").to_string();

        match release_pattern {
            ReleasePattern::Prefix(p) => {
                log::trace!("Applying the PREFIX pattern");
                let Some(caps) = PREFIX.captures(&haystack) else {
                    log::debug!("Failed to extract captures from haystack");
                    return self;
                };
                log::trace!("Captured groups: `{caps:?}`");
                let Some(prefix) = caps.name("prefix") else {
                    log::debug!("Failed to find prefix in captures");
                    return self;
                };
                log::trace!("Prefix: `{prefix:?}`");
                let Some(semver) = caps.name("semver") else {
                    log::debug!("Failed to find semver in captures");
                    return self;
                };

                if prefix.as_str() == p.as_str() {
                    self.set_semver(semver.as_str())
                } else {
                    self
                }
            }

            ReleasePattern::PackagePrefix(p) => {
                let Some(expected_package) = self.package.as_ref() else {
                    return self;
                };

                let Some(caps) = PACKAGE_PREFIX.captures(&haystack) else {
                    return self;
                };

                let Some(prefix) = caps.name("prefix") else {
                    return self;
                };
                let Some(package) = caps.name("package") else {
                    return self;
                };
                let Some(semver) = caps.name("semver") else {
                    return self;
                };

                if prefix.as_str() == p.as_str() && package.as_str() == expected_package {
                    self.set_semver(semver.as_str())
                } else {
                    self
                }
            }
        }
    }

    pub(crate) fn get_date(&mut self) -> &mut Self {
        if self.id.is_none() {
            let date = Some(utc_date(Timestamp::now()));
            self.date = date;
            return self;
        }

        // The id is a tag object for an annotated tag and the commit itself
        // for a lightweight one; either way the date is the commit's.
        let commit = match self
            .repo
            .find_object(self.id.unwrap(), None)
            .and_then(|object| object.peel_to_commit())
        {
            Ok(commit) => commit,
            Err(e) => {
                log::warn!("could not find the commit tagged by {}: {e}", self.name);
                return self;
            }
        };

        let time = commit.time();
        let date = Timestamp::from_second(time.seconds()).ok().map(utc_date);
        self.date = date;

        self
    }

    pub(crate) fn build(&self) -> Tag {
        Tag {
            id: self.id,
            name: self.name.clone(),
            semver: self.semver.clone(),
            date: self.date,
        }
    }
}

// #[cfg(test)]
// mod tests {
//     use super::*;

//     #[test]
//     fn test_new_with_simple_semver() {
//         let id =
// Oid::from_str("00d7d05408751ccf747371e6b1f2b142a8314fbd").unwrap();
//         let name = "refs/tags/v0.1.19";

//         let tag = Tag::new(id, name);

//         assert!(tag.semver.is_some());
//         assert_eq!(tag.name, name);
//         assert_eq!(tag.id, id);
//     }

//     #[test]
//     fn test_new_with_pre_release_and_build_semver() {
//         let id =
// Oid::from_str("00d7d05408751ccf747371e6b1f2b142a8314fbd").unwrap();
//         let name = "refs/tags/v0.1.19-alpha.3+build2937";

//         let tag = Tag::new(id, name);

//         assert!(tag.semver.is_some());
//         assert_eq!(tag.name, name);
//         assert_eq!(tag.id, id);
//     }

//     #[test]
//     fn test_new_with_pre_release_semver() {
//         let id =
// Oid::from_str("00d7d05408751ccf747371e6b1f2b142a8314fbd").unwrap();
//         let name = "refs/tags/v0.1.19-alpha.3";

//         let tag = Tag::new(id, name);

//         assert!(tag.semver.is_some());
//         assert_eq!(tag.name, name);
//         assert_eq!(tag.id, id);
//     }

//     #[test]
//     fn test_new_with_build_semver() {
//         let id =
// Oid::from_str("00d7d05408751ccf747371e6b1f2b142a8314fbd").unwrap();
//         let name = "refs/tags/v0.1.19+build2937";

//         let tag = Tag::new(id, name);

//         assert!(tag.semver.is_some());
//         assert_eq!(tag.name, name);
//         assert_eq!(tag.id, id);
//     }

//     #[test]
//     fn test_new_with_no_semver() {
//         let id =
// Oid::from_str("00d7d05408751ccf747371e6b1f2b142a8314fbd").unwrap();
//         let name = "refs/tags/just my tag";

//         let tag = Tag::new(id, name);

//         assert!(tag.semver.is_none());
//         assert_eq!(tag.name, name);
//         assert_eq!(tag.id, id);
//     }
// }

#[cfg(test)]
mod regex_tests {
    //! Anchoring contract for the tag-matching regexes (issue #274).
    //!
    //! Names here are already stripped of the `refs/tags/` ref prefix, matching
    //! what [`TagBuilder::get_semver`] feeds the regexes after trimming.
    use super::{PACKAGE_PREFIX, PREFIX};

    #[test]
    fn prefix_matches_bare_version() {
        let caps = PREFIX.captures("v0.1.2").expect("should match bare v tag");
        assert_eq!(caps.name("prefix").unwrap().as_str(), "v");
        assert_eq!(caps.name("semver").unwrap().as_str(), "0.1.2");
    }

    #[test]
    fn prefix_matches_pre_release() {
        let caps = PREFIX
            .captures("v1.0.0-rc.1")
            .expect("should match pre-release");
        assert_eq!(caps.name("prefix").unwrap().as_str(), "v");
        assert_eq!(caps.name("semver").unwrap().as_str(), "1.0.0-rc.1");
    }

    #[test]
    fn prefix_rejects_package_tag() {
        // The core of #274: a bare `v` prefix must NOT match the `v0.1.2`
        // embedded inside a crate tag.
        assert!(
            PREFIX.captures("gen-circleci-orb-v0.1.2").is_none(),
            "bare-v PREFIX must not match a package-prefixed tag"
        );
    }

    #[test]
    fn package_prefix_matches_crate_tag() {
        let caps = PACKAGE_PREFIX
            .captures("gen-circleci-orb-v0.1.2")
            .expect("should match crate tag");
        assert_eq!(caps.name("package").unwrap().as_str(), "gen-circleci-orb");
        assert_eq!(caps.name("prefix").unwrap().as_str(), "v");
        assert_eq!(caps.name("semver").unwrap().as_str(), "0.1.2");
    }

    #[test]
    fn package_prefix_rejects_bare_version() {
        assert!(
            PACKAGE_PREFIX.captures("v0.1.2").is_none(),
            "package-prefix pattern must not match a bare workspace tag"
        );
    }

    #[test]
    fn prefix_takes_the_whole_major_version() {
        // #389: the prefix must not take digits that belong to the version.
        for (name, semver) in [
            ("v10.0.0", "10.0.0"),
            ("v100.20.300", "100.20.300"),
            ("v1.10.10", "1.10.10"),
            ("v10.0.0-rc.1", "10.0.0-rc.1"),
        ] {
            let caps = PREFIX.captures(name).expect(name);
            assert_eq!(caps.name("prefix").unwrap().as_str(), "v", "{name}");
            assert_eq!(caps.name("semver").unwrap().as_str(), semver, "{name}");
        }
    }

    #[test]
    fn package_prefix_takes_the_whole_major_version() {
        let caps = PACKAGE_PREFIX
            .captures("mypkg-v10.0.0")
            .expect("package tag with a major version of 10");
        assert_eq!(caps.name("package").unwrap().as_str(), "mypkg");
        assert_eq!(caps.name("prefix").unwrap().as_str(), "v");
        assert_eq!(caps.name("semver").unwrap().as_str(), "10.0.0");
    }

    #[test]
    fn pre_release_identifiers_may_contain_hyphens() {
        // #388: SemVer allows hyphens in a pre-release identifier.
        for name in [
            "v1.0.0-rc-2",
            "v1.0.0-alpha-1.beta-2",
            "v1.0.0-rc-2+build-5",
        ] {
            let caps = PREFIX.captures(name).expect(name);
            assert_eq!(
                caps.name("semver").unwrap().as_str(),
                name.trim_start_matches('v'),
                "{name}"
            );
        }
        let caps = PACKAGE_PREFIX
            .captures("mypkg-v1.0.0-rc-2")
            .expect("package tag with a hyphenated pre-release");
        assert_eq!(caps.name("package").unwrap().as_str(), "mypkg");
        assert_eq!(caps.name("semver").unwrap().as_str(), "1.0.0-rc-2");
    }

    #[test]
    fn pre_release_follows_the_semver_grammar() {
        for name in [
            "v1.0.0-rc..1",
            "v1.0.0-.",
            "v1.0.0-rc.",
            "v1.0.0-",
            "v1.0.0-rc_1",
        ] {
            assert!(PREFIX.captures(name).is_none(), "{name}");
        }
        assert!(PACKAGE_PREFIX.captures("mypkg-v1.0.0-rc..1").is_none());
    }

    #[test]
    fn package_prefix_needs_a_package_and_a_prefix() {
        for name in ["pkg-1.0.0", "pkg-v1.0.0-", "v1.0.0-rc-2", "-v1.0.0"] {
            assert!(PACKAGE_PREFIX.captures(name).is_none(), "{name}");
        }
    }

    #[test]
    fn prefix_does_not_match_a_package_tag_with_a_hyphenated_pre_release() {
        assert!(PREFIX.captures("mypkg-v1.0.0-rc-2").is_none());
    }
}
