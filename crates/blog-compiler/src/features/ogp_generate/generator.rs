use std::path::Path;

use crate::{
    commons::article::Tag,
    features::source_parse::{article::Article, site::Site},
};

use super::error::Error;

/// 記事とSiteのメタデータからOGP画像を生成する。
pub struct OgpGenerator;

impl OgpGenerator {
    /// ArticleとSiteのメタデータから、一記事分のOGP PNGを生成する。
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use std::path::PathBuf;
    ///
    /// use blog_compiler::{
    ///     commons::{
    ///         article::{ArticleTitle, Description, PublishedAt, Slug, UpdatedAt},
    ///         site::SiteTitle,
    ///     },
    ///     features::{
    ///         ogp_generate::OgpGenerator,
    ///         source_parse::{article::Article, site::Site},
    ///     },
    /// };
    ///
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let article = Article {
    ///     root: PathBuf::from("typst-src/articles/example"),
    ///     entry_point: PathBuf::from("typst-src/articles/example/main.typ"),
    ///     slug: Slug::new("example".to_owned())?,
    ///     publish: true,
    ///     title: ArticleTitle::new("Example".to_owned())?,
    ///     description: Description::new("Example article".to_owned())?,
    ///     tags: Vec::new(),
    ///     published_at: PublishedAt::new("2026-01-01T00:00:00+00:00".to_owned())?,
    ///     updated_at: UpdatedAt::new(String::new())?,
    /// };
    /// let site = Site {
    ///     title: SiteTitle::new("Example Blog".to_owned())?,
    ///     description: "Example site".to_owned(),
    ///     language: "ja".to_owned(),
    /// };
    /// let png = OgpGenerator::generate_png(
    ///     &article,
    ///     &site,
    ///     "typst-src",
    ///     "ogp/main.typ",
    /// )?;
    /// assert!(!png.is_empty());
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// TypstでOGP画像を生成できない場合に返す。エラーには対象記事のSlugが含まれる。
    pub fn generate_png(
        article: &Article,
        site: &Site,
        typst_project_root: impl AsRef<Path>,
        main_file: impl AsRef<Path>,
    ) -> Result<Vec<u8>, Error> {
        let input = typst_html_export::OgpInput {
            site_title: site.title.as_str().to_owned(),
            article_title: article.title.as_str().to_owned(),
            description: article.description.as_str().to_owned(),
            tags: article
                .tags
                .iter()
                .map(Tag::as_str)
                .map(str::to_owned)
                .collect(),
        };

        typst_html_export::compile_ogp_png(typst_project_root, main_file, &input).map_err(
            |source| Error::Typst {
                slug: article.slug.as_str().to_owned(),
                source,
            },
        )
    }
}
