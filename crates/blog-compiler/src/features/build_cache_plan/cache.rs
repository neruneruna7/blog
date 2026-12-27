use std::collections::HashSet;

use crate::{commons::article::Slug, features::blog_cache_input::BlogCacheInput};

/// 現在の入力と前回の指紋を比較し、HTML・OGPそれぞれの再生成要否を示す。
#[derive(Debug, Clone)]
pub struct BuildCache {
    article_count: usize,
    cached_html: HashSet<Slug>,
    cached_ogp: HashSet<Slug>,
}

impl BuildCache {
    /// キャッシュ入力から、成果物ごとの再生成判定を作る。
    ///
    /// この判定は入力値だけを参照し、ファイルの読み書きを行わない。
    ///
    /// # Examples
    ///
    /// ```
    /// use std::collections::{HashMap, HashSet};
    ///
    /// use blog_compiler::{
    ///     commons::site::SiteTitle,
    ///     features::{
    ///         blog_cache_input::BlogCacheLoader,
    ///         build_cache_plan::BuildCache,
    ///         source_parse::{ParsedSource, site::Site},
    ///     },
    /// };
    ///
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let source = ParsedSource {
    ///     articles: HashMap::new(),
    ///     site: Site {
    ///         title: SiteTitle::new("Example Blog".to_owned())?,
    ///         description: "Example site".to_owned(),
    ///         language: "ja".to_owned(),
    ///     },
    /// };
    /// let source_root = tempfile::tempdir()?;
    /// let output_root = tempfile::tempdir()?;
    /// let input = BlogCacheLoader::load(
    ///     &source,
    ///     &HashSet::new(),
    ///     source_root.path(),
    ///     output_root.path(),
    /// )?;
    /// let plan = BuildCache::new(&input);
    /// assert_eq!(plan.html_count(), 0);
    /// # Ok(())
    /// # }
    /// ```
    pub fn new(input: &BlogCacheInput) -> Self {
        let mut cached_html = HashSet::new();
        let mut cached_ogp = HashSet::new();

        for (slug, article_input) in &input.articles {
            if input
                .cached_articles
                .get(slug.as_str())
                .and_then(|entry| entry.html_hash.as_ref())
                == Some(&article_input.html_hash)
                && article_input.html_is_readable
            {
                cached_html.insert(slug.clone());
            }
            if input
                .cached_articles
                .get(slug.as_str())
                .and_then(|entry| entry.ogp_hash.as_ref())
                == Some(&article_input.ogp_hash)
                && article_input.ogp_is_valid
            {
                cached_ogp.insert(slug.clone());
            }
        }

        Self {
            article_count: input.articles.len(),
            cached_html,
            cached_ogp,
        }
    }

    /// 指定記事のHTMLを変換する必要があるかを返す。
    pub fn needs_html(&self, slug: &Slug) -> bool {
        !self.cached_html.contains(slug)
    }

    /// 指定記事のOGP画像を生成する必要があるかを返す。
    pub fn needs_ogp(&self, slug: &Slug) -> bool {
        !self.cached_ogp.contains(slug)
    }

    /// HTML変換が必要な記事数を返す。
    pub fn html_count(&self) -> usize {
        self.article_count - self.cached_html.len()
    }

    /// OGP生成が必要な記事数を返す。
    pub fn ogp_count(&self) -> usize {
        self.article_count - self.cached_ogp.len()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, HashMap};

    use crate::{
        commons::article::Slug,
        features::blog_cache_input::{
            ArticleCacheInput, BlogCacheInput, CachedArticleFingerprints,
        },
    };

    use super::BuildCache;

    fn slug(value: &str) -> Slug {
        Slug::new(value.to_owned()).expect("slug should be valid")
    }

    fn input_with(
        slug: Slug,
        html_hash: &str,
        ogp_hash: &str,
        html_is_readable: bool,
        ogp_is_valid: bool,
        cached: Option<CachedArticleFingerprints>,
    ) -> BlogCacheInput {
        BlogCacheInput {
            articles: HashMap::from([(
                slug.clone(),
                ArticleCacheInput {
                    html_hash: html_hash.to_owned(),
                    ogp_hash: ogp_hash.to_owned(),
                    html_is_readable,
                    ogp_is_valid,
                },
            )]),
            cached_articles: cached
                .map(|cached| BTreeMap::from([(slug.as_str().to_owned(), cached)]))
                .unwrap_or_default(),
            manifest_needs_rewrite: false,
        }
    }

    fn cached(html_hash: &str, ogp_hash: &str) -> CachedArticleFingerprints {
        CachedArticleFingerprints {
            html_hash: Some(html_hash.to_owned()),
            ogp_hash: Some(ogp_hash.to_owned()),
        }
    }

    #[test]
    fn reuses_artifacts_when_hashes_match_and_outputs_are_usable() {
        let article = slug("example");
        let plan = BuildCache::new(&input_with(
            article.clone(),
            "html",
            "ogp",
            true,
            true,
            Some(cached("html", "ogp")),
        ));

        assert!(!plan.needs_html(&article));
        assert!(!plan.needs_ogp(&article));
        assert_eq!(plan.html_count(), 0);
        assert_eq!(plan.ogp_count(), 0);
    }

    #[test]
    fn rebuilds_when_hash_differs() {
        let article = slug("example");
        let plan = BuildCache::new(&input_with(
            article.clone(),
            "new-html",
            "new-ogp",
            true,
            true,
            Some(cached("old-html", "old-ogp")),
        ));

        assert!(plan.needs_html(&article));
        assert!(plan.needs_ogp(&article));
    }

    #[test]
    fn rebuilds_when_cached_artifact_is_unusable_even_if_hash_matches() {
        let article = slug("example");
        let plan = BuildCache::new(&input_with(
            article.clone(),
            "html",
            "ogp",
            false,
            false,
            Some(cached("html", "ogp")),
        ));

        assert!(plan.needs_html(&article));
        assert!(plan.needs_ogp(&article));
        assert_eq!(plan.html_count(), 1);
        assert_eq!(plan.ogp_count(), 1);
    }

    #[test]
    fn rebuilds_when_no_previous_fingerprint_exists() {
        let article = slug("example");
        let plan = BuildCache::new(&input_with(
            article.clone(),
            "html",
            "ogp",
            true,
            true,
            None,
        ));

        assert!(plan.needs_html(&article));
        assert!(plan.needs_ogp(&article));
    }
}
