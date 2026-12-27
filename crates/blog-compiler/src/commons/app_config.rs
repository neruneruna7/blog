//! typstエントリポイントのファイル名とか
//! typstコンパイルルートとか
//! アプリ全体に関わる定数を置く
//! それぞれの関心ごとのところに定数を置こうとしていたが，
//! 結局全体に関わる設定なのだから共有の場所に配置する．

pub const TYP_COMPILE_ROOT: &str = "typst-src";
pub const ARTICLE_ENTRY_POINT: &str = "main.typ";
pub const OGP_MAIN_FILE: &str = "commons/ogp/template.typ";
pub const ARTIFACT_ROOT: &str = "generated";

/// 記事ディレクトリを格納するディレクトリ名。入力ソースと生成物の双方で使う。
pub const ARTICLES_DIRECTORY: &str = "articles";
/// 記事の設定ファイル名。
pub const ARTICLE_CONFIG_FILE: &str = "ArticleConfig.toml";
/// サイト設定の入力ファイル名。
pub const INPUT_SITE_CONFIG_FILE: &str = "site.toml";
/// 変換済み記事本文のファイル名。
pub const BODY_HTML_FILE: &str = "body.html";
/// 記事単位のメタデータファイル名。
pub const ARTICLE_METADATA_FILE: &str = "meta.json";
/// サイト全体の記事一覧ファイル名。
pub const ARTICLE_INDEX_FILE: &str = "article-index.json";
/// サイト設定の生成物ファイル名。
pub const SITE_METADATA_FILE: &str = "site.json";
/// Astroへ渡す公開ルートのディレクトリ名。
pub const PUBLIC_ROOT_DIRECTORY: &str = "public-root";
/// 公開ルート内のOGP画像ディレクトリ。
pub const OGP_ARTICLES_DIRECTORY: &str = "ogp/articles";
/// OGP画像の拡張子。
pub const OGP_IMAGE_EXTENSION: &str = "png";
/// コンパイラのキャッシュディレクトリ名。
pub const CACHE_DIRECTORY: &str = ".cache";
/// ビルドキャッシュManifestのファイル名。
pub const BUILD_CACHE_MANIFEST_FILE: &str = "manifest.json";
/// リンクカードOGPキャッシュのディレクトリ名。
pub const WEB_LINK_CARD_CACHE_DIRECTORY: &str = "web-link-card";
