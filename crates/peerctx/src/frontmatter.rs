//! Minimal YAML frontmatter support: a `---` block at the top of a Markdown
//! file, read as flat `key: value` lines. Indented lines (nested values,
//! multi-line strings) are skipped, so files with richer frontmatter such as
//! `SKILL.md` still parse; their top-level scalar keys are available.

pub struct Document<'a> {
    pub frontmatter: Option<&'a str>,
    pub body: &'a str,
}

pub fn split(text: &str) -> Document<'_> {
    let without_frontmatter = Document {
        frontmatter: None,
        body: text,
    };
    let Some(rest) = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))
    else {
        return without_frontmatter;
    };
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end_matches(['\r', '\n']) == "---" {
            return Document {
                frontmatter: Some(rest[..offset].trim_end_matches(['\r', '\n'])),
                body: &rest[offset + line.len()..],
            };
        }
        offset += line.len();
    }
    without_frontmatter
}

/// Top-level `key: value` pairs, in file order. Quotes around a value are removed.
pub fn fields(frontmatter: &str) -> Vec<(&str, &str)> {
    frontmatter
        .lines()
        .filter(|line| !line.starts_with([' ', '\t', '#', '-']) && !line.trim().is_empty())
        .filter_map(|line| line.split_once(':'))
        .map(|(key, value)| (key.trim(), unquote(value.trim())))
        .collect()
}

pub fn field<'a>(frontmatter: &'a str, key: &str) -> Option<&'a str> {
    fields(frontmatter)
        .into_iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| v)
}

fn unquote(value: &str) -> &str {
    for quote in ['"', '\''] {
        if let Some(inner) = value
            .strip_prefix(quote)
            .and_then(|v| v.strip_suffix(quote))
        {
            return inner;
        }
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_frontmatter_from_body() {
        let doc = split("---\nsensitivity: private\n---\n# Title\n");
        assert_eq!(doc.frontmatter, Some("sensitivity: private"));
        assert_eq!(doc.body, "# Title\n");
    }

    #[test]
    fn without_frontmatter_the_whole_text_is_body() {
        let doc = split("# Title\n");
        assert!(doc.frontmatter.is_none());
        assert_eq!(doc.body, "# Title\n");
    }

    #[test]
    fn unclosed_frontmatter_is_body() {
        let doc = split("---\nkey: value\n");
        assert!(doc.frontmatter.is_none());
    }

    #[test]
    fn reads_top_level_fields_and_skips_nested_ones() {
        let fm = "name: dagstart\ndescription: \"Plan the day\"\nmetadata:\n  type: x\n";
        assert_eq!(field(fm, "name"), Some("dagstart"));
        assert_eq!(field(fm, "description"), Some("Plan the day"));
        assert_eq!(field(fm, "type"), None);
    }
}
