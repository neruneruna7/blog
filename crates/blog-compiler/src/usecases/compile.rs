use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

use crate::{
    commons::{
        app_config::{ARTICLE_ENTRY_POINT, ARTIFACT_ROOT, OGP_MAIN_FILE, TYP_COMPILE_ROOT},
        article::Slug,
        parallel::{DEFAULT_MAX_WORKERS, map_buckets},
    },
    features::{
        article_output::ArticleWriter,
        article_transform::ArticleTransformer,
        blog_cache_input::BlogCacheLoader,
        build_cache_output::BuildCacheWriter,
        build_cache_plan::BuildCache,
        metadata_output::MetadataWriter,
        ogp_generate::OgpGenerator,
        ogp_output::OgpWriter,
        publication_filter::PublicationFilter,
        source_input::loader::SourceLoader,
        source_parse::{SourceParser, article::Article, site::Site},
    },
};
use tracing::info;

pub mod error;

use error::Error;

/// 記事とサイト設定を読み込み、HTML・OGP・メタデータを独立して更新する。
///
/// HTMLとOGPは個別にキャッシュ判定し、各成果物の書き込み成功後にBuildCacheWriterが指紋を保存する。
/// 開発ビルドではリンクカードのOGP情報も`generated/.cache/web-link-card`に保存して再利用し、公開用ビルドでは使用しない。
/// `release`が有効な場合は、`publish = true`の記事だけをコンパイル対象にする。
///
/// # Examples
///
/// 開発時は全記事を含め、公開用の生成では公開設定済みの記事だけを含める。
///
/// ```sh
/// cargo make build-blog
/// cargo make build-blog-published
/// ```
///
/// # Errors
///
/// 入力の読み込み・解析、HTML・OGPの生成、各成果物の書き込み、またはキャッシュ更新に失敗した場合に返す。
#[tracing::instrument(err)]
pub(crate) fn article_compile(release: bool) -> Result<usize, Error> {
    let typst_project_root = Path::new(TYP_COMPILE_ROOT);
    let article_entry_point = Path::new(ARTICLE_ENTRY_POINT);
    let ogp_main_file = Path::new(OGP_MAIN_FILE);
    let artifact_root = Path::new(ARTIFACT_ROOT);

    info!("記事コンパイルを開始");

    let source = SourceLoader::load(typst_project_root, article_entry_point)?;
    info!(article_count = source.articles.len(), "入力を読み込み完了");

    let parsed_source = SourceParser::parse(source)?;
    info!(
        article_count = parsed_source.articles.len(),
        "記事とサイト設定を解析完了"
    );
    let target_articles = parsed_source
        .articles
        .iter()
        .filter(|(_, article)| !release || PublicationFilter::is_publication_target(article))
        .map(|(slug, article)| (slug.clone(), article.clone()))
        .collect::<HashMap<_, _>>();
    let current_slugs = target_articles.keys().cloned().collect::<HashSet<_>>();
    info!(
        release,
        article_count = current_slugs.len(),
        "コンパイル対象記事を確定"
    );

    let cache_input = BlogCacheLoader::load(
        &parsed_source,
        &current_slugs,
        typst_project_root,
        artifact_root,
    )?;
    let build_plan = BuildCache::new(&cache_input);
    let mut build_cache_output = BuildCacheWriter::new(cache_input, artifact_root);
    let total_count = current_slugs.len();
    let html_cache_hit_count = total_count - build_plan.html_count();
    let ogp_cache_hit_count = total_count - build_plan.ogp_count();

    let html_articles = target_articles
        .iter()
        .filter(|(slug, _)| build_plan.needs_html(slug))
        .map(|(slug, article)| (slug.clone(), article.clone()))
        .collect::<HashMap<_, _>>();
    let compiled_html =
        ArticleTransformer::transform_all(html_articles, (!release).then_some(artifact_root))?;
    let mut html_written_count = 0;
    for (slug, html) in compiled_html {
        ArticleWriter::write(&slug, &html, artifact_root)?;
        html_written_count += 1;
        build_cache_output.record_html_success(&slug)?;
    }
    info!(
        cache_hit_count = html_cache_hit_count,
        total_count,
        written_count = html_written_count,
        "記事HTMLのキャッシュ・書き込み結果"
    );

    let ogp_articles = target_articles
        .into_iter()
        .filter(|(slug, _)| build_plan.needs_ogp(slug))
        .collect::<Vec<_>>();
    let generated_ogp = generate_ogp_images(
        ogp_articles,
        &parsed_source.site,
        typst_project_root,
        ogp_main_file,
    )?;
    let mut ogp_written_count = 0;
    for (slug, png) in generated_ogp {
        OgpWriter::write(&slug, &png, artifact_root)?;
        ogp_written_count += 1;
        build_cache_output.record_ogp_success(&slug)?;
    }
    info!(
        cache_hit_count = ogp_cache_hit_count,
        total_count,
        written_count = ogp_written_count,
        "OGP画像のキャッシュ・書き込み結果"
    );

    MetadataWriter::write(&parsed_source, &current_slugs, artifact_root)?;
    info!("メタデータの書き込み完了");

    ArticleWriter::remove_obsolete(&current_slugs, artifact_root)?;
    MetadataWriter::remove_obsolete(&current_slugs, artifact_root)?;
    OgpWriter::remove_obsolete(&current_slugs, artifact_root)?;
    build_cache_output.remove_obsolete(&current_slugs)?;
    info!(article_count = total_count, "コンパイル成果物の更新完了");

    Ok(total_count)
}

fn generate_ogp_images(
    targets: Vec<(Slug, Article)>,
    site: &Site,
    typst_project_root: &Path,
    ogp_main_file: &Path,
) -> Result<Vec<(Slug, Vec<u8>)>, Error> {
    let chunks = map_buckets(targets, DEFAULT_MAX_WORKERS, |bucket| {
        bucket
            .into_iter()
            .map(|(slug, article)| {
                OgpGenerator::generate_png(&article, site, typst_project_root, ogp_main_file)
                    .map(|png| (slug, png))
            })
            .collect::<Result<Vec<_>, _>>()
            .map_err(Error::from)
    });

    let mut images = Vec::new();
    for chunk in chunks {
        images.extend(chunk?);
    }

    Ok(images)
}
