use std::{io, path::PathBuf};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("failed to read article directory '{path}': {source}")]
    ReadDirectory {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("failed to read an entry in article directory '{path}': {source}")]
    ReadDirectoryEntry {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("failed to inspect article directory entry '{path}': {source}")]
    InspectDirectoryEntry {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("failed to read <article-meta> in '{path}': {source}")]
    ReadArticleMetadata {
        path: PathBuf,
        #[source]
        source: typst_html_export::TypstHtmlExportError,
    },
    #[error("failed to parse <article-meta> in '{path}': {source}")]
    ParseArticleMetadata {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("failed to read site configuration '{path}': {source}")]
    ReadSiteConfig {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("failed to parse site configuration '{path}': {source}")]
    ParseSiteConfig {
        path: PathBuf,
        #[source]
        source: super::ConfigError,
    },
}
