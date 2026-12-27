//! コンパイル対象のソースを取得する．

pub mod article;
pub mod error;
pub mod loader;
pub mod site;
pub mod source;

use error::Error;
use std::path::Path;

fn read_metadata<T: serde::de::DeserializeOwned>(
    root: &Path,
    entry: &Path,
    label: &'static str,
) -> Result<T, Error> {
    let metadata = typst_html_export::query_metadata(root, entry, label).map_err(|source| {
        Error::ReadMetadata {
            path: root.join(entry),
            label,
            source,
        }
    })?;
    serde_json::to_value(metadata)
        .and_then(serde_json::from_value)
        .map_err(|source| Error::ParseMetadata {
            path: root.join(entry),
            label,
            source,
        })
}
