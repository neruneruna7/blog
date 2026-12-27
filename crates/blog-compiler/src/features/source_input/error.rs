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
    #[error("failed to read <{label}> in '{path}': {source}")]
    ReadMetadata {
        label: &'static str,
        path: PathBuf,
        #[source]
        source: typst_html_export::TypstHtmlExportError,
    },
    #[error("failed to parse <{label}> in '{path}': {source}")]
    ParseMetadata {
        label: &'static str,
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
}
