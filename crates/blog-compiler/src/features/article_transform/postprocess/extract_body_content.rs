//! ページ文書と記事本文を分けるため、`<body>` の内側を抽出する。

use std::sync::LazyLock;

use regex::Regex;

use crate::features::article_transform::error::Error;

static BODY_CONTENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?is)<body\b[^>]*>(.*?)</body\s*>").expect("body content regex is valid")
});

pub(super) struct Processor;

impl Processor {
    pub(super) fn process(&self, html: String, slug: &str) -> Result<String, Error> {
        extract(&html).ok_or_else(|| Error::Postprocess {
            slug: slug.to_owned(),
            processor: "body content extraction",
            reason: "HTML document does not contain a complete <body> element".to_owned(),
        })
    }
}

fn extract(html: &str) -> Option<String> {
    BODY_CONTENT
        .captures(html)
        .and_then(|captures| captures.get(1))
        .map(|body| body.as_str().trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::extract;

    #[test]
    fn extracts_inner_body_and_trims_surrounding_whitespace() {
        let html = "<html><head></head><body class=\"page\">\n  <p>Hello</p>\n</body></html>";

        assert_eq!(extract(html).as_deref(), Some("<p>Hello</p>"));
    }

    #[test]
    fn returns_none_without_a_complete_body_element() {
        assert_eq!(extract("<html><body><p>partial</p></html>"), None);
    }

    #[test]
    fn handles_body_end_tag_with_whitespace() {
        assert_eq!(
            extract("<body><p>x</p></body >").as_deref(),
            Some("<p>x</p>")
        );
    }
}
