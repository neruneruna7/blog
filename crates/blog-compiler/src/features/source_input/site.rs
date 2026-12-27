use std::path::Path;

use crate::commons::app_config::INPUT_SITE_CONFIG_FILE;

use super::error::Error;

#[derive(Debug, Clone, serde::Deserialize)]
pub struct RawSiteConfig {
    pub title: String,
    pub description: String,
    pub language: String,
}

impl RawSiteConfig {
    pub(super) fn read(root: &Path) -> Result<Self, Error> {
        super::read_metadata(root, Path::new(INPUT_SITE_CONFIG_FILE), "site-meta")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_site_metadata_and_rejects_invalid_settings() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join(INPUT_SITE_CONFIG_FILE);
        std::fs::write(&path, r#"#metadata((title: "My " + "Blog", description: "説明", language: "ja")) <site-meta>"#).unwrap();
        let site = RawSiteConfig::read(root.path()).unwrap();
        assert_eq!(site.title, "My Blog");
        assert_eq!(site.description, "説明");
        assert_eq!(site.language, "ja");

        for invalid in [
            r#"#metadata((title: "Blog", description: "説明")) <site-meta>"#,
            r#"#metadata((title: "Blog", description: "説明", language: 1)) <site-meta>"#,
        ] {
            std::fs::write(&path, invalid).unwrap();
            assert!(matches!(
                RawSiteConfig::read(root.path()),
                Err(Error::ParseMetadata {
                    label: "site-meta",
                    ..
                })
            ));
        }
        std::fs::write(&path, "#metadata((:)) <article-meta>").unwrap();
        assert!(matches!(
            RawSiteConfig::read(root.path()),
            Err(Error::ReadMetadata {
                label: "site-meta",
                ..
            })
        ));
    }
}
