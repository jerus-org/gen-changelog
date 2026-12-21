use std::fmt::Display;

const DEFAULT_METADATA: &str = "<!-- LTex: Enabled=false -->";
const DEFAULT_TITLE: &str = "Changelog";
const DEFAULT_PARAGRAPHS: [&str; 2] = [
    "All notable changes to this project will be documented in this file.",
    "The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).",
];

#[derive(Debug, Clone)]
pub(crate) struct Header {
    metadata: String,
    title: String,
    paragraphs: Vec<String>,
}

impl Default for Header {
    fn default() -> Self {
        let metadata = String::from(DEFAULT_METADATA);
        let title = String::from(DEFAULT_TITLE);
        let mut paragraphs = Vec::new();
        for paragraph in DEFAULT_PARAGRAPHS {
            paragraphs.push(paragraph.to_string());
        }
        Self {
            metadata,
            title,
            paragraphs,
        }
    }
}

impl Header {
    pub(crate) fn new(title: &str, paras: &[&str]) -> Self {
        let metadata = String::from(DEFAULT_METADATA);
        let title = String::from(title);
        let mut paragraphs = Vec::new();
        for paragraph in paras {
            paragraphs.push(paragraph.to_string());
        }
        Self {
            metadata,
            title,
            paragraphs,
        }
    }
}

impl Display for Header {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{}", self.metadata)?;
        writeln!(f, "# {}", self.title)?;
        for para in self.paragraphs.iter() {
            writeln!(f)?;
            writeln!(f, "{para}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_header_links_keep_a_changelog_1_1_0() {
        let header = Header::default().to_string();

        assert!(
            header.contains("](https://keepachangelog.com/en/1.1.0/)"),
            "{header}"
        );
    }

    #[test]
    fn a_custom_header_is_written_as_given() {
        let header = Header::new("Releases", &["Notes."]).to_string();

        assert_eq!(
            header,
            "<!-- LTex: Enabled=false -->\n# Releases\n\nNotes.\n"
        );
    }
}
