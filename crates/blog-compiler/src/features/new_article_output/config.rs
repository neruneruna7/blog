use chrono::{FixedOffset, SecondsFormat, Utc};

const DEFAULT_TITLE: &str = "新規記事";

#[derive(Debug)]
pub(crate) struct ArticleConfig {
    pub(crate) slug: String,
    pub(crate) title: String,
    pub(crate) description: String,
    published_at: String,
    pub(crate) tags: Vec<String>,
}

impl Default for ArticleConfig {
    fn default() -> Self {
        Self {
            slug: String::new(),
            title: DEFAULT_TITLE.to_owned(),
            description: DEFAULT_TITLE.to_owned(),
            published_at: default_published_at(),
            tags: Vec::new(),
        }
    }
}

impl ArticleConfig {
    pub(crate) fn with_slug(slug: String) -> Self {
        Self {
            slug,
            ..Self::default()
        }
    }

    pub(crate) fn render(&self, template: &str) -> Result<String, String> {
        let placeholder = regex::Regex::new(r#""\{\{([a-zA-Z_][a-zA-Z_0-9]*)\}\}""#)
            .expect("valid template placeholder pattern");
        let mut output = String::with_capacity(template.len());
        let mut cursor = 0;
        let mut has_slug = false;

        // 元のテンプレートだけを走査し、入力値に含まれるプレースホルダーは展開しない。
        for captures in placeholder.captures_iter(template) {
            let token = captures.get(0).unwrap();
            output.push_str(&template[cursor..token.start()]);
            match &captures[1] {
                "slug" => {
                    has_slug = true;
                    output.push_str(&typst_string(&self.slug));
                }
                "title" => output.push_str(&typst_string(&self.title)),
                "description" => output.push_str(&typst_string(&self.description)),
                "published_at" => output.push_str(&typst_string(&self.published_at)),
                "tags" => {
                    output.push('(');
                    for tag in &self.tags {
                        output.push_str(&typst_string(tag));
                        output.push(',');
                    }
                    output.push(')');
                }
                name => return Err(name.to_owned()),
            }
            cursor = token.end();
        }
        if !has_slug {
            return Err("slug".to_owned());
        }
        output.push_str(&template[cursor..]);
        Ok(output)
    }
}

fn typst_string(value: &str) -> String {
    let mut literal = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => literal.push_str("\\\""),
            '\\' => literal.push_str("\\\\"),
            c if c.is_control() => literal.extend(c.escape_unicode()),
            c => literal.push(c),
        }
    }
    literal.push('"');
    literal
}

fn default_published_at() -> String {
    let now = Utc::now();
    FixedOffset::east_opt(9 * 60 * 60).map_or_else(
        || now.to_rfc3339_opts(SecondsFormat::Secs, true),
        |offset| {
            now.with_timezone(&offset)
                .to_rfc3339_opts(SecondsFormat::Secs, false)
        },
    )
}

#[cfg(test)]
mod tests {
    use super::ArticleConfig;

    const TEMPLATE: &str = include_str!("../../../../../typst-src/commons/template/default.typ");

    #[test]
    fn draft_metadata_preserves_string_literals_and_single_tag_arrays() {
        let draft = ArticleConfig {
            title: "「\"」\\\n#panic()".into(),
            tags: vec!["Rust".into()],
            ..ArticleConfig::with_slug("test1234".into())
        };
        let root = tempfile::tempdir().unwrap();
        let entry = std::path::Path::new("articles/test1234/main.typ");
        std::fs::create_dir_all(root.path().join("articles/test1234")).unwrap();
        std::fs::create_dir_all(root.path().join("commons/components")).unwrap();
        std::fs::write(
            root.path().join("commons/components/index.typ"),
            "#let global-show(body) = body",
        )
        .unwrap();
        std::fs::write(root.path().join(entry), draft.render(TEMPLATE).unwrap()).unwrap();
        let value = typst_html_export::query_metadata(root.path(), entry, "article-meta").unwrap();
        let metadata: crate::features::source_input::article::RawArticleConfig =
            serde_json::from_value(serde_json::to_value(value).unwrap()).unwrap();
        assert_eq!(metadata.slug, draft.slug);
        assert_eq!(metadata.title, draft.title);
        assert_eq!(metadata.tags, draft.tags);
        assert!(!metadata.publish);
    }

    #[test]
    fn default_draft_has_empty_tag_array() {
        assert!(
            ArticleConfig::default()
                .render(TEMPLATE)
                .unwrap()
                .contains("tags: (),")
        );
    }

    #[test]
    fn renders_only_the_selected_template_and_never_expands_input_twice() {
        let draft = ArticleConfig {
            title: "{{slug}}".into(),
            ..ArticleConfig::with_slug("test1234".into())
        };
        assert_eq!(
            draft.render(r#"= "{{title}}" / "{{slug}}""#).unwrap(),
            r#"= "{{slug}}" / "test1234""#
        );
        assert!(draft.render("= Missing slug").is_err());
        assert!(draft.render(r#""{{slug}}" "{{typo}}""#).is_err());
    }
}
